# Side-eye, the app

A tray app for Windows 11 in Rust and Slint. It records which app or site is in front, shows the totals, and lets Cece comment on them. The design is in [`design/hallmark/side-eye`](../design/hallmark/side-eye/) and the spec is [`docs/designs/side-eye.md`](../docs/designs/side-eye.md).

## Run it

`side-eye.exe` is the whole program. Put it in a folder of its own and open it. Your data is in `%LOCALAPPDATA%\side-eye\side-eye.db`. Set `SIDE_EYE_DATA` to another file to try things without touching your own. A copy started that way runs beside the real one.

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
| `src/store.rs`, `src/seal.rs`, `src/totals.rs` | The data file, its encryption, and adding it up |
| `src/history.rs` | Showing the history file and saving a readable copy |
| `src/cece.rs`, `../data/lines` | What she says, and when |
| `src/face.rs`, `src/motion.rs` | Drawing and moving her face and her eye |
| `src/app.rs`, `src/fit.rs` | Numbers and jokes, ready for the screen |
| `src/update.rs`, `tests/update.ps1` | Fetching and starting new versions, and the pipeline's test of it. See [releasing](../docs/releasing.md) |
| `src/sound.rs` | The soft tap |
| `installer/side-eye.iss`, `tests/installer.ps1` | The installer, and the pipeline's test of it |
| `src/win.rs`, `src/tray.rs`, `src/main.rs` | Windows, the tray icon, clicks and keys |
| `ui/` | The screens. All four colors are in `ui/theme.slint` |

## When she says something new

New joke, in Settings, has two ways of working.

* **On a timer,** every 30 minutes, 1 hour (the default), 2 hours or 3 hours: her eye turns to you, and the line stays until the next one. If nothing new fits, she stays quiet.
* **Every time you open it:** each opening of the card or panel brings another line. From card to panel is one opening, and so is coming back within 30 seconds. Her eye only turns for a finished week or month, and that line is shown before any new joke.

No line comes back within 21 days. If you open Side-eye and everything that fits has been used, you get the one from longest ago. She brings up what she has mentioned least today first, then the rarest thing, then an app by name.

## Different from the spec

* Her face is drawn in Rust as a picture, not from Slint shapes. The same code draws the tray eye, and both stay sharp at any scale.
* The windows are drawn by Slint into memory and shown by Side-eye itself, so the corners and shadow are smooth. The cost: **screen readers cannot read the panel.**
* Chrome gives no sign that a window is Incognito, so those sites are recorded. Settings says so. Edge and Firefox do say, and those count as the browser only. Other browsers have not been checked.
