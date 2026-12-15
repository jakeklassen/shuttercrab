# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.44](https://github.com/jakeklassen/shuttercrab/compare/v0.1.43...v0.1.44) - 2026-12-15

### Fixed

- *(deps)* update resvg to 0.51, and compatible updates
- *(deps)* update windows-rs to 0.101

## [0.1.43](https://github.com/jakeklassen/shuttercrab/compare/v0.1.42...v0.1.43) - 2026-12-15

### Added

- *(connect)* use aws-lc-rs for post-quantum key exchange

### Fixed

- *(deps)* update GPUI Kit to 1.0, on Zed's official GPUI 0.3.0
- *(vendor)* trim graphics memory a moment after windows close
- *(deps)* update wasapi to 0.28

## [0.1.42](https://github.com/jakeklassen/shuttercrab/compare/v0.1.41...v0.1.42) - 2026-12-02

### Fixed

- *(vendor)* recover GPUI's devices after a GPU driver update

## [0.1.41](https://github.com/jakeklassen/shuttercrab/compare/v0.1.40...v0.1.41) - 2026-11-23

### Fixed

- *(deps)* update GPUI Kit to 0.11, its Windows layer to 0.3.14
- *(deps)* move capture times and the log's clock from chrono to jiff

## [0.1.40](https://github.com/jakeklassen/shuttercrab/compare/v0.1.39...v0.1.40) - 2026-11-12

### Fixed

- *(deps)* update resvg to 0.50
- *(deps)* update GPUI Kit to 0.9.1, its Windows layer to 0.3.12
- *(deps)* update wasapi to 0.27

## [0.1.39](https://github.com/jakeklassen/shuttercrab/compare/v0.1.38...v0.1.39) - 2026-11-05

### Added

- light the setting the saved note leads to
- say where a capture was saved, above it in the window

### Fixed

- name the note's settings button Change folder, lighting the folder

## [0.1.38](https://github.com/jakeklassen/shuttercrab/compare/v0.1.37...v0.1.38) - 2026-11-05

### Fixed

- *(vendor)* don't log redrawing a window just destroyed as an error

## [0.1.37](https://github.com/jakeklassen/shuttercrab/compare/v0.1.36...v0.1.37) - 2026-11-04

### Fixed

- *(platform)* restore a minimized window before fitting it

## [0.1.36](https://github.com/jakeklassen/shuttercrab/compare/v0.1.35...v0.1.36) - 2026-11-02

### Added

- *(text)* Quick redact finds card numbers, keys and IP addresses

### Fixed

- *(text)* redact email addresses that OCR splits or a cell cuts short

## [0.1.35](https://github.com/jakeklassen/shuttercrab/compare/v0.1.34...v0.1.35) - 2026-11-01

### Changed

- *(capture)* keep each monitor's capture item between screenshots

### Fixed

- *(viewer)* a link cut short says so, rather than how links start
- *(capture)* the soundness gaps the SAFETY sweep found
- *(capture)* players keep COM for the process, not the thread they start on
- *(platform, stream)* the last soundness notes from the SAFETY sweep

### Other

- *(capture)* sound capture and playback through the wasapi crate

## [0.1.34](https://github.com/jakeklassen/shuttercrab/compare/v0.1.33...v0.1.34) - 2026-10-31

### Other

- *(connect)* streams always go through the relay
- *(app)* to_physical turns a logical length into physical pixels
- *(app)* the windows go in ui/, the helper processes in helpers/
- *(app)* finish_if_it_ends and check_for_updates, not watch_*
- *(platform)* following the recorded window is follow_window, not watch_window
- the video player's wakes and recordings shown are Generations
- the thumbnail's showings and the undo windows are Generations
- the recording's border and controls get files of their own
- app/recording becomes a folder of smaller files
- app/recording.rs moves to app/recording/mod.rs
- one HotkeyKind table for the app's hotkeys
- select says what it is choosing for, not two bare booleans
- the record bar's Cancel event is KeepRecording, as its button says
- a window going out of sight and coming back are two functions
- the recording border's names say border, not frame
- a freeform outline's bounds and a cursor's area are PhysicalRects
- a target window's bounds are a PhysicalRect
- window bounds and work areas are PhysicalRects, not tuples
- the recording border uses PhysicalRect
- *(capture)* the live player's module is live_player, not watch
- *(stream)* the live wire format moves to stream's wire module
- the FP16 frame file and PNG helpers move to capture-spike
- capture's Windows code shares one lock helper
- the sound threads join COM with a ComApartment guard
- one clock module for capture's 100 ns ticks
- a display's bounds are a PhysicalRect
- PhysicalRect lives in shuttercrab-types, for every crate
- *(connect)* the room is served as its messages come, not polled
- the link scheme and the Print Screen check use windows-registry
- the viewer's watch.rs becomes a folder of smaller files
- the viewer's watch.rs moves to watch/mod.rs

## [0.1.33](https://github.com/jakeklassen/shuttercrab/compare/v0.1.32...v0.1.33) - 2026-10-31

### Fixed

- the streaming helper's log lines are labelled as the streamer's
- a stream ends, and says why, when its recording ends by itself
- handles and Media Foundation are released when a recording or helper fails to start
- a frame the encoder refuses frees its texture slot once, not twice
- the viewer stops holding sound and pictures nothing will play
- sound that arrives after the track is written past it no longer crashes a recording
- an IPv6 address from the room is refused, not a crash
- joining a meeting point that never answers gives up after 10 s
- the tray never re-enters its own state, and message loops end if Windows fails
- Start with Windows follows the switch in Task Manager's Startup apps

### Other

- the home page and Stream's hints have files of their own
- one way to paste a host key, and one note for it
- the settings are SettingsPage, with SettingsHooks
- Clear and Undo share one vocabulary
- one way to show something for a moment
- the main window's buttons and menu rows name their parts
- the main window's modes come from CaptureMode
- the app starts and talks to both helpers with HelperProcess
- both helpers read the app's requests with the same code
- the recording options on the wire belong to both helpers
- the helpers' JSON lines and log live in helper_process

## [0.1.32](https://github.com/jakeklassen/shuttercrab/compare/v0.1.31...v0.1.32) - 2026-10-30

### Added

- the viewer's volume, up to 400%, without clipping

## [0.1.31](https://github.com/jakeklassen/shuttercrab/compare/v0.1.30...v0.1.31) - 2026-10-29

### Added

- the stream viewer has its own icon

### Fixed

- the viewer says when the stream has ended, then closes

## [0.1.30](https://github.com/jakeklassen/shuttercrab/compare/v0.1.29...v0.1.30) - 2026-10-29

### Fixed

- Paste key says what it did

## [0.1.29](https://github.com/jakeklassen/shuttercrab/compare/v0.1.28...v0.1.29) - 2026-10-29

### Fixed

- a stream that doesn't start says why in the main window

## [0.1.28](https://github.com/jakeklassen/shuttercrab/compare/v0.1.27...v0.1.28) - 2026-10-29

### Added

- the main window guides a stream without a host key

### Fixed

- Stream says what comes next, and asks for the host key

## [0.1.27](https://github.com/jakeklassen/shuttercrab/compare/v0.1.26...v0.1.27) - 2026-10-29

### Fixed

- the toolbar's icons sit in the middle of their buttons

## [0.1.26](https://github.com/jakeklassen/shuttercrab/compare/v0.1.25...v0.1.26) - 2026-10-29

### Added

- *(stream)* the viewer opens at once and says it is joining
- stream and watch from the app
- the app streams and watches in processes of its own
- *(capture)* recording on Linux under X11, picture only
- Shuttercrab adds itself to the app launcher on Linux
- the selection overlay on Linux under X11
- start Shuttercrab with --screenshot, --capture-bar or --record
- *(capture)* a live stream can send its sound as Opus
- *(capture)* a live stream can send its pictures as 10-bit AV1
- *(capture)* a live stream can send its pictures as 10-bit HEVC
- *(capture)* a live recording can be sent smaller, and played as it changes
- *(capture)* the live player keeps picture and sound exactly together
- *(capture)* our own live player, and PCM sound for live recordings
- *(capture)* spike S0 of live streaming, the recorder to a live player
- *(capture)* screenshots on Linux under X11
- *(connect)* connect through Cloudflare's relay by default
- *(spike)* online, the sound has a stream of its own, sent first
- *(connect)* two Shuttercrabs meet on Cloudflare, then connect directly
- *(platform)* secrets kept encrypted, and links that open Shuttercrab
- *(platform)* the recording border on Linux under X11
- *(platform)* starting at sign-in on Linux
- *(platform)* Linux tray menu items show their hotkeys
- *(platform)* the tray icon on Linux
- *(platform)* global hotkeys on Linux under X11
- *(platform)* copying on Linux under X11
- *(platform)* window mode on Linux under X11
- *(platform)* memory figures on Linux
- *(platform)* a Linux backend to start with

### Changed

- *(capture)* a live recording mixes its sound 20 ms behind, not 200

### Fixed

- a tray menu checkmark item stays one when unticked
- a taken hotkey's notice doesn't point at a missing tray
- without a tray, closing the main window quits
- the log leaves out D-Bus handshake chatter
- *(capture)* text keeps its colour in a live stream sent smaller
- *(capture)* a live stream keeps its delay across a change of quality
- *(capture)* the live player keeps as much sound in hand as the network needs
- *(capture)* the live player's sound no longer crackles as it settles
- *(capture)* the live player's clock is where the speakers are playing
- *(capture)* a live recording mixes its sound 50 ms behind
- *(capture)* a live recording always has a sound track
- *(connect)* closing waits for the other app inside the runtime
- *(connect)* tell the other app at once when a connection closes
- *(connect)* the stream ends cleanly when the other app closes it
- build without warnings off Windows
- *(platform)* dropping Linux hotkeys lets go of their keys
- *(platform)* Linux notifications stay up
- *(stream)* switching quality keeps COM's apartment up

### Other

- the OS's own name for things comes from the platform crate
- *(platform)* a hotkey's key is a key, not a Win32 code
- opaque window and monitor ids in shuttercrab-types
- *(capture)* put the Windows code behind sys/windows
- *(capture)* move the OS-neutral parts out of Windows files
- *(platform)* put the Windows code behind sys/windows
- streaming moves into shuttercrab-stream, for the app

## [0.1.25](https://github.com/jakeklassen/shuttercrab/compare/v0.1.24...v0.1.25) - 2026-10-10

### Fixed

- With two monitors, a selection let go of on the other monitor is now taken at once: the part on the monitor you started on, up to its edge. Before, nothing happened, the selection kept following the pointer with the button up, and the next click started over.
- Dragging a selection fast onto another monitor no longer leaves it short of the edge: it stays flush with the edge, and follows along it, until the pointer comes back.

## [0.1.24](https://github.com/jakeklassen/shuttercrab/compare/v0.1.23...v0.1.24) - 2026-10-09

### Fixed

- Quick redact finds email addresses in code editors, where the text is often read with a gap at the dot (jane@example . com).
- Quick redact finds a phone number that was read in pieces along one line, and hides it with one black box instead of several.

## [0.1.23](https://github.com/jakeklassen/shuttercrab/compare/v0.1.22...v0.1.23) - 2026-10-09

### Fixed

- A recording that opens while the graphics driver is restarting (during a driver update, say) now plays once the driver is back, instead of showing an error.
- When a recording stops because its display went away, the notification now says this can also be the graphics driver restarting: "the display was disconnected or turned off, or the graphics driver restarted".

## [0.1.22](https://github.com/jakeklassen/shuttercrab/compare/v0.1.21...v0.1.22) - 2026-10-08

### Added

- Text actions, as in Snipping Tool: with a screenshot open, press I (or the new button after Crop) and Shuttercrab reads its text, on your PC with Windows' own text recognition. The screenshot dims and each line of text is outlined. Drag across words, or use the arrow keys (Shift extends), to pick text; Ctrl+A picks it all, and Ctrl+C copies the pick, or all the text when nothing is picked, top to bottom with side-by-side text on one line.
- Quick redact (Q) blacks out the email addresses and phone numbers in one go, and says how many; Shift+Q chooses which and removes every redaction. R, or Redact text in the right-click menu, blacks out the text picked. Redactions are solid black boxes: Ctrl+Z takes them back, Copy and Save as include them, and copied text says [REDACTED] in their place.

## [0.1.21](https://github.com/jakeklassen/shuttercrab/compare/v0.1.20...v0.1.21) - 2026-10-07

### Added

- Recordings open in Shuttercrab's window when they are saved, ready to play, as Snipping Tool does. Each opens paused on its first picture, with a play bar at the bottom: play or pause, the time, a slider to move through it, its length, and the volume, whose button opens a slider with mute. Keys: Space plays or pauses, Left and Right go five seconds back or forward, Home and End go to the start and the end, Up and Down change the volume, and M mutes. While playing, the bar fades and comes back when the pointer moves. The volume is remembered. Settings > Recording > "Open in Shuttercrab's window" turns this off.
- With a recording open, Copy (Ctrl+C) puts the video file on the clipboard, to paste into a folder or a chat, and Save as (Ctrl+S) saves a copy where you choose. The ⋯ menu has Show in folder and Open with. Clear (X, or Ctrl+W) closes the recording, and Ctrl+Z brings it back where it was.

## [0.1.20](https://github.com/jakeklassen/shuttercrab/compare/v0.1.19...v0.1.20) - 2026-10-07

### Added

- In a window recording, the system sound can be only that window's app: a game or a video, without your music, calls or notifications. Beside the speaker switch on the recording bar, "This app" or "All sound" (B) chooses, before and while recording; Settings > Sound sets which it starts with (this app, by default).

### Fixed

- Recordings with all system sound had the sound about a fifth of a second behind the picture. It is in sync now, and switching between this app's sound and all of it leaves no gap.

## [0.1.19](https://github.com/jakeklassen/shuttercrab/compare/v0.1.18...v0.1.19) - 2026-10-07

### Added

- Clear (the X after Undo and Redo, or Ctrl+W) takes the screenshot away and puts the window back to its start view. Nothing is asked first: Ctrl+Z, or "Bring the screenshot back", restores it with your markup, and the window exactly where it was, until your next capture.
- The window's toolbar fits narrow windows, as Snipping Tool's does: narrower than one row of tools, the drawing tools, crop, Undo, Redo and Clear move to a bar at the bottom, and the capture targets fold into one menu. The window no longer shrinks so far that tools are cut off.

## [0.1.18](https://github.com/jakeklassen/shuttercrab/compare/v0.1.17...v0.1.18) - 2026-10-07

### Added

- Record a window (W in Record mode): click a window, and the recording follows it wherever it goes. Only that window is recorded, so whatever passes in front of it stays out.
  - Resize it, or maximise it, and the video keeps the size it started at, with the window fitted inside and dark bars where its shape no longer matches.
  - Minimise it and the recording pauses, with the reason on the bar; restore it and recording carries on. Apps that hide their window instead pause the same way.
  - Close it and the recording stops and is saved, and the notification says why. Closed before recording starts, the ready bar or the countdown simply goes away.
  - The dashed border and the recording bar move with the window, and the pointer is left out while you drag or resize it, so it does not jump about in the video.

### Fixed

- Windows' busy "loading" pointer no longer shows in the first seconds of a recording.

## [0.1.17](https://github.com/jakeklassen/shuttercrab/compare/v0.1.16...v0.1.17) - 2026-10-06

### Added

- Recordings can have sound: what your speakers or headphones play, your microphone, or both, mixed into one track. Both are off unless switched on in Settings > Sound, so nothing is recorded by surprise; Settings also chooses which microphone.
- A ready bar before each recording, as in Snipping Tool: after you choose the area, the bar waits with Start (Enter) and Cancel (Esc), and switches for the microphone (M) and the system sound (A) that start from your settings and apply to that recording only. The microphone list (Down) chooses which one, and remembers it for next time. The switches stay while recording, so either sound can be turned on or off mid-take. A microphone that is off is never opened.

### Fixed

- Clicking a button on the recording bar works the first time. Before, the click that gave the bar the keyboard moved its buttons, so it was missed, and a second click could land on Pause instead.

## [0.1.16](https://github.com/jakeklassen/shuttercrab/compare/v0.1.15...v0.1.16) - 2026-10-06

### Fixed

- In the window's menus (More and the delay), Tab moves to the next item and Shift+Tab to the one before. Tab did nothing there before.

## [0.1.15](https://github.com/jakeklassen/shuttercrab/compare/v0.1.14...v0.1.15) - 2026-10-06

### Added

- Crop, as in Snipping Tool: the crop button (or C) shows the whole screenshot with a frame on the part kept. Drag a corner or an edge to resize it, the inside to move it; Tab and the arrow keys do the same from the keyboard, and the frame's size shows as it changes. Apply (Enter) keeps it, Cancel (Esc) leaves it as it was. Nothing is lost: opening crop again can widen it, and undo takes a crop back. Copy and Save give the cropped image.
- Over the crop frame, the pointer shows which way each corner and edge drags. Over a zoomed-in screenshot it shows an open hand where it can move (hold Space, or put the tool down), and a closed hand while moving it.
- A setting to turn the window's single-key shortcuts (N for New, P for the pen and the like) on or off, in Settings > General. They're off for now, so a stray key press does nothing; Ctrl shortcuts and Escape always work.

### Fixed

- A drag that ended over a button, such as Apply, Discard or a toolbar button, no longer pressed it. Buttons now need a click.
- Pressing a key no longer hides the pointer.

## [0.1.14](https://github.com/jakeklassen/shuttercrab/compare/v0.1.13...v0.1.14) - 2026-10-06

### Added

- Shapes, as in Snipping Tool: G, or the Shapes button, shows a bar over the screenshot with Rectangle (R), Oval (O), Line (L) and Arrow (A), then Fill (F) and Outline (T). Each has 30 colours, Transparent first, and an opacity; Outline has a size from 1 to 24. Drag to draw; hold Shift for a square, a circle, or a line at 45°. Your choices are remembered.
- A shape stays selected after you draw it: drag it to move it, a corner to resize it, or the button above it to rotate it. Arrows move it a pixel, Shift+arrows resize it, Alt+Left and Alt+Right turn it 15°, Delete removes it, and right-click offers Delete and quarter and half turns. Fill, Outline and size change the selected shape.
- Select (V) picks up any shape you drew earlier, to change it again.
- Emoji (E) in the Shapes bar: Snipping Tool's 18, which land in the middle of the view, ready to move, resize and rotate.
- Settings has a Notices page, with the licence of the emoji's art (Microsoft's Fluent Emoji).

## [0.1.13](https://github.com/jakeklassen/shuttercrab/compare/v0.1.12...v0.1.13) - 2026-10-06

### Added

- Print Screen can be a hotkey, on its own or with Ctrl, Alt or Shift: click a hotkey in Settings and press it. While Windows keeps Print Screen for Snipping Tool, Settings says so, with a button to the Windows setting that lets it go.
- A second screenshot hotkey, "Screenshot an area with this window" (Ctrl+Alt+Shift+S to start with), takes an area screenshot with Shuttercrab's window left in the picture.

### Fixed

- Starting a capture any way, by hotkey, the tray or the Capture Bar, now hides Shuttercrab's window while you choose, as Snipping Tool does, so it is not in the way. It comes back showing the screenshot.
- When Shuttercrab's window shows a new screenshot, it now takes the keyboard, so Ctrl+C copies it from there.

## [0.1.12](https://github.com/jakeklassen/shuttercrab/compare/v0.1.11...v0.1.12) - 2026-10-05

### Added

- The eraser, as in Snipping Tool: X, or its button in the toolbar, then drag over marks to take them off whole; the screenshot itself is never touched. Press X again, or click the eraser in hand, for Erase all mark-ups (or Enter). Each drag, and Erase all, undoes in one go.
- The pen, highlighter and eraser buttons show their keys, P, H and X.
## [0.1.11](https://github.com/jakeklassen/shuttercrab/compare/v0.1.10...v0.1.11) - 2026-10-05

### Added

- Draw on a screenshot in Shuttercrab's window, with Snipping Tool's pen and highlighter. P picks up the pen, H the highlighter; drag to draw, and hold Shift for a straight line. The highlighter has a slanted chisel tip and blends like highlighter ink, so text shows through it.
- Click the tool in hand, or press its key again, for its colours and size: the pen's 30 colours and the highlighter's 6, as in Snipping Tool. [ and ] change the size as you go, and the outline at the pointer shows it. Your choices are remembered.
- Undo and redo with Ctrl+Z and Ctrl+Y, or the arrows in the toolbar. With a tool in hand, Space+drag or Ctrl+drag moves the screenshot.
- Copy, Save as, Edit in Paint and Open with give the marked-up screenshot. The one saved automatically stays as it was taken.
- Copy now confirms with a check mark once the screenshot is on the clipboard.
## [0.1.10](https://github.com/jakeklassen/shuttercrab/compare/v0.1.9...v0.1.10) - 2026-10-04

### Added

- Screenshots open in Shuttercrab's window, as in Snipping Tool. One taken from the window comes back showing it; one taken with a hotkey or the Capture Bar shows there too, without taking the keyboard from the app you're in, so you can still paste it straight away. Turn this off in Settings, under After a capture, to keep only the thumbnail. Clicking the thumbnail, or a screenshot's notification, also opens it in the window instead of Photos.
- The window shows a screenshot at full size, or at most half the screen for a big one, scaled to fit. Zoom with Ctrl+scroll, Ctrl+plus and Ctrl+minus; Ctrl+0 fits it and Ctrl+1 shows it at full size. Scroll or drag to move around a zoomed-in screenshot.
- Copy (Ctrl+C) and Save as (Ctrl+S) for the screenshot shown, and in the ⋯ menu Edit in Paint (E), Open with… and Show in folder.
## [0.1.9](https://github.com/jakeklassen/shuttercrab/compare/v0.1.8...v0.1.9) - 2026-10-04

### Fixed

- Restart to update could fail over and over, coming back on the old version with the update still on offer. It happened when something opened from Shuttercrab, such as Photos showing a screenshot, was still running, even in the background after its window closed. Shuttercrab no longer starts programs inside its own install folder, so they can't get in the way. Updating to this version still needs anything you opened from Shuttercrab closed first, Photos included.
## [0.1.8](https://github.com/jakeklassen/shuttercrab/compare/v0.1.7...v0.1.8) - 2026-10-04

### Changed

- Nothing you can see: this release reorganises the code so it is easier to read and change. Long functions are now short, named steps; screenshots and recordings share their HDR conversion code; and the code that reads graphics memory directly explains why that is safe. Screenshots convert to exactly the same pixels as before.

### Fixed

- Stopping a recording could wait forever if an earlier command to the recorder had failed partway through.
- When Shuttercrab can't check for updates (for example, a copy that wasn't installed), the log now says why.
## [0.1.7](https://github.com/jakeklassen/shuttercrab/compare/v0.1.6...v0.1.7) - 2026-10-04

### Performance

- Recording costs games less. In Cyberpunk 2077's benchmark at 4K with HDR and the GPU fully loaded, recording now takes about 7.5% off the frame rate instead of about 10%, a little less than OBS on the same capture method. The recorder checks HDR content 15 times a second instead of on every frame, without waiting for the GPU.

### Fixed

- A repeated frame (on a still screen, or at the end of a recording) could let its texture be reused while the encoder still had it.
## [0.1.6](https://github.com/jakeklassen/shuttercrab/compare/v0.1.5...v0.1.6) - 2026-10-03

### Added

- The main window shows which version is running, quietly, at the bottom. When a newer release has downloaded, that line becomes a Restart to update button (or press U), as well as the item in the tray menu.
## [0.1.5](https://github.com/jakeklassen/shuttercrab/compare/v0.1.4...v0.1.5) - 2026-10-03

### Performance

- Much less memory while you choose what to capture. With two 4K monitors, the selection screen used to peak at about 770 MB for the second or two it was open; it now peaks at about 270–300 MB, and Shuttercrab goes back to about 90 MB afterwards as before. Each frozen screen is now held once instead of twice, the Freeform line no longer needs screen-sized drawing buffers, and the UI toolkit no longer allocates them for windows that never use them.
## [0.1.4](https://github.com/jakeklassen/shuttercrab/compare/v0.1.3...v0.1.4) - 2026-10-03

### Changed

- Clicking the tray icon opens Shuttercrab's window, and the tray menu starts with Open Shuttercrab, so a closed window is always one click away. The Capture Bar stays on Ctrl+Alt+C and in the tray menu.
## [0.1.3](https://github.com/jakeklassen/shuttercrab/compare/v0.1.2...v0.1.3) - 2026-10-03

### Added

- A main window, after Snipping Tool's. Start a capture with New (N), pick a screenshot or a recording (S, R) and what to capture: an area, a window, a display or a freeform shape (A, W, D, F). The window hides while you capture and comes back afterwards. Settings, the screenshots folder and Quit are in the ⋯ menu, and Settings opens in the same window.
- Freeform screenshots: draw around what to capture, and everything outside the shape is transparent. Also F in the Capture Bar.
- A delay for screenshots started from the window: 3, 5 or 10 seconds (T).
## [0.1.2](https://github.com/jakeklassen/shuttercrab/compare/v0.1.1...v0.1.2) - 2026-10-03

### Changed

- Starting Shuttercrab opens its window (for now, its settings), so it's on the taskbar as well as in the tray. Closing the window leaves Shuttercrab running in the tray; Settings in the tray menu opens it again. This replaces 0.1.1's separate taskbar button.
- Started at sign-in, Shuttercrab starts in the tray without opening its window.
## [0.1.1](https://github.com/jakeklassen/shuttercrab/compare/v0.1.0...v0.1.1) - 2026-10-03

### Added

- Screenshots and recordings work on every monitor. Area and Window cover all your screens, not only the one under the pointer, and Space switches them all between Area and Window.
- A taskbar button. Click it to open the Capture Bar. Turn it off in Settings, under General; the tray icon stays either way.
- The first time Shuttercrab starts, it opens Settings.

### Fixed

- In Window mode, clicking the hint at the top no longer captures the window behind it.
- "Where screenshots go" moved to the Screenshot page in Settings, beside the other screenshot settings.
## [0.1.0](https://github.com/jakeklassen/shuttercrab/releases/tag/v0.1.0) - 2026-10-02

The first release.

### Added

- Area, window and display screenshots, on the clipboard as PNG and saved to
  `Pictures\Shuttercrab`, with a thumbnail you can click to open or drag into
  another app.
- Colour that holds up with Windows HDR on: screenshots and recordings come
  out as you saw them, not washed out.
- Area and display recording to MP4, with pause, restart, discard and stop
  from the keyboard, a dashed border around the area, and an optional
  countdown.
- The Capture Bar (Ctrl+Alt+C), and hotkeys for everything, changeable in
  Settings.
- Shuttercrab's own bars, borders and thumbnails never appear in its
  captures.
- Updates from GitHub Releases, offered in the tray menu and never during a
  recording.
