# Draft issue for zed-industries/gpui: graphics memory kept after a window closes (Windows)

Not filed yet. Shuttercrab carries the fix in `vendor/gpui_renderer_d3d11`
(see `vendor/gpui_platform_windows/SHUTTERCRAB.md`).

---

**Title:** Windows: closed windows' render-target memory is never returned
(add `IDXGIDevice3::Trim` after a window closes)

## Summary

On Windows, every GPUI window allocates window-sized render targets: the
swap chain's buffers and the depth buffer. When a window closes these are
released, but the graphics driver keeps their memory for reuse until the
device is trimmed, and `gpui_renderer_d3d11` never calls
`IDXGIDevice3::Trim`. An app that opens and closes large windows keeps that
memory for the rest of its life: for a full-screen 4K window, about 130 MB
of graphics memory with the default three swap-chain buffers, plus the
driver's matching private (CPU-side) commitment.

## Environment

- GPUI 0.3.0 (`gpui_platform_windows`, `gpui_renderer_d3d11`), through GPUI
  Kit 1.0.0. Seen first in GPUI Kit's snapshots of GPUI (`gpui-pre-windows`
  0.3.6 to 0.3.14), which had the same code; `src/` contains no call to
  `Trim` in any of them.
- Windows 11 (build 26300), NVIDIA GeForce RTX 4090, two 3840×2160 HDR
  monitors at 150%.

## Reproduction

1. Open a `WindowKind::PopUp` window covering a 4K monitor, draw one frame,
   and remove it (`window.remove_window()`).
2. Read the process's memory a few seconds later: private bytes
   (`GetProcessMemoryInfo`, `PrivateUsage`) and dedicated graphics memory
   (`IDXGIAdapter3::QueryVideoMemoryInfo`, `DXGI_MEMORY_SEGMENT_GROUP_LOCAL`).

Our app does this for every screenshot: a full-screen selection overlay that
shows the frozen screen.

## Measurements

Measured on `gpui-pre-windows` 0.3.6, which also had window-sized path
textures (since removed), so the amounts kept were larger than they are now:

| After closing a full-screen 4K window | Private | Graphics |
|---|---|---|
| Idle before | 85 MB | 39 MB |
| Without a trim | 415–446 MB | 345 MB |
| With a trim | 97–99 MB | 48 MB |

Repeating it does not grow the totals further: the driver reuses what it
kept. But the app then sits at about 4× its idle footprint indefinitely.

Opening and closing a small window 100 times showed the same pattern at a
smaller scale: about 120 MB of graphics and 250 MB of private memory kept
within the first 20 windows, then no further growth.

## Proposed fix

A moment after a window closes, clear the shared device context and trim
the device. Trimming at once, in `D3D11Renderer`'s `Drop`, gives nothing
back on 0.3.0: graphics memory a few seconds after closing the window stayed
at 121 MB (39 MB idle), against 49 MB with the trim 250 ms later. Until the
GPU and DirectComposition are done with the window's last frames, its swap
chain's memory isn't free to give back.

`ClearState` also resets the rasterizer state that each renderer sets once
when created (`set_rasterizer_state`), so it is restored for the windows
that remain open:

```rust
// gpui_renderer_d3d11
impl D3D11Session {
    pub fn trim_graphics_memory(&self) {
        let (device, device_context) = (&self.devices.device, &self.devices.device_context);
        unsafe {
            // Trim releases only memory not bound to the pipeline.
            device_context.ClearState();
            device_context.Flush();
        }
        // ClearState also reset the rasterizer state that renderers set only
        // once, when created; windows still open rely on it.
        set_rasterizer_state(device, device_context).log_err();
        if let Ok(dxgi) = device.cast::<IDXGIDevice3>() {
            unsafe { dxgi.Trim() };
        }
    }
}

// gpui_platform_windows, WindowsPlatformInner
pub(crate) fn unregister_window(&self, hwnd: HWND) {
    // ... existing removal ...
    // (Re)start the wait; windows closing together share one trim.
    unsafe {
        SetTimer(Some(self.dispatcher.platform_window_handle.as_raw()), TRIM_TIMER_ID, 250, None)
    };
}

// in handle_msg
WM_TIMER if wparam.0 == TRIM_TIMER_ID => {
    unsafe { KillTimer(Some(handle), TRIM_TIMER_ID) }.log_err();
    if let Some(graphics) = self.state.graphics.borrow().as_ref() {
        graphics.trim_graphics_memory();
    }
    Some(0)
}
```
## Notes

- Trimming costs little, and happens only after windows close.
- An alternative worth considering: move the rasterizer state into the
  per-frame setup (`pre_draw`), so a `ClearState` anywhere cannot break
  other windows.
