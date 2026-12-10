# GPUI and React, compared

After this comparison the GPUI app was removed (2026-12-10) and the React app kept: GPUI meant
fighting its rendering library (its text caret's width needed a fork), and Electron + React is
what T3 Code, Orca and Linear's desktop app use. The numbers below are why its cost was accepted.

The same app twice: `crates/app` (GPUI, Rust) and `desktop/` (Electron, React), over the same
hub. Measured by `script/compare` on 2026-12-10, on this Mac (Apple silicon, macOS 27), each app
over a throwaway data folder with its own hub, warm (not the first launch after signing).

|                                  | GPUI   | React (Electron) |
|----------------------------------|-------:|-----------------:|
| app size                         | 44 MB  | 296 MB           |
| cold start to panel on screen    | ~370 ms | ~1,000 ms       |
| memory, idle (all processes)     | 42 MB  | 113 MB           |
| processes                        | 1      | 4                |
| idle CPU                         | 0.5 %  | 1.0–1.2 %        |
| hub to screen, median            | 15 ms  | 7 ms             |
| hub to screen, 95th percentile   | 18 ms  | 12 ms            |

- **Size, start, memory:** GPUI is a single native process. Electron carries Chromium and
  runs a main process, a GPU process, a renderer per window and a network process. The first
  launch after a new signature adds ~2 s while macOS checks the bundle.
- **Hub to screen:** from when the hub kept a message another client sent until the frame
  after the one showing its row (`PICO_TRACE_FILE`; React waits two animation frames to match
  GPUI's next-frame callback). Both are within a frame or two of instant. React is a little
  faster here: GPUI's stream goes through a thread, a channel and its next frame.
- Not measured: hotkey to panel. Both just order an already-drawn window to the front.
