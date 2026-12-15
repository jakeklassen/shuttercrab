# Shuttercrab's copies of GPUI's Windows crates

`vendor/gpui_platform_windows` (GPUI's Windows platform layer) and
`vendor/gpui_renderer_d3d11` (its Direct3D 11 renderer) are those crates
at 0.3.0 as published on crates.io, from
[zed-industries/gpui](https://github.com/zed-industries/gpui), Apache-2.0
(see each folder's `LICENSE-APACHE`). They are used through
`[patch.crates-io]` in the workspace `Cargo.toml`, with the four changes
below. Every changed line is marked `Shuttercrab`, and the renderer's
additions are in a file of their own, `gpui_renderer_d3d11/src/shuttercrab.rs`.

Until GPUI Kit 1.0 these were one crate, `gpui-pre-windows`, from GPUI
Kit's snapshots of Zed's GPUI. GPUI Kit 1.0 moved to Zed's official
standalone GPUI, which splits the renderer out.

Up to `gpui-pre-windows` 0.3.12 there was another change: the path
intermediate textures (one window-sized, one window-sized and 4×
multisampled, about 166 MB for a full-screen 4K window), made only when a
scene had paths. 0.3.14 draws paths without them, so the change went. In
their place every window has a window-sized depth buffer
(`DXGI_FORMAT_D32_FLOAT`, one sample: 33 MB at 4K), which each frame uses to
skip what opaque rectangles cover, so it can't be left out the same way.
Another change went with GPUI Kit 1.0: a window now leaves the list the
`VSyncProvider` thread redraws before it is destroyed, so that thread no
longer logs "Invalid window handle" after each overlay closes.

## Two swap chain buffers

`gpui_renderer_d3d11/src/directx_renderer.rs`: `BUFFER_COUNT` is 2, not 3.
Each buffer is the window's size (33 MB at 4K); two is the least a
flip-model swap chain allows and keeps up with everything Shuttercrab
draws.

Together with Shuttercrab's own changes (the frozen screen held once, the
Freeform outline drawn without paths), the overlay's peak with two 4K
monitors went from about 770 MB private to about 300–340 MB
(docs/history/TEST_MATRIX.md, "The overlay's memory peak").

## Trimming after a window closes

`gpui_platform_windows/src/platform.rs`: when a window unregisters (as it
closes, and again as it is destroyed), `unregister_window` (re)starts a
250 ms timer on the platform window; when it fires, `handle_trim_timer`
calls the session's `trim_graphics_memory` (`gpui_renderer_d3d11/src/shuttercrab.rs`).
That (`directx_renderer.rs`) clears the device context's state, restores
the rasterizer state renderers set once at creation, and calls
`IDXGIDevice3::Trim`. Windows closing together share one trim.

Why the wait: trimming as the renderer is dropped, as Shuttercrab did on
GPUI Kit's snapshots, gives nothing back on GPUI 0.3.0. Measured after each
screenshot there, graphics memory stayed at 121 MB (39 MB idle); with the
trim 250 ms later it is 49 MB, as before. Until the GPU and DirectComposition
are done with a closed window's last frames, its swap chain's memory isn't
free to give back.

Why: every GPUI window has window-sized render targets. When a window
closes they are released, but the graphics driver keeps their memory for
reuse until the device is trimmed, and GPUI never trims. Shuttercrab opens
and closes a full-screen window on every monitor for every screenshot (the
selection overlay), so each screenshot left its render targets' memory
behind: about 300 MB of graphics memory per 4K overlay before the path
textures went, about 100 MB since. The upstream report is drafted in
`docs/upstream/gpui-trim-after-window-close.md`.

## Resizing the renderer on restore

`gpui_platform_windows/src/events.rs`, `handle_size_msg`: restoring a
minimized window resizes the renderer like any other `WM_SIZE`
(`D3D11Renderer::resize` does nothing when the size is unchanged), and a
second `SIZE_MINIMIZED` keeps the frame callback kept by the first.

Why: upstream skips the renderer on restore but still tells the window its
new size. A window restored at another size than it was minimized at is
laid out at the new size and drawn at the old one, so the rest of the
window is see-through. Shuttercrab's main window showed this after being
restored. A second `SIZE_MINIMIZED`, which a window moved or sized while
minimized can get, replaces the kept callback with nothing, so the window
would never draw again. Upstream could take this as it is; the report is
drafted in `docs/upstream/gpui-resize-on-restore.md`.

## Recovering after a GPU driver update

`gpui_renderer_d3d11/src/shuttercrab.rs` adds `watch_adapter_changes`,
which registers for `IDXGIFactory7::RegisterAdaptersChangedEvent`, and
three `D3D11Session` methods: `invalidation`, `devices_usable` and
`recovered`. `gpui_platform_windows/src/platform.rs` uses them:

- Once windowed, `watch_adapter_changes` starts one thread for the process.
  On each adapter change it sets the current session's invalidation flag,
  so the `VSyncProvider` thread recreates the devices on the adapter that's
  there now.
- Before a window opens, `open_window` calls `recover_unusable_devices`. If
  `devices_usable` finds the devices stale (`IDXGIFactory::IsCurrent` is
  false, making a 1×1 texture fails, or the device was removed), it
  recreates them on the platform thread, hands them to the open windows as
  the device monitor does, and starts a new `VSyncProvider` thread with
  them. `device_monitor` is split out of `attach_gpu` for that.

Why: during a driver update the GPU goes away for a moment, and devices
recreated then land on the Microsoft Basic Render Driver. When the GPU
came back, that device was suspended, but it said so only once used: the
next selection overlay failed to open ("Could not open a window: ... The
GPU device instance has been suspended", 0x887A0005), and only that
failure set off the recovery, so a second try worked. Seen after NVIDIA
driver updates on 2026-11-29 and 2026-12-01. The upstream report is
drafted in `docs/upstream/gpui-device-recovery-after-driver-update.md`.

In debug builds two variables try it without a driver update:
`SHUTTERCRAB_TEST_ADAPTERS_CHANGED_MS` reports one adapter change that many
milliseconds after start, and `SHUTTERCRAB_TEST_STALE_DEVICES` makes the
first check before a window opens fail.

## Updating

When GPUI Kit moves to a new GPUI, Cargo leaves these copies unused with
only a warning, so `crates/shuttercrab/tests/vendored_gpui.rs` fails until
they are updated:

1. Check whether upstream now makes any change above (for the trim, search
   the renderer's `src/` for `Trim`). Drop each one it makes; once none is
   left, delete both folders and the `[patch.crates-io]` entries.
2. Otherwise, download the new `gpui_platform_windows` and
   `gpui_renderer_d3d11` from crates.io into the project's `tmp/`, and diff
   the old published versions against these folders to get Shuttercrab's
   changes (`git diff --no-index`). Replace both folders with the new
   versions, leaving out `.cargo_vcs_info.json`, keep this file, and commit
   them unchanged. Then reapply the changes in a second commit, and update
   the version at the top of this file.
3. Rerun the memory check in docs/history/TEST_MATRIX.md (Milestone 5), and
   try the recovery with the two variables above.
