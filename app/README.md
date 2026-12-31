# Side-eye, the app

A tray app for Windows 11 in Rust and Slint. It records which app or site is in front, shows the totals, and lets Cece comment on them. The design is in [`design/hallmark/side-eye`](../design/hallmark/side-eye/) and the spec in [`docs/egm/design_draft.md`](../docs/egm/design_draft.md).

## Run it

`side-eye.exe` is the whole program. Put it anywhere and open it. Your data is in `%LOCALAPPDATA%\side-eye\side-eye.db`. Set `SIDE_EYE_DATA` to another file to try things without touching your own.

## Build it

Needs Rust (MSVC) and Microsoft's C++ Build Tools with the Windows SDK.

```
cargo test
cargo build --release
```

| Command | Does |
|---|---|
| `SIDE_EYE_SHOTS=folder cargo test` | Writes a picture of every screen, face and eye. `SIDE_EYE_SCALE=1.5` changes the scale |
| `SIDE_EYE_LOOK=1 cargo test open_windows -- --nocapture` | Shows how each open window would be recorded |

## Where things are

| File | Job |
|---|---|
| `src/recorder.rs`, `src/tracker.rs` | What is in front, and the rules that turn it into time |
| `src/apps.rs`, `data/apps.txt` | Which app or site it is. Add sites to the text file |
| `src/store.rs`, `src/totals.rs` | The data file, and adding it up |
| `src/cece.rs`, `../data/lines` | What she says, and when |
| `src/face.rs`, `src/motion.rs` | Drawing and moving her face and her eye |
| `src/app.rs`, `src/fit.rs` | Numbers and jokes, ready for the screen |
| `src/win.rs`, `src/tray.rs`, `src/main.rs` | Windows, the tray icon, clicks and keys |
| `ui/` | The screens. All four colors are in `ui/theme.slint` |

## Different from the spec

* Her face is drawn in Rust as a picture, not from Slint shapes. The same code draws the tray eye, and both stay sharp at any scale.
* The windows are drawn by Slint into memory and shown by Side-eye itself, so the corners and shadow are smooth. The cost: **screen readers cannot read the panel.**
* Chrome gives no sign that a window is Incognito, so those sites are recorded. Settings says so. Edge and Firefox do say, and those count as the browser only. Other browsers have not been checked.
