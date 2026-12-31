# Side-eye

> **Superseded on 2027-01-01.** Written for an earlier idea. Do not build from this. See [the brief](../concepts_brief.md).

*   **Author:** Sadiq Ali
*   **Status:** Draft
*   **Date:** 2027-01-01

--------------------------------------------------------------------------------

## Overview

Side-eye is a Windows desktop app that records time spent in apps and known websites. A small widget on the wallpaper shows today's total and one dry remark. Clicking the widget or its tray icon expands the same window into Today, Week and Month views.

It is one Rust program with a Slint interface and one local data file. It never uses the internet.

## The Problem

It is easy to finish a day at a PC with no idea where the time went. Existing trackers answer that with dashboards you must remember to open. Side-eye keeps the answer on the desktop and gives you a reason to look: the remark.

## Goals

*   Record the foreground app automatically, with one question on first launch and nothing else to set up.
*   Separate known sites, such as YouTube and Gmail, from general browser time.
*   Show today's total and at most one remark on the wallpaper.
*   Show Today, Week and Month inside the same window.
*   Stay within the budgets in [Non-Functional Requirements](#non-functional-requirements).
*   Be worth keeping: the author opens it on at least 8 of the first 14 days, judged by hand.

## Non-Goals

*   Projects, billing, manual entries, corrections or exports.
*   Notifications, goals, limits or app blocking.
*   AI-generated text, accounts, sync, telemetry or automatic updates.
*   Recording page titles, web addresses, keystrokes or screenshots.
*   Mac, Linux, or more than one Windows user sharing a data file.

## Open Questions

*   **Visual direction:** A ("Mourning card") or B ("Lumen"), each made with a different design skill, Impeccable and Hallmark. Both use the same layout. The choice changes the theme file, the fonts and whether the window has rounded corners. It must be picked before Phase 3.

## Critical User Journeys (CUJs)

### CUJ 1: Glance

*   **Given**: Side-eye is running and Figma has been in front for two hours today.
*   **When**: The user presses Win+D.
*   **Then**: The widget is visible on the desktop within one second, showing the total and either a remark or "Mostly Figma."

### CUJ 2: Expand and collapse

*   **Given**: The widget is collapsed.
*   **When**: The user clicks it, or clicks the tray icon.
*   **Then**: The window opens in front of other windows, on Today unless a period is waiting (see [Where a click leads](#the-window)). Esc, the collapse button, or clicking another window returns it to the wallpaper.

### CUJ 3: Read last week

*   **Given**: It is Monday and last week has at least one hour recorded.
*   **When**: The user first uses the PC that day.
*   **Then**: The widget shows a `week_ready` line for the rest of that day. Clicking the widget opens Week on last week, and the line goes away.

### CUJ 4: Hush before a call

*   **Given**: A remark is showing.
*   **When**: The user clicks the hush button or picks Hush in the tray menu.
*   **Then**: All remarks vanish at once from the widget and the views. They stay hidden, including after a restart, until hush is turned off. App names and times stay visible.

### CUJ 5: Step away

*   **Given**: Figma is in front.
*   **When**: The user leaves the PC for 40 minutes.
*   **Then**: Figma's time stops at the last mouse or keyboard input. Coming back does not count as a new visit.

## Technical Plan (Architecture)

```text
 Windows events ──> tracker thread ──> SQLite file
 (app, title,         │                   │
  lock, sleep)        │ "changed"         │ totals
                      v                   v
                  UI thread (Slint) <── queries + remark picker
                   │            │
            widget window    tray icon
```

**Two threads.** The tracker thread owns the Windows event hooks and is the only thread that writes or deletes sessions and targets. The UI thread runs Slint, reads totals and writes settings and shown remarks. The tracker tells the UI that something changed through `slint::Weak::upgrade_in_event_loop`. Each thread has its own SQLite connection, in WAL mode with a 2-second busy timeout.

### What counts as time

*   A **target** is an app or a known site. A **session** is one unbroken stretch in one target.
*   The foreground window decides the target. Windows reports changes through event hooks, so there is no constant polling. A 5-second timer checks for idle time, and saves the current end time every 60 seconds.
*   Sessions shorter than 2 seconds are discarded, so Alt+Tab does not create noise.
*   **Short detours:** returning to the same target after a discarded session, or after an unrecorded window such as the taskbar, starts a new session that is not a visit. The detour itself is not counted.
*   A **stretch** is a run of sessions in the same target with gaps under 60 seconds. Remarks and facts about long stretches use this, and its length leaves out the gaps.
*   **Idle, most targets:** after 3 minutes without input, the session ends at the last input. Until then, time is saved and shown only up to the last input, so totals never go backwards. Long reading without scrolling is cut short.
*   **Idle, `passive` targets** (video sites, video players and call apps): time keeps counting without input for up to 120 minutes, then the session ends at that point. A video in an empty room can therefore add 120 minutes, and a longer film watched without touching the mouse stops there. Both are accepted.
*   **Lock, sleep and shutdown** end the session. If the 5-second timer finds that more than 30 seconds passed since it last ran, the session ends at the previous tick.
*   **Midnight** splits a session in two, once its counted time passes midnight. A day is a local calendar day, and each session stores its local date when written. Changing time zone does not rewrite old days.
*   **Visits** count only sessions started by switching to a target. Sessions resumed after idle, lock or midnight do not count.
*   The desktop, taskbar, lock screen and Side-eye itself are never recorded.

### Recognizing apps and sites

The app name is the program file's description, or its file name if there is none. If Windows will not say which program owns a window, the target is "Unknown app".

For Chrome, Edge, Firefox, Brave, Opera and Vivaldi, Side-eye reads the window title in memory, removes the browser's own ending, and compares the last part with a built-in list. Exact steps are in [Recognition data](#recognition-data). For example, `Lo-fi beats - YouTube - Google Chrome` becomes YouTube. The title is then dropped. It is never written to disk or to a log.

*   No match: the time counts under the browser's name.
*   Private windows: counted under the browser's name when the browser marks them in its title. This marker varies by browser and language and is unproven. Phase 1 checks each browser, and the About window names any where a site name can still be recorded.
*   A site with a matching desktop app, such as Figma, shares one target with it.

### Remarks

Remarks are fixed lines in [voice.md](../voice.md), chosen by rules over real numbers. Every rule is checked once a minute while the user is active and hush is off.

| Rule | Priority | Fires when | Slot values |
|---|---|---|---|
| `month_ready` | 1 | First active day of a month, and last month has 1 hour or more and has not been opened | None |
| `week_ready` | 2 | First active day of a week, and last week (Monday to Sunday) has 1 hour or more and has not been opened | None |
| `late_night` | 3 | It is 00:00 to 04:59 and there are 10 minutes of activity since midnight | `{time}` now |
| `long_stretch` | 4 | The current stretch is 90 minutes or longer and is not `passive` | `{t}` and `{h}` of the stretch |
| `video` | 5 | One `video` target reaches 2 hours today | `{t}`, `{h}` its time today |
| `many_visits` | 6 | One target has 40 or more visits today, averaging under 60 seconds | `{t}`, `{n}` its visits today |
| `one_app` | 7 | Today is 3 hours or more, and one target is 60% or more of it | `{t}`, `{h}` its time today |
| `late_start` | 8 | Today's first activity was between 12:00 and 17:00, within the last 30 minutes | `{time}` of first activity |
| `weekend` | 9 | It is Saturday or Sunday with 3 hours or more | `{h}` today's total, `{t}` today's top target, `{weekday}` today |

*   The lowest priority number wins. Within a rule, the line shown longest ago is used, with unseen lines first in random order. A rule therefore never runs dry.
*   If two targets satisfy a rule, the one with more time today wins, then alphabetical order.
*   At most three remarks a day, at least two hours apart. The same rule waits three days before firing again. Expect roughly three to ten remarks a week.
*   `week_ready` and `month_ready` ignore those limits. The line stays until the period is opened or the day ends, so it cannot block other remarks for long. If both are waiting, month shows first.
*   Clock times read like `2:14 AM`.
*   Numbers are fixed when a remark is chosen. A remark stays until another replaces it or midnight passes.
*   With no remark, or with hush on, the widget says "Mostly {top target}." Below 1 minute of activity today, it shows only the total.

Five more rules have lines ready in `voice.md` but are not in the first version: `return`, `brief_open`, `streak`, `early_finish` and `short_day`. They need days or weeks of history, so they cannot help prove the idea in its first two weeks.

### The window

One Slint window has two sizes.

| | Collapsed | Expanded |
|---|---|---|
| Size | 300 × 124 | 300 × 520 |
| Position | Where the user left it; first run is 24 px from the top right of the main screen | Same corner, moved inward if it would leave the screen. From the tray: in the corner of the work area nearest the mouse pointer, 12 px from its edges |
| Layer | Behind other windows, above the wallpaper | In front until it loses focus |
| Keyboard | Does not take focus | Takes focus |

Windows has no supported way to place an app's own widget on the wallpaper, so Side-eye uses an ordinary borderless window kept at the back. When Show Desktop is active, the desktop itself moves in front of ordinary windows. Side-eye detects this by checking whether the desktop window is above it, and raises itself for as long as Show Desktop is active. Clicking the taskbar or Start menu during that time does not lower it. It does not attach to Windows' internal wallpaper window, because that is undocumented and has changed between Windows releases. **Phase 0 exists to prove this works before anything else is built.**

**Where a click leads:** a click on the widget or tray icon opens last month if `month_ready` is showing, last week if `week_ready` is showing, and otherwise Today. With hush on, it always opens Today. A period counts as opened once it is displayed by any route. The settings `opened_week` and `opened_month` store the latest one opened. Clicking the tray icon while expanded collapses the window.

**First launch** opens expanded with one line and one question: "Start with Windows?" with Yes and Not now. The answer can be changed in the tray menu.

The user drags the collapsed widget to move it. A press that moves less than 4 px is a click. If its screen is disconnected, it returns to the first-run position on the main screen.

### Views

All three views share a header: Today, Week and Month tabs, a hush button and a collapse button.

*   **Today:** total, remark, then up to six targets with a bar and a time. Anything after that is one "Everything else" row.
*   **Week:** total, seven daily bars, top three targets, three facts, closing line.
*   **Month:** the same, with one bar per day of the month.
*   **Facts:** busiest day, most visited target, longest stretch. Ties go to the earlier day or to alphabetical order.
*   **Closing line:** compares the total with the period before it. For a period still in progress, it is hidden. The line is chosen from the period's start date, so it never changes.
*   Week and Month have previous and next buttons. They stop at the first recorded period and the current one.
*   Bars are scaled to the largest value in the view. Times read `3h 40m`, `37m`, or `<1m`.

**States:** first launch, empty period, normal, more than six targets, long names (cut with an ellipsis), hush on, and data file unreadable. Fixed text for first launch, empty periods and errors is in [voice.md](../voice.md).

### Tray icon

Hover shows "6h 12m today. Mostly Figma." Click expands or collapses the window. Right-click opens the menu: **Hush**, **Show on desktop**, **Start with Windows**, **Forget everything…**, **About**, **Quit**. These are the only settings. Hush, Show on desktop and Start with Windows are on/off items. Show on desktop is on by default. Start with Windows follows the first-launch answer. If Show on desktop is off, the tray icon still opens the expanded view.

Windows 11 does not let apps add their own hover panels or widgets to the taskbar itself. It may also hide new tray icons under the arrow until the user drags them out.

### Visual direction

The layout, sizes and behavior above are shared. Both directions are flat, opaque and drawn with solid colors, because the lightweight renderer handles those well. Mockups: [comparison image](../design/directions.png).

| | A. Mourning card (Impeccable) | B. Lumen (Hallmark) |
|---|---|---|
| Idea | Victorian mourning stationery: pale card, heavy black border | A dark console with a literary voice |
| Background / text | `#F1F2F0` / `#161817` | `#07040F` / `#F2F0F6` |
| Secondary text | `#5A5F5C` | `#9F98AB` |
| Bars / selected | `#161817` / `#7A1F2B` | `#4A4359` / `#F7A85B` |
| Remark font | Libre Caslon Text | Instrument Serif |
| Interface font | Libre Franklin | Geist |
| Corners | Square, 6 px border | 10 px, 1 px border |
| Gothic through | Reference and restraint | Darkness and warmth |
| Risk | Bright on a dark wallpaper | Closer to familiar dark-mode apps |

The accent color marks only the selected tab, the focus outline, the top target and the tallest day.

| Shared measure | Value |
|---|---|
| Total, collapsed / expanded | 26 px / 38 px, weight 500 |
| Remark, collapsed / expanded | A: 14 / 16 px. B: 19 / 23 px |
| Rows, tabs, facts / day labels | 13 px / 12 px, weight 400; selected tab 500 |
| Padding, including border | 18 px (A), 17 px (B) |
| Target row / bar | 37 px tall in total / 4 px bar |
| Day chart | 72 px tallest bar, 8 px gaps in Week, 2 px in Month |
| Buttons | 16 px icon in a 32 px target |

### Motion

React Bits components need React and a browser, so they cannot run in Slint. They are references for behavior, rebuilt with Slint's own animations.

| Moment | Behavior | Reference |
|---|---|---|
| Total changes | Only the changed digits roll, 180 ms | A rolling counter |
| New remark | Words fade in one after another, 40 ms apart, 400 ms at most | React Bits text reveal, without blur |
| Expand | The window changes size at once, then content fades in over 120 ms | None |

Nothing loops. If Windows' animation effects are off, every change is instant.

### Data

One file: `%LOCALAPPDATA%\side-eye\side-eye.db`.

```sql
PRAGMA user_version = 1;
CREATE TABLE target  (id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE,
                      label TEXT NOT NULL,
                      video INTEGER NOT NULL DEFAULT 0, passive INTEGER NOT NULL DEFAULT 0);
CREATE TABLE session (id INTEGER PRIMARY KEY, target_id INTEGER NOT NULL REFERENCES target(id),
                      day TEXT NOT NULL,            -- local date, YYYY-MM-DD
                      start_utc INTEGER NOT NULL,   -- seconds
                      end_utc INTEGER NOT NULL,
                      utc_offset_min INTEGER NOT NULL,
                      is_visit INTEGER NOT NULL,
                      CHECK (end_utc >= start_utc));
CREATE INDEX session_day ON session(day, target_id);
CREATE INDEX session_target ON session(target_id, end_utc);
CREATE TABLE remark  (id INTEGER PRIMARY KEY, rule TEXT NOT NULL, line INTEGER NOT NULL,
                      text TEXT NOT NULL, day TEXT NOT NULL, shown_utc INTEGER NOT NULL);
CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL);
```

A session is inserted once it reaches 2 seconds, and its end time is updated every 60 seconds and when it closes. A crash loses at most about 60 seconds, and never adds time. History is kept until the user picks **Forget everything**.

| Setting | Format | Default |
|---|---|---|
| `hush`, `show_on_desktop`, `onboarded` | `0` or `1` | `0`, `1`, `0` |
| `position` | `x,y` in physical pixels | None: use the first-run position |
| `opened_week` | Monday's date | None |
| `opened_month` | `YYYY-MM` | None |

Start with Windows is read from the registry, not stored here.

**Forget everything** deletes all targets, sessions, remarks, `opened_week` and `opened_month`, then shrinks the file and empties its WAL file. It keeps `hush`, `show_on_desktop`, `onboarded` and `position`. The tracker thread does it. "Hi. Have we met?" then replaces the remark until the next remark or midnight.

## Alternatives Considered

### Alternative A: Direct2D, drawn by hand

*   **Pros**: Lowest expected memory; sharp Windows text.
*   **Cons**: Every design change is a code change, with no live preview.
*   **Reason for Rejection**: Rejected by author: being able to restyle the interface with a live preview matters more than the smallest memory use.

### Alternative B: Tauri

*   **Pros**: Full HTML and CSS; React Bits works unchanged.
*   **Cons**: Runs Microsoft's WebView2 browser engine for as long as the widget is visible.
*   **Reason for Rejection**: Rejected on weight: the widget is always visible, so that cost never goes away.

### Alternative C: HTML reports beside a native widget

*   **Pros**: Reports are quick to design and use no memory when closed.
*   **Cons**: Two interfaces, and reports leave the app.
*   **Reason for Rejection**: Rejected by author: everything must be in the desktop UI.

### Alternative D: Attach to Windows' internal wallpaper window

*   **Pros**: The widget stays on the desktop without z-order handling.
*   **Cons**: Undocumented, and sits behind desktop icons, where clicks do not reach it.
*   **Reason for Rejection**: The widget must be clickable and survive Windows updates.

### Alternative E: Plain text log instead of SQLite

*   **Pros**: No database code in the program.
*   **Cons**: Period totals and remark history need hand-written indexing and crash repair.
*   **Reason for Rejection**: SQLite adds roughly 1 to 2 MB and removes that work.

### Alternative F: Read the address bar, or install a browser extension

*   **Pros**: Knows the real site, even when the title does not name it.
*   **Cons**: Reading the address bar uses Windows' accessibility interface, which can slow browsers and breaks when their layout changes. An extension must be installed in every browser and can see every page.
*   **Reason for Rejection**: Both cost more, in weight or privacy, than some unrecognized sites do.

--------------------------------------------------------------------------------

## Risks and Mitigations

| Risk | How we find out | Response |
|---|---|---|
| Widget disappears with Show Desktop | Phase 0 exit check | Author picks tray-only (drops CUJ 1 and the wallpaper goal) or always on top (drops "behind other windows") |
| Slint uses too much memory | Phase 0 measurement | Over 40 MB with an empty window: return to the Direct2D decision |
| Titles do not identify sites | Phase 1 title collection | Drop that site; its time counts under the browser |
| A private window's site name is recorded | Phase 1 check per browser | Name the browser in About, and let the author decide whether to turn off its site recognition |
| Windows hides the tray icon | Expected on Windows 11 | First launch says where to find it; the widget still works |
| The voice gets old | Two-week test | Write more lines, or lower the daily limit |

--------------------------------------------------------------------------------

## Non-Functional Requirements

**Budgets**, measured on the release build after 10 minutes of normal use:

| Measure | Limit |
|---|---|
| Private memory, collapsed | 40 MB |
| Private memory, expanded | 60 MB |
| CPU, collapsed, averaged over 10 minutes | 0.1% of total |
| Program size | 15 MB |
| Internet connections | None |

These are targets, not measurements. Phase 0 measures memory with an empty window. If that alone is over 40 MB, stop and return to the Direct2D decision.

**Privacy:** Any program running as the same Windows user can read the data file. It holds app names, known site names and times. It is not encrypted, and the About window says so.

**Failure handling:** If the data file cannot be opened, tracking stops and the widget says so. If a write fails, the tracker keeps up to 10 minutes of writes in memory and retries every 5 seconds. After that it drops them and shows the same message until a write succeeds. The file is never replaced or deleted automatically. A newer `user_version` than the program knows is treated the same way.

**Support:** Windows 11 23H2 or later, 64-bit. Windows 10 may work but is untested.

**Licensing:** Side-eye's code is MIT. Slint is used under its Royalty-free 2.0 license, which requires visible attribution. The About window contains Slint's `AboutSlint` element for this. Both font pairs must ship with their license files.

**Accessibility:** All expanded controls work by keyboard with a visible focus outline. Text meets 4.5:1 contrast. Bars have text values, so color is never the only signal.

### Future Improvements

*   Hide the window from screen capture while hush is on.
*   Let the user add sites to the list.
*   Add the five remark rules that need more history.

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Work in order. Each phase must build and pass its checks before the next begins.

### Dependencies

| Crate | Version | Features |
|---|---|---|
| `slint` | 1.19.1 | no defaults; `std`, `compat-1-2`, `backend-winit`, `renderer-software`, `accessibility`, `system-tray`, `raw-window-handle-06` |
| `slint-build` | 1.19.1 | default, build only |
| `winresource` | 0.1.34 | default, build only; embeds icon and version |
| `windows` | 0.101.0 | `Win32_Foundation`, `Win32_Graphics_Dwm`, `Win32_Graphics_Gdi`, `Win32_Storage_FileSystem`, `Win32_System_LibraryLoader`, `Win32_System_Power`, `Win32_System_Registry`, `Win32_System_RemoteDesktop`, `Win32_System_Threading`, `Win32_UI_Accessibility`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_UI_WindowsAndMessaging` |
| `raw-window-handle` | 0.6.2 | default |
| `rusqlite` | 0.44.0 | `bundled` |
| `chrono` | 0.4.46 | no defaults; `clock` |
| `serde` / `toml` | 1.0.230 / 1.2.3 | `derive` / default |
| `fastrand` | 2.5.0 | default |

Versions were current on 2027-01-01. If the compiler asks for one more `windows` feature, adding it is allowed; adding a crate is not. Needs Rust 1.95 or later and the Visual Studio C++ Build Tools. `Cargo.lock` is committed. Release profile: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`.

### Shared types

```rust
struct Target { key: String, label: String, video: bool, passive: bool }
enum Event { Focus(Target), FocusNone, Tick { last_input: i64 }, Lock, Unlock, Suspend, Resume, Stop }
enum Write { Open { target: Target, start: i64, end: i64, is_visit: bool },  // becomes the open row
             Extend { end: i64 },                                        // open row only
             Close { end: i64 } }                                        // open row only
struct Stretch { key: String, label: String, passive: bool, secs: i64 }
struct Row { key: String, label: String, video: bool, passive: bool, secs: i64, visits: u32 }
struct Totals { secs: i64, rows: Vec<Row>, days: Vec<(NaiveDate, i64)>, first: Option<i64>, longest: Option<Stretch> }
struct Facts { now: DateTime<Local>, today: Totals, since_midnight: i64, stretch: Option<Stretch>,
               week_waiting: bool, month_waiting: bool }
struct Shown { rule: String, line: usize, at: i64 }
struct Remark { rule: String, line: usize, text: String }
enum ToTracker { Forget, Stop }
enum ToUi { Changed { stretch: Option<Stretch> }, Foreground(isize), Forgot, StoreFailed, StoreOk }
```

Times are UTC seconds. `store.rs` remembers the id of the open row, so `SessionMachine` never sees database ids. It also splits writes at local midnight. The UI sends `ToTracker` through a standard Rust channel, then wakes the tracker with `PostThreadMessageW`. The tracker sends `ToUi` through `upgrade_in_event_loop`.

```rust
// store.rs
fn open(path) -> Result<Store>;             fn apply(&mut self, &[Write]) -> Result<()>;
fn totals(&self, from: NaiveDate, to: NaiveDate) -> Result<Totals>;
fn first_day(&self) -> Result<Option<NaiveDate>>;
fn shown(&self) -> Result<Vec<Shown>>;      fn save_remark(&self, &Remark, now) -> Result<()>;
fn get(&self, key) -> Result<Option<String>>;  fn set(&self, key, value) -> Result<()>;
fn forget(&mut self) -> Result<()>;
```

### Recognition data

**Steps:** remove invisible characters; remove the first matching browser ending; for Edge, also remove a trailing profile name and `and N more pages`; split on ` - `, ` – `, ` — `, ` | `, ` · `, ` / ` and ` : `; take the last part; trim it; remove a leading `(n)`; compare without case. If nothing matches and the browser is Chrome, Edge or Brave, try once more without the last part, because it may be a profile name.

| Browser | Program | Ending | Private marker to check |
|---|---|---|---|
| Chrome | `chrome.exe` | `- Google Chrome` | `Incognito` |
| Edge | `msedge.exe` | `- Microsoft Edge` | `InPrivate` |
| Firefox | `firefox.exe` | `— Mozilla Firefox` | `Private Browsing` |
| Brave | `brave.exe` | `- Brave` | `Private` |
| Opera | `opera.exe` | `- Opera` | `Private` |
| Vivaldi | `vivaldi.exe` | `- Vivaldi` | `Private` |

These endings and markers are expected values, to be confirmed in Phase 1.

For most entries, the title to match is the label itself: Gmail, Google Docs, Google Sheets, Google Slides, Google Drive, Google Calendar, GitHub, Claude, ChatGPT, LinkedIn, X, Instagram, Facebook, Pinterest, Behance, Dribbble, Wikipedia, Stack Overflow. The slug is the label in lower case with hyphens. The rest:

| Label | Titles | Apps | Flag |
|---|---|---|---|
| YouTube, Netflix, Twitch, Disney+ | The label | None | `video` |
| Prime Video | `Prime Video`, `Amazon Prime Video` | None | `video` |
| Reddit | `Reddit`, or starts with `r/` | None | None |
| Amazon | Starts with `Amazon.` | None | None |
| Figma | The label | `figma.exe` | None |
| Notion | The label | `notion.exe` | None |
| Slack | The label | `slack.exe` | None |
| Discord | The label | `discord.exe` | None |
| WhatsApp | The label | `whatsapp.exe` | None |
| Zoom | None | `zoom.exe` | `passive` |
| Microsoft Teams | None | `ms-teams.exe` | `passive` |
| VLC | None | `vlc.exe` | `video` |
| mpv | None | `mpv.exe` | `video` |

### Phase 0: Prove the risky parts

#### 1. `Cargo.toml`, `Cargo.lock`, `build.rs`, `rust-toolchain.toml` (Create)

*   **Type / Scope**: Build configuration
*   **Proposed Changes**: Dependencies above; compile `ui/app.slint`.

#### 2. `src/main.rs` (Create)

*   **Type / Scope**: Program entry
*   **Proposed Changes**: Hide the console in release builds. Allow one copy at a time with a named mutex, `Local\side-eye`; a second copy exits. In this phase it only creates the window and tray icon, installs a foreground hook on the UI thread, and runs the event loop.

#### 3. `ui/app.slint` (Create)

*   **Type / Scope**: Placeholder interface
*   **Proposed Changes**: A borderless window with a plain rectangle that switches between the two sizes, and a tray icon with Quit.

#### 4. `src/desktop.rs` (Create)

*   **Type / Scope**: Window placement
*   **Proposed Changes**:
    *   Get the window handle through `raw-window-handle`. Set `WS_EX_TOOLWINDOW` always and `WS_EX_NOACTIVATE` only while collapsed.
    *   `send_to_back()`: `SetWindowPos` with `HWND_BOTTOM` and no activation.
    *   `on_foreground_changed()`, while collapsed: ignore the taskbar and Start menu. If the desktop (`Progman` or `WorkerW`) came forward, walk the top-level windows from front to back. If the one containing `SHELLDLL_DefView` comes before Side-eye, make Side-eye topmost. For any other window, remove topmost and send Side-eye to the back.
    *   `expand(origin)` and `collapse()`: apply the size, position and layer table. Collapse when the window loses focus. Ignore a tray click within 300 ms of that collapse, so the tray icon can close the window.
    *   Remember the position after a drag, in memory only for now. Recheck it on `WM_DISPLAYCHANGE`.

**Exit check:** on Windows 11, a plain rectangle stays visible after Win+D, after Win+D again, after clicking the Show Desktop corner, after clicking the taskbar and Start menu while the desktop is showing, and after Explorer restarts. The tray icon both opens and closes the window. It never covers an open window. Memory is recorded in `docs/measurements.md` (Create). If this fails after one day of work, stop and ask the author to choose between tray-only and always on top.

### Phase 1: Record time

#### 5. `src/tracker.rs` (Create)

*   **Type / Scope**: Tracker thread
*   **Proposed Changes**: A hidden top-level window receives lock, sleep and shutdown messages. Hook `EVENT_SYSTEM_FOREGROUND` for all processes, and `EVENT_OBJECT_NAMECHANGE` only for the current browser process. A 5-second timer calls `GetLastInputInfo`. Convert everything to `Event` values and pass them to `SessionMachine`. Post foreground changes to `desktop.rs`, replacing the Phase 0 hook. Accept a `Forget` command: drop the open session, clear the file, then start a new session in the current target.

#### 6. `src/session.rs` (Create)

*   **Type / Scope**: Pure logic, no Windows calls
*   **Proposed Changes**: `SessionMachine::handle(Event, now) -> Vec<Write>`, implementing [What counts as time](#what-counts-as-time). After idle or unlock, the next input or focus event starts a non-visit session if the target is unchanged, or a visit if it changed. The machine also reports the current stretch.

#### 7. `src/identify.rs` and `data/sites.toml` (Create)

*   **Type / Scope**: Recognition
*   **Proposed Changes**: Turn a window handle into a `Target`. For Windows Store apps hosted by `ApplicationFrameHost.exe`, use the child window's process. Keys are `site:<slug>` for listed entries and `app:<file name in lower case>` for everything else. `sites.toml` holds [Recognition data](#recognition-data): `slug`, `label`, `titles`, `prefixes`, `apps`, `video` and `passive`. `video` implies `passive`.
*   **Author task**: Record real titles in `tests/titles.toml` (Create), with personal details replaced. Cover each browser with one tab, several tabs, a second profile and a private window, and each site the author uses. Sites the author cannot check stay in the list, marked `checked = false`.

#### 8. `src/store.rs` (Create)

*   **Type / Scope**: SQLite
*   **Proposed Changes**: Create or check the schema; apply `Write` values; the functions in [Shared types](#shared-types); `forget` runs in one transaction, followed by `VACUUM` and a truncating WAL checkpoint.

#### 9. `src/main.rs` (Modify)

*   **Type / Scope**: Program entry
*   **Proposed Changes**: Open the data file and start the tracker before the window. On exit, stop the tracker and close its session.

#### 10. `src/desktop.rs` (Modify)

*   **Type / Scope**: Window placement
*   **Proposed Changes**: Load and save `position`.

**Exit check:** session, recognition and storage tests pass, the privacy check passes, and one real day is within 5% of a hand-written log.

### Phase 2: Remarks

#### 11. `src/remarks.rs` and `data/lines.toml` (Create)

*   **Type / Scope**: Pure logic and text
*   **Proposed Changes**: `pick(&Facts, &[Shown], &mut Rng) -> Option<Remark>`, implementing [Remarks](#remarks). `lines.toml` copies `docs/voice.md` exactly. If a filled-in line is over 90 characters, try another line, then skip the rule. `main.rs` (Modify) calls it once a minute and shows the text in the placeholder window.

**Exit check:** remark tests pass, and a remark appears in the placeholder window using a test data file.

### Phase 3: Interface

Build the widget, Today, Week, hush and tray first, with instant changes. Then add Month, previous and next, and motion.

#### 12. `ui/app.slint` (Modify), `ui/theme.slint`, `ui/widget.slint`, `ui/panel.slint`, `ui/parts.slint`, `ui/about.slint` (Create)

*   **Type / Scope**: Slint interface
*   **Proposed Changes**: `app` holds the window and tray icon. `theme` holds every color, font, size and duration. `widget` is the collapsed view and `panel` the expanded one. `parts` holds the tab, icon button, bar row, day bars and rolling number. `about` holds version, privacy note and `AboutSlint`.
*   **Properties set by Rust**: `expanded`, `view`, `total`, `remark`, `fallback`, `rows` (label, time, fraction, top), `days` (label, fraction, tallest), `facts` (label, value), `closing`, `period-label`, `can-go-back`, `can-go-forward`, `hush`, `onboarding`, `error`, `reduce-motion`.
*   **Callbacks to Rust**: `toggle()`, `collapse()`, `pick-view(int)`, `step(int)`, `toggle-hush()`, `answer-startup(bool)`, `drag-start()`, `show-about()`.

#### 13. `src/ui.rs` (Create)

*   **Type / Scope**: Connects data to the interface
*   **Proposed Changes**: Refresh the widget once a minute and on tracker changes, at most once a second. Refresh an open panel every minute. Handle tabs, hush, period buttons and menu items. Start with Windows adds or removes the value `Side-eye` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, holding the quoted program path. Confirm Forget everything with a Windows message box that defaults to No, then send `Forget` to the tracker.

#### 14. `ui/fonts/`, `ui/icons/`, `THIRD_PARTY.md` (Create), `build.rs` and `src/desktop.rs` (Modify)

*   **Type / Scope**: Assets and licenses
*   **Proposed Changes**: The chosen direction's two fonts, app and tray icons, five interface icons from Lucide (`eye`, `eye-off`, `chevron-down`, `chevron-left`, `chevron-right`), and the license text for each. Fonts come from Google Fonts. `build.rs` embeds the program icon and version details. If direction B is chosen, `desktop.rs` asks Windows for rounded corners.

**Exit check:** the manual checks and all five budgets pass.

### Verification Plan

*   **Compilation/Build**: `cargo build --release`
*   **Static Analysis & Linting**: `cargo fmt --check` and `cargo clippy --all-targets -- -D warnings`
*   **Unit Tests**: `cargo test`, covering:
    *   Sessions: under 2 seconds, idle at 3 minutes (ends at last input), passive idle at 120 minutes (ends there), last input at 23:59, lock, sleep gap, midnight, daylight saving change, resume without a visit, a 1-second detour, a taskbar detour, forget during an open session.
    *   Recognition: one title per site, an unknown site, private windows for each browser, notification counts such as `(3)`, a video whose title contains "Gmail".
    *   Remarks: every rule just below and at its threshold, priority order, daily limit, spacing, line rotation, `week_ready` on six Mondays in a row, hush, every line under 90 characters with long names.
    *   Storage: new file, reopen, newer version, damaged file, forget everything.
*   **Privacy check**: browse with a unique word in a page title, quit, and confirm the word is not in the data folder.
*   **Manual**: the five journeys above, two screens at different scaling, keyboard only, Narrator, and a full day of real use compared with a hand-written log. The daily total should be within 5%.
*   **Budgets**: record all five in `docs/measurements.md`.

--------------------------------------------------------------------------------

*Drafted with EGM*
