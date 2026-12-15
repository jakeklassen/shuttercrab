# Shuttercrab's copy of gpui-pre-windows

This is `gpui-pre-windows` 0.3.14 as published on crates.io (GPUI's Windows
platform layer, from [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit),
Apache-2.0, see `LICENSE-APACHE`), used through `[patch.crates-io]` in the
workspace `Cargo.toml`, with five changes.

Up to 0.3.12 there was a fifth: the path intermediate textures (one
window-sized, one window-sized and 4× multisampled, about 166 MB for a
full-screen 4K window) made only when a scene had paths. 0.3.14 draws
paths without them, so it went. 0.3.14 instead gives every window a
window-sized depth buffer (`DXGI_FORMAT_D32_FLOAT`, one sample: 33 MB at
4K), which each frame uses to skip what opaque rectangles cover, so it
cannot be left out the same way.

Measured on two 4K monitors (private memory, a snip at a time): about 423
MB while the overlays close, against 270–316 MB on 0.3.12 (the overlays'
two depth buffers, and a little more), and 105–107 MB once settled, against
98–103 MB (the main window's depth buffer). Both free the overlays within
half a second of the selection.

## Two swap chain buffers

`src/directx_renderer.rs`: `BUFFER_COUNT` is 2, not 3. Each buffer is the
window's size (33 MB at 4K); two is the least a flip-model swap chain
allows and keeps up with everything Shuttercrab draws.

Together with Shuttercrab's own changes (the frozen screen held once, the
Freeform outline drawn without paths), the overlay's peak with two 4K
monitors went from about 770 MB private to about 300–340 MB
(docs/history/TEST_MATRIX.md, "The overlay's memory peak").

## Trimming after a window closes

`src/platform.rs`: after a window closes (`close_one_window`),
`trim_graphics_memory` clears the device context's state, restores the
rasterizer state GPUI renderers set once at creation, and calls
`IDXGIDevice3::Trim`. `src/directx_renderer.rs`: `set_rasterizer_state` is
`pub(crate)` so the platform can restore it.

Why: every GPUI window has window-sized render targets. When a window
closes they are released, but the graphics driver keeps their memory for
reuse until the device is trimmed, and GPUI never trims. Shuttercrab opens and
closes a full-screen 4K window for every screenshot (the selection
overlay), so each screenshot left about 300 MB of graphics memory and
about 330 MB of private memory behind. With the change: 97–99 MB private and
48 MB graphics after a screenshot, against 85 MB and 39 MB at idle
(docs/history/TEST_MATRIX.md, Milestone 5). The upstream report is drafted in
`docs/upstream/gpui-trim-after-window-close.md`.

## Resizing the renderer on restore

`src/events.rs`, `handle_size_msg`: restoring a minimized window resizes
the renderer like any other `WM_SIZE` (`DirectXRenderer::resize` does
nothing when the size is unchanged), and a second `SIZE_MINIMIZED` keeps
the frame callback kept by the first.

Why: upstream skipped the renderer on restore but still told the window
its new size. A window restored at another size than it was minimized at
was laid out at the new size and drawn at the old one, so the rest of the
window was see-through. Shuttercrab's main window showed this after being
restored. A second `SIZE_MINIMIZED`, which a window moved or sized while
minimized can get, replaced the kept callback with nothing, so the window
would never draw again. Upstream could take this as it is; the report is
drafted in `docs/upstream/gpui-resize-on-restore.md`.

## No error for redrawing a window just destroyed

`src/platform.rs`, the VSyncProvider thread: `RedrawWindow` failing with
`ERROR_INVALID_WINDOW_HANDLE` is not logged; any other failure still is.

Why: a destroyed window leaves the list of windows only when the
`WM_GPUI_CLOSE_ONE_WINDOW` it posts is handled, and the thread can reach it
in between. Upstream logged "Invalid window handle. (0x80070578)" as an
error after every selection overlay closed, which is harmless but buried
real errors. Upstream could take this as it is.

## Recovering after a GPU driver update

`src/platform.rs`: once windowed, `watch_adapters` registers for
`IDXGIFactory7::RegisterAdaptersChangedEvent` and, on each change, sets
`invalidate_devices`, so the `VSyncProvider` thread recreates the devices on
the adapter that's there now. Before a window opens, `open_window` calls
`recover_unusable_devices`, which recreates the devices on the platform
thread if `devices_usable` finds them stale (`IDXGIFactory::IsCurrent` is
false, or making a 1×1 texture fails), sends the new ones to the open
windows, and starts a new `VSyncProvider` thread with them.

Why: during a driver update the GPU goes away for a moment, and devices
recreated then land on the Microsoft Basic Render Driver. When the GPU came
back, that device was suspended, but it said so only once used: the next
selection overlay failed to open ("Could not open a window: ... The GPU
device instance has been suspended", 0x887A0005), and only that failure set
off the recovery, so a second try worked. Seen after NVIDIA driver updates
on 2026-11-29 and 2026-12-01. The upstream report is drafted in
`docs/upstream/gpui-device-recovery-after-driver-update.md`.

In debug builds two variables try it without a driver update:
`SHUTTERCRAB_TEST_ADAPTERS_CHANGED_MS` reports one adapter change that many
milliseconds after start, and `SHUTTERCRAB_TEST_STALE_DEVICES` makes the
first check before a window opens fail.

## Updating

When gpui-kit moves to a new `gpui-pre-windows`, Cargo leaves this copy
unused with only a warning, so `crates/shuttercrab/tests/vendored_gpui.rs`
fails until the copy is updated:

1. Check whether upstream trims after closing windows (search its
   `src/` for `Trim`). If it does, delete this folder and the
   `[patch.crates-io]` entry.
2. Otherwise, replace this folder with the new version from crates.io
   (`~/.cargo/registry/src/*/gpui-pre-windows-<version>`), commit it
   unchanged, then reapply each change above as its own commit (skipping
   any upstream now makes), and update the version at the top of this
   file.
3. Rerun the memory check in docs/history/TEST_MATRIX.md (Milestone 5).
