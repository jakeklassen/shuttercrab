# Draft issue for zed-industries/gpui: windows fail to open after a GPU driver update (Windows)

Not filed yet. Shuttercrab carries the fix in `vendor/gpui_platform_windows`
and `vendor/gpui_renderer_d3d11` (see `vendor/gpui_platform_windows/SHUTTERCRAB.md`).

---

**Title:** Windows: after a GPU driver update, devices stay on the Basic
Render Driver and the next window fails to open

## Summary

During a GPU driver update Windows removes the GPU for a moment. The
`VSyncProvider` thread's device monitor sees the device lost
(`DXGI_ERROR_DEVICE_REMOVED`, "The GPU device instance has been suspended")
and recreates the devices, but at that moment the only adapter is the
**Microsoft Basic Render Driver**, so the new devices are made on it. When
the GPU's driver comes back, that device is suspended in turn, but
`GetDeviceRemovedReason` keeps returning `S_OK` until the device is used.
In an app with no window open (a tray app), nothing uses it, so GPUI keeps
the dead software device for hours. The next `open_window` then fails while
creating the renderer:

```
ERROR gpui_windows::platform: DirectX device lost detected: Error { code: HRESULT(0x887A0005), message: "The GPU device instance has been suspended. ..." }
INFO  gpui_windows::directx_devices: Using GPU: Microsoft Basic Render Driver
INFO  gpui_windows::platform: DirectX devices successfully recreated.
        ... hours later, the first window opened ...
ERROR app: Could not open a window: Creating DirectX renderer: Creating DirectX resources: The GPU device instance has been suspended. ... (0x887A0005)
ERROR gpui_windows::platform: DirectX device lost detected: ...
INFO  gpui_windows::directx_devices: Using GPU: NVIDIA GeForce RTX 4090
INFO  gpui_windows::platform: DirectX devices successfully recreated.
```

The failure itself makes the device report its removal, so the vsync thread
recovers about half a second later and the next attempt works. But the user
sees one failed window, and any window open since the update has been
drawing in software.

## Environment

- Seen with GPUI Kit 0.11.0, on its snapshot of GPUI (`gpui-pre-windows`
  0.3.14, which the log above comes from). GPUI 0.3.0
  (`gpui_platform_windows`, `gpui_renderer_d3d11`) has the same recovery
  code: nothing watches for adapter changes, and nothing checks the devices
  before a window opens.
- Windows 11 (build 26300), NVIDIA GeForce RTX 4090, NVIDIA driver updates
  on 2026-11-29 and 2026-12-01.

## Reproduction

1. Run a GPUI app with no window open (or a hidden one).
2. Update or reinstall the GPU driver.
3. Open a window: it fails as above. Open another: it works.

## Proposed fix

Two parts:

1. **Watch for adapter changes.** Register an event with
   `IDXGIFactory7::RegisterAdaptersChangedEvent` once the platform is
   windowed, and on each signal set the current `D3D11Session`'s
   `invalidate_devices` flag, so the device monitor recreates the devices on
   the adapter that's there now. When the GPU comes back, GPUI moves off the
   Basic Render Driver at once.
2. **Check the devices before opening a window.** In `open_window`, before
   `WindowsWindow::new`, treat the devices as unusable if
   `dxgi_factory.IsCurrent()` is false, making a 1×1 texture fails (that is
   what makes a removed device report it, and also covers a GPU reset that
   changes no adapter), or `GetDeviceRemovedReason` then fails. If so,
   recreate them on the platform thread: stop the vsync thread, make a new
   snapshot of the session with new devices (the same session to
   `same_session`), send it with `WM_GPUI_GPU_DEVICE_LOST` and
   `WM_GPUI_FORCE_UPDATE_WINDOW` to the platform window as the device
   monitor's callback does, then start the vsync thread with a device
   monitor for the new devices.

Shuttercrab's version: `watch_adapter_changes` and the `D3D11Session`
methods `invalidation`, `devices_usable` and `recovered` in
`gpui_renderer_d3d11/src/shuttercrab.rs`, and `watch_adapter_changes` and
`recover_unusable_devices` in `gpui_platform_windows/src/platform.rs`.

## Notes

- Registering the event costs a thread waiting on it for the life of the
  process; the check before a window opens costs one 1×1 texture.
