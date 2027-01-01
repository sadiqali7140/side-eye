# Side-eye

*   **Author:** Sadiq Ali
*   **Status:** Approved and built in `app/`. The author tried it on 2027-01-01 and said it works
*   **Date:** 2027-01-01

--------------------------------------------------------------------------------

## As Built

The author asked for the whole app to be built without stopping, so it was finished before parts 3 and 4 of this document were written. Where the two differ, the app is right and this list says how.

| This document says | The app does |
|---|---|
| Slint draws Cece's face from shapes | Rust draws her as a picture with `tiny-skia`. The same code draws the taskbar eye, so there are no ready-made eye pictures |
| Slint owns the windows, and Windows rounds the corners | Slint draws into memory and Side-eye shows the result, so corners and shadow are smooth. Screen readers cannot read the panel |
| Private windows count as the browser where the title shows it | Works in Edge and Firefox. Chrome does not show it, so Incognito is recorded like any window. Settings says so. Other browsers are unchecked |
| Libraries and file names in the build plan | See `app/Cargo.toml` and `app/README.md` |
| Trigger limits in the build plan | See `app/src/cece.rs`. They are close, not identical |
| Phases 0 to 4, each with a check by the author | Done in one go. The author's checks come together, at the start of Phase 5 |
| No internet use and no automatic updates | Added in 1.1.0 at the author's request: it fetches new versions from GitHub, and nothing else. Settings has **Update by itself**, on by default. See [releasing](../releasing.md) |
| The data file is not encrypted | From 1.2.0, names and jokes are (AES-256-GCM, with a key Windows keeps for the account). Times are not. Programs running as you can still ask Windows for the key |
| Nothing about the file in Settings | **Show file** and **Save a copy**, a readable CSV, sit next to Erase history |
| Coming back within 30 seconds is the same opening | From 1.4.1 every opening brings a new line. Only going from card to panel keeps the one that is showing |
| History is kept until you erase it | From 1.3.0, anything more than three months old is deleted once a day |
| The panel fits its content, and Settings is a tab | From 1.2.0 every view is exactly 560 tall, and Settings is a scrolling page behind a gear |

**Still open:** the 5% accuracy test, two screens with different scaling, and the two-week trial in Phase 5. The author's "it works" did not say which checks were tried.

--------------------------------------------------------------------------------

## Overview

Side-eye is a small Windows 11 app that records which apps and websites you use, and has Cece comment on it. She lives as an eye icon by the clock. Hover to open a card, click to open a panel.

It is one program built in Rust and Slint, with one data file on your PC and no internet use.

## The Problem

You want something on your PC that makes you laugh at your own habits. Screen time trackers already count hours, but they read like reports, so people stop opening them. Side-eye is only worth building if the card is a pleasure to look at and Cece is funny. If either fails, a perfect timer does not save it.

So when features compete, the order is: Cece's writing, then how it looks and moves, then how exact the numbers are.

## Goals

*   Record time by app and by known website, with no work from you after first launch.
*   Show Cece's line, the day's total and your top three apps when you hover over the icon.
*   Show Today, Week, Month and Settings in a panel when you click it.
*   Look and behave like the approved prototype: Hallmark version B, Night as the default color, plus green, orange and blue.
*   Signal a new remark by having the eye turn to look at you.
*   Give every control its own hover, press, click and keyboard look.
*   Stay light: under 40 MB of memory with nothing open, close to no processor use, and under 15 MB on disk.
*   After two weeks: you still laugh, you have shown it to someone, and you never turned it off. You judge this yourself.

## Non-Goals

*   Live text in the taskbar, or anything on the wallpaper.
*   Projects, billing, manual entries, corrections, exports or HTML reports.
*   AI-written jokes in version one. The design leaves room for them in version two.
*   Accounts, sync, usage tracking, automatic updates or Windows notifications.
*   A config file, or settings beyond those listed in the technical plan.
*   Saving page titles, web addresses, keystrokes or screenshots.
*   Mac, Linux, Windows 10, or several people sharing one Windows account.

## Critical User Journeys

### 1. First launch

*   **Given**: Side-eye has never run on this PC.
*   **When**: You open it.
*   **Then**: The panel opens by the clock with "I'm Cece. I'm copied on everything now." It asks about starting with Windows, and shows how to drag the icon out from under the arrow. Recording has already started.

### 2. She has something to say

*   **Given**: You are working, and something you did matches one of her jokes.
*   **When**: Cece picks a line.
*   **Then**: The eye blinks and turns to look at you, once, with no sound or popup. It stays that way until you open the card or panel, then looks away. If you chose a new joke on every opening, the eye stays still and the joke is waiting when you look.

### 3. A quick look

*   **Given**: Side-eye is running.
*   **When**: You rest the pointer on the eye.
*   **Then**: The card opens within half a second. It shows her line, the total and three apps. It stays open while the pointer is on the icon or the card, and never takes the keyboard away from what you were typing.

### 4. Looking back at last week

*   **Given**: It is the first day you use the PC in a new week.
*   **When**: Cece says your week is ready, and you click.
*   **Then**: The panel opens on last week, with Cece sitting on your busiest day. If you ignore it, the line is gone the next day and last week is still there under Week.

### 5. Sharing your screen

*   **Given**: You are about to join a call.
*   **When**: You right-click the eye and choose Hush.
*   **Then**: Her jokes disappear everywhere and she falls asleep. App names and times stay visible, as you chose. Hush stays on until you turn it off, even after a restart.

### 6. Turning off website tracking

*   **Given**: Track websites is on.
*   **When**: You turn it off in Settings.
*   **Then**: From that moment, page titles are not read and browser time counts as the browser. Jokes about sites stop. Sites already recorded stay in your history.

### 7. Something goes wrong

*   **Given**: The data file is locked or damaged.
*   **When**: Side-eye cannot save.
*   **Then**: The eye shows an alert, Cece says "I can't read my notes. Nothing is being recorded", and you can try again. The file is never deleted or replaced for you.

## Open Questions

All three are answered by tests on this PC before the app is built.

*   **Hover card:** does Windows reliably say when the pointer rests on the icon?
*   **Cece in Slint:** can its CPU-only renderer draw Knot and the rounded tiles sharply? If not, the author chooses what to do from real screenshots.
*   **The eye at 16 pixels:** can you tell "looking away" from "looking at you"? Knot's own eye stays unless it is unreadable.

--------------------------------------------------------------------------------

## Technical Plan

### The parts

```text
 Windows ──> Recorder ──> Data file ──> Totals ──┬──> Card and panel
 (which app,  (own thread)   (SQLite)            │        (Slint)
  idle, lock,                                    └──> Cece ──> Eye icon
  sleep)                                          (picks a line)
```

Side-eye is one program with two threads. The **recorder** only listens to Windows and saves time. Everything you see runs on the **interface** thread. If the card or panel breaks, recording continues.

The card and panel are created when you open them and removed when you close them. With nothing open, there is only the icon and the recorder, which keeps memory low.

### Recording time

Windows tells the recorder when a different window comes to the front, so it does not keep checking. A timer runs every 5 seconds, only to notice when you have gone idle.

| Situation | What happens |
|---|---|
| You switch apps | The old app's time ends and the new one's begins. That counts as a visit |
| You pass through an app in under 2 seconds | Ignored |
| You touch the taskbar or Side-eye, then go back | Same visit continues. The detour is not counted |
| No input for the idle limit (5 minutes) | Time ends at your last input, and is only ever shown up to that point, so totals never drop |
| No input in a video or call app (1 hour) | Time keeps counting until the limit, then stops there |
| Lock, sleep, sign out or shutdown | Time stops at once |
| The new day starts (4:00 AM) | The running time is split between the two days |
| You change when a day starts | Applies from now on. Past days keep their totals |
| The program crashes | At most the last minute is lost |

### Recognizing apps and sites

An app is known by its program file, and shown with the name that file gives itself. Apps from the Microsoft Store need one extra step, because Windows runs them inside a shared host.

With Track websites on, Side-eye reads the front browser window's title, takes off the browser's own ending and any tab count, and compares what is left with a built-in list of sites. The title is then forgotten. Only the site's name is saved.

*   No match counts as the browser.
*   A private window counts as the browser, where the browser's title gives it away. Each browser is checked by hand before release, and any that cannot be detected is named in Settings.
*   A site and its desktop app are the same thing: Figma is Figma.
*   Claude in a terminal counts as the terminal.
*   Each entry in the list can belong to a kind, such as chat, bank or design, and can be marked as video or calls. Cece's jokes use those kinds.

### How Cece picks a line

You choose when she says something new, with the **New joke** setting:

| Choice | What happens |
|---|---|
| On a timer: every 30 minutes, 1, 2 or 3 hours | She picks a line when the time is up and you are active. The eye turns to you, and the line stays until the next one |
| Every time you open Side-eye | She picks a fresh line each time the card or panel opens. The eye turns to you only for a finished week or month |

Going from the card to the panel is one opening. So is closing it and opening it again within 30 seconds, so a passing pointer does not use up jokes.

To pick, she looks at today's numbers and lists every trigger that is true, such as "40 visits to one app" or "active after midnight". Triggers and lines are in [data/lines](../../data/lines/README.md).

1.  Keep lines at your joke level or below. Most picks come from your chosen level, and some from the milder ones.
2.  Drop lines shown in the last 21 days.
3.  Prefer a trigger she has not used today, then the rarest one, then a joke about a named app over a general one.
4.  Pick one at random from what remains.
5.  If nothing remains, a timer waits for the next round and she stays quiet. When you open Side-eye, she uses the matching line you saw longest ago.

A finished week or month is announced once, on the next day you use the PC, whichever choice is set. Numbers in a line are fixed when it is chosen.

The first sentence is shown small, as the setup. The rest is shown large, as the punchline. A line with one sentence is all large. A `||` in the file sets the split by hand where that rule spoils a joke.

Time in a detected private window never triggers a joke. With Track websites off, there are no sites to joke about.

**For version two:** Cece also reads lines from a table in the data file, which is empty in version one. An AI job can add lines there later without changing how she picks.

### The icon

Slint's own tray icon can only show a plain text tooltip, so Side-eye makes the icon with Windows directly. Windows then says when the pointer rests on it, when it is clicked, and where it is on screen.

*   The eye is a set of small ready-made pictures for each color, size and light or dark taskbar. Turning to look at you plays about ten of them.
*   It is redrawn only when something changes. It does not blink on its own.
*   If Windows restarts its taskbar, the icon is added again.
*   Keyboard users reach it with Win+B, then Enter for the panel or the menu key for the menu.

### The card, panel and menu

| | Card | Panel |
|---|---|---|
| Opens | Pointer rests on the eye | Click or Enter |
| Width | 300 | 340 |
| Tallest | Fits its content | 560 |
| Place | Beside the icon, 12 from the screen edge | The same |
| Closes | Pointer leaves both icon and card for a quarter of a second | Esc, clicking elsewhere, or clicking the eye again |
| Takes the keyboard | No | Yes |

Sizes are at 100% scaling and follow each screen's own scaling. The menu holds Hush, Settings and Quit, and is drawn in the same style.

Layout, wording, colors, faces and reactions follow the prototype in `design/hallmark/side-eye/`. Where this document and the prototype disagree, this document wins. All four colors live in one theme file. Bundled fonts are Gabarito and Manrope.

**Today** compares with the same weekday last week, up to the same time of day. The prototype does not say this, but comparing a morning with a whole Monday would always say "less".

**Cece's face** is drawn from shapes in Slint, so she can change color and move smoothly. Her six moods, blink, glance and eyebrow follow the prototype's timings. Glances only follow the pointer while it is over the card or panel. When nothing is moving, nothing is redrawn.

If animation effects are turned off in Windows, she changes pose without moving.

### Data

Everything is in one SQLite file, `%LOCALAPPDATA%\side-eye\side-eye.db`.

| Table | Holds |
|---|---|
| `target` | Each app or site: name, kind, whether it is video or a call |
| `session` | Which target, start, end, which day it belongs to, whether it was a visit, whether it was private |
| `remark` | Lines already shown and when, so they do not repeat |
| `extra_line` | Empty in version one. For AI-written lines later |
| `setting` | The settings, last period announced, and whether first launch is done |

A session is saved when it starts to count, updated every minute, and closed when it ends. History is kept until you erase it. Start with Windows is stored where Windows keeps it, not here.

### Settings

| Setting | Choices | Default |
|---|---|---|
| Joke level | Behaved, Flirty, Feral | Flirty |
| New joke | Every time I open it, or every 30 minutes, 1, 2 or 3 hours | Every hour |
| Hush | On, off | Off |
| Idle limit | 1, 2, 5, 10, 15 minutes | 5 minutes |
| Video limit | 15, 30 minutes, 1, 2, 3 hours | 1 hour |
| New day at | 12 AM to 6 AM | 4 AM |
| Track websites | On, off | On |
| Color | Night, green, orange, blue | Night |
| Start with Windows | On, off | Asked at first launch |

Each change is saved and used at once.

**Erase history** sits at the bottom of Settings, apart from the rest. It asks you to confirm in the panel, with the safe choice selected. It deletes all recorded time and the record of shown lines, and keeps your settings. The recorder does the erasing, so time in progress starts again from zero. Cece then says "Hi. Have we met?"

### When things go wrong

| Problem | What you see | What happens |
|---|---|---|
| Data file locked or damaged | Alert eye, "Nothing is being recorded", Try again | Nothing is deleted. The file is left for you to restore |
| A save fails, such as a full disk | Nothing for 10 minutes, then the same alert | Unsaved time is held in memory and retried |
| The file came from a newer version | The same alert, with a note to update | The file is not touched |
| Recorder stops | The same alert | It restarts once by itself, then waits for you |
| Side-eye is opened twice | The panel opens | The second copy closes |

### Privacy

*   No part of the program connects to the internet.
*   Page titles are never written to the data file, a log or a crash report.
*   The data file is not encrypted. Any program running under your Windows account can read it.
*   There is a small error log with times and error codes only.

### Risks

| Risk | How we find out | What we do |
|---|---|---|
| Hover does not work on this PC | First test | Watch for pointer movement over the icon instead. If that fails too, a click opens the panel and the card is dropped |
| Slint cannot draw Knot well | First test | The author chooses from real screenshots |
| More than 40 MB with nothing open | First test | Find the cause. If it is Slint itself, start it only when a window opens |
| Windows hides the eye | Expected | First launch shows how to drag it out |
| Many sites are missed | Two real days of use | Fix the list, or let that time count as the browser |
| Jokes run out, mostly if she tells one on every opening | Two-week trial | Write more, or suggest the timer |

--------------------------------------------------------------------------------

## Alternatives Considered

| Alternative | Good | Bad | Reason for rejection |
|---|---|---|---|
| Live text in the taskbar | Always readable | Windows has no official way to do it, so updates can break it | Rejected by author: removes most of the technical risk, and effort goes to the card and jokes |
| Something on the wallpaper | More room for Cece | Show Desktop can hide it | Rejected by author for version one |
| Tauri instead of Slint | The prototype could be reused almost as it is | Needs Microsoft's browser engine whenever the card or panel is open, and 100 MB or more (estimate) | Rejected on weight. Worth another look only if Slint fails the first test |
| Direct2D instead of Slint | Least memory | Every design change is code, with no live preview | Rejected by author: being able to restyle it matters more |
| Impeccable's "hosiery packet" design | Distinctive, and the card color shows the joke level | Fine knit patterns may shimmer at some display sizes | Rejected by author in favor of Hallmark |
| Hallmark versions A, C and D | Each had a clear idea | Cece was less part of the layout | Rejected by author in favor of B. Night mode takes C's colors |
| Slint's own tray icon | Less code | Plain text tooltip only, with no styled card on hover | Cannot do the agreed hover card |
| Plain text log instead of SQLite | One less dependency | Week, month and joke history would need hand-written lookup and repair code | SQLite adds about 1 to 2 MB and removes that work |
| Reading the address bar, or a browser extension | Knows the site even when the title does not | The first is fragile and can slow browsers. The second must be installed in each one and can see every page | Costs more in privacy and upkeep than some missed sites |
| Building on ActivityWatch | Tracking already works | A second background app that stores window titles by default (not checked) | Breaks the promise never to save titles |
| AI-written jokes now | Always fresh | Sends habits online, or needs a large local model | Rejected by author for version one. Planned for version two |

--------------------------------------------------------------------------------

## Detailed Implementation Plan

Six phases, in order. Each one must build and pass its check before the next begins.

### Before Phase 0

*   Install Rust 1.95 or later and Microsoft's C++ build tools. The author approves this first, because it is a large download.
*   Bring `design/hallmark/side-eye/`, `avatar/`, `shared/`, `b/` and `fonts/` from `claude/design-hallmark-5ae839` into `main`. The author approves the merge.

### Dependencies

Versions were current on 2027-01-01. Adding a missing `windows` feature is allowed. Adding another library is not, without asking.

| Library | Version | Features |
|---|---|---|
| `slint` | 1.19.1 | no defaults; `std`, `compat-1-2`, `backend-winit`, `renderer-software`, `accessibility`, `raw-window-handle-06` |
| `slint-build` | 1.19.1 | default, build only |
| `winresource` | 0.1.34 | default, build only. Embeds the icon and version |
| `windows` | 0.101.0 | `Win32_Foundation`, `Win32_Graphics_Dwm`, `Win32_Graphics_Gdi`, `Win32_Storage_FileSystem`, `Win32_System_LibraryLoader`, `Win32_System_Power`, `Win32_System_Registry`, `Win32_System_RemoteDesktop`, `Win32_System_Threading`, `Win32_UI_Accessibility`, `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_Shell`, `Win32_UI_WindowsAndMessaging` |
| `raw-window-handle` | 0.6.2 | default |
| `rusqlite` | 0.44.0 | `bundled` |
| `chrono` | 0.4.46 | no defaults; `clock` |
| `serde` and `toml` | 1.0.230 and 1.2.3 | `derive`; default |
| `fastrand` | 2.5.0 | default |

Release builds use `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"` and `strip = true`. `Cargo.lock` is committed.

### Shared types

```rust
enum Kind { Design, Chat, Email, Meetings, Docs, Sheets, Notes, Ai, Code, Social, Jobs, Bank,
            Dating, Health, Food, Shopping, Adult, Games, Music, Settings, Other }
struct Target { key: String, label: String, kind: Kind, video: bool, call: bool }   // key: "app:figma.exe" or "site:youtube"
enum Event { Focus { target: Target, private: bool }, FocusNone, Tick { last_input: i64 }, Lock, Unlock, Suspend, Resume, Limits(Limits), Stop }
struct Limits { idle: i64, video: i64, day_start: u8, sites: bool }
enum Write { Open { target: Target, start: i64, end: i64, visit: bool, private: bool }, Extend { end: i64 }, Close { end: i64 } }
struct Row { target: Target, secs: i64, visits: u32, longest: i64 }
struct Totals { secs: i64, rows: Vec<Row>, days: Vec<(NaiveDate, i64)>, first: Option<i64>, last: Option<i64> }
struct Line { id: String, level: Level, trigger: String, setup: Option<String>, punch: String }
struct Remark { line_id: String, trigger: String, setup: Option<String>, punch: String }   // slots filled
enum ToRecorder { Limits(Limits), Erase, Retry, Stop }
enum ToUi { Changed, Trouble(Trouble), Recovered, Erased }
enum Trouble { Locked, Damaged, Newer, WriteFailed, RecorderStopped }
```

Times are UTC seconds. The interface sends `ToRecorder` through a Rust channel and wakes the recorder with a Windows message. The recorder answers with `slint::invoke_from_event_loop`. The recorder is the only part that writes or erases recorded time. The interface writes settings and shown remarks through its own connection. The file uses WAL mode with a 2-second wait when busy.

```sql
PRAGMA user_version = 1;
CREATE TABLE target  (id INTEGER PRIMARY KEY, key TEXT NOT NULL UNIQUE, label TEXT NOT NULL,
                      kind TEXT NOT NULL, video INTEGER NOT NULL, call INTEGER NOT NULL);
CREATE TABLE session (id INTEGER PRIMARY KEY, target_id INTEGER NOT NULL REFERENCES target(id), day TEXT NOT NULL,
                      start_utc INTEGER NOT NULL, end_utc INTEGER NOT NULL, visit INTEGER NOT NULL,
                      private INTEGER NOT NULL, CHECK (end_utc >= start_utc));
CREATE INDEX session_day ON session(day, target_id);
CREATE INDEX session_target ON session(target_id, end_utc);
CREATE TABLE remark  (id INTEGER PRIMARY KEY, line_id TEXT NOT NULL, trigger TEXT NOT NULL, setup TEXT,
                      punch TEXT NOT NULL, day TEXT NOT NULL, shown_utc INTEGER NOT NULL, seen INTEGER NOT NULL);
CREATE TABLE extra_line (id TEXT PRIMARY KEY, level TEXT NOT NULL, trigger TEXT NOT NULL, text TEXT NOT NULL);
CREATE TABLE setting (key TEXT PRIMARY KEY, value TEXT NOT NULL);
```

Setting keys: `level`, `joke_mode` (`open`, `30`, `60`, `120`, `180`; default `60`), `hush`, `idle_min`, `video_min`, `day_start`, `sites`, `color`, `told_week`, `told_month`, `onboarded`. Week and Month start and end on the day boundary chosen in `day_start`. Weeks start on Monday.

### Triggers

"Today" starts at the chosen hour. "Usual" rules count only time that was not private. `{h}` is the amount that set off the trigger.

| Trigger | True when | Rarity |
|---|---|---|
| `month_ready`, `week_ready` | First use in a new month or week, and the last one had an hour or more | Announced first |
| `up`, `down` | Shown in Week and Month under a finished period that changed by 20% or more | Closing line only |
| `return` | An app unused for 21 days or more reaches 5 minutes today | 5 |
| `long_day` | 10 hours or more today | 5 |
| `streak` | The same app had the most time on each of the last 5 days | 4 |
| `early_finish` | Before 2 PM, and yesterday was a weekday of 3 hours or more that ended between noon and 5:30 PM | 4 |
| `short_day` | Before 2 PM, and yesterday had 5 to 59 minutes | 4 |
| `late_night` | Midnight to 4:59 AM, after 10 minutes of use since midnight | 3 |
| `long_stretch` | 90 minutes or more in one app now, with no gap over a minute, and not video or a call | 3 |
| `gap` | Back within the last 10 minutes after 2 to 8 hours away | 3 |
| `late_start` | First use today was noon to 5 PM, and within the last 30 minutes | 3 |
| `brief_open` | An app unused for 14 days was opened once today, for 2 to 60 seconds | 3 |
| `many_visits` | 40 visits or more to one app today, averaging under a minute | 2 |
| `video` | 2 hours or more of one video app or site today | 2 |
| `one_app` | 3 hours or more today, and 60% of it in one app | 2 |
| `weekend` | Saturday or Sunday with 2 hours or more | 2 |
| `app:NAME`, `cat:KIND` | 20 minutes or 10 visits today. For bank, dating, health, food, adult, jobs and settings, 2 minutes or 3 visits | 1 |
| `any` | 30 minutes or more today | 0 |

When two apps set off one trigger, the one with more time wins. Lines that use `{n}` need 10 visits, or 3 for the short list above. Lines never use a slot the trigger cannot fill.

### Phase 0: Test the risky parts

#### 1. `spikes/tray/` (Create, deleted after Phase 0)

*   **Type / Scope**: A throwaway Windows program
*   **Proposed Changes**: An icon made with `Shell_NotifyIconW` using `NOTIFYICON_VERSION_4`. Open a plain Slint card on `NIN_POPUPOPEN`, place it with `Shell_NotifyIconGetRect`, and close it 250 ms after the pointer leaves both. Show Knot's eye at 16, 20, 24 and 32 px in both looks.

#### 2. `spikes/face/` (Create, deleted after Phase 0)

*   **Type / Scope**: A throwaway Slint program
*   **Proposed Changes**: Draw Knot at 40, 64, 92 and 160 px, the Today tiles and a blink, in night mode, with the software renderer. Save screenshots.

#### 3. `docs/measurements.md` (Create)

*   **Type / Scope**: Results
*   **Proposed Changes**: Record memory with only the icon and with the panel open, processor use over 10 minutes, and whether hover worked 20 times out of 20.

**Check:** the author sees screenshots of the face, the eye in the real taskbar and the numbers, then decides whether to go on.

### Phase 1: Record time

#### 4. `Cargo.toml`, `Cargo.lock`, `build.rs`, `rust-toolchain.toml`, `src/main.rs` (Create)

*   **Type / Scope**: Program setup
*   **Proposed Changes**: One copy at a time through the named lock `Local\side-eye`. A second copy asks the first to open the panel, then exits. No console window in release builds. Starts the recorder, then the interface.

#### 5. `src/recorder.rs` (Create)

*   **Type / Scope**: Recorder thread
*   **Proposed Changes**: A hidden window for lock, sleep and sign-out messages. Hook `EVENT_SYSTEM_FOREGROUND`, and `EVENT_OBJECT_NAMECHANGE` only for the front browser. Every 5 seconds read `GetLastInputInfo`; a gap of over 30 seconds between ticks counts as sleep. Hold unsaved writes for up to 10 minutes.

#### 6. `src/session.rs` (Create)

*   **Type / Scope**: Pure logic
*   **Proposed Changes**: `handle(Event, now) -> Vec<Write>`, following [Recording time](#recording-time).

#### 7. `src/identify.rs`, `data/sites.toml` (Create)

*   **Type / Scope**: Names for apps and sites
*   **Proposed Changes**: Window to `Target`, including Store apps inside `ApplicationFrameHost.exe`. Title steps: remove invisible characters, the browser's ending, Edge's profile name and "and N more pages"; split on ` - `, ` – `, ` — `, ` | `, ` · `, ` / ` and ` : `; take the last part; remove a leading `(n)`; compare without case. If Chrome, Edge or Brave has no match, try once more without the last part. Browsers: `chrome.exe`, `msedge.exe`, `firefox.exe`, `brave.exe`, `opera.exe`, `vivaldi.exe`. With Track websites off, the title is never requested.
*   **Starting list**, each with a kind:

| Kind | Entries |
|---|---|
| Video | YouTube, Netflix, Twitch, Prime Video, Disney+, Stremio (app), VLC (app), mpv (app) |
| Design | Figma, Blender (app), Photoshop (app), Illustrator (app), Canva, Dribbble, Behance, Pinterest |
| Chat | Slack, Discord, WhatsApp, Telegram, Messenger |
| Email | Gmail, Outlook |
| Meetings, as calls | Zoom, Microsoft Teams, Google Meet |
| Docs, sheets, notes | Google Docs, Word; Google Sheets, Excel; Notion, Obsidian |
| AI and code | Claude, ChatGPT, Gemini; VS Code, GitHub, Windows Terminal |
| Social | Instagram, Facebook, X, Reddit, TikTok |
| Jobs, bank | LinkedIn, Indeed, Glassdoor; PayPal, Wise, and the author's own bank |
| Dating, health | Tinder, Bumble, Hinge; WebMD, Healthline |
| Food, shopping | Uber Eats, Foodpanda, DoorDash; Amazon, eBay, AliExpress |
| Adult, games | Pornhub, XVideos; Steam, and any program inside a Steam or Epic library folder |
| Music, settings | Spotify; Windows Settings, Control Panel |

#### 8. `src/store.rs` (Create)

*   **Type / Scope**: Data file
*   **Proposed Changes**: Create and check the tables; apply writes, splitting them at the day start; read totals for a range, optionally up to a time of day; last use of a target; settings; shown remarks; erase `target`, `session` and `remark` plus `told_week` and `told_month`, then shrink the file.

#### 9. `tests/titles.toml` (Create)

*   **Type / Scope**: Real browser titles, with personal details replaced
*   **Proposed Changes**: The author and Claude collect them together: each browser with one tab, several tabs, a second profile and a private window.

**Check:** tests pass, and two real days are within 5% of a handwritten log.

### Phase 2: Cece

#### 10. `src/cece.rs` (Create), `data/lines/*.txt` and `data/lines/check.py` (Modify)

*   **Type / Scope**: Choosing lines
*   **Proposed Changes**: Load lines, work out triggers, pick one, fill slots and split setup from punchline. Line ids are the file name and a hash of the text, so edits elsewhere do not disturb history. Level odds: 75% the chosen level, 25% any milder one. `check.py` learns `||`. Add six `Behaved` lines for any trigger that has fewer than five.

**Check:** a test replays 30 invented days in both joke modes and prints every line for the author to read. No line repeats within 21 days on the hourly timer.

### Phase 3: Icon, card and panel

#### 11. `src/tray.rs` (Create), `assets/eye/` (Create)

*   **Type / Scope**: Icon
*   **Proposed Changes**: As tested in Phase 0, plus re-adding it on `TaskbarCreated`, light and dark taskbars from `SystemUsesLightTheme`, and `NIN_KEYSELECT` and `WM_CONTEXTMENU` for the keyboard. Eye pictures are made once from the prototype by `tools/eye-frames.mjs` (Create) and committed.

#### 12. `ui/theme.slint`, `ui/face.slint`, `ui/card.slint`, `ui/panel.slint`, `ui/today.slint`, `ui/week.slint`, `ui/month.slint`, `ui/settings.slint`, `ui/menu.slint`, `ui/parts.slint`, `ui/fonts/` (Create)

*   **Type / Scope**: Interface
*   **Proposed Changes**: Match the prototype. Colors come from [colors.json](colors.json), already converted for Slint. `face` takes the prototype's eight pose values. Rounded corners come from Windows, so no transparent windows are needed.

#### 13. `src/ui.rs`, `src/windows.rs` (Create)

*   **Type / Scope**: Connecting data to the interface
*   **Proposed Changes**: Create and remove windows, place them by the icon on the right screen, refresh an open window every 30 seconds, handle every control, the joke timer, first launch, and Start with Windows as the value `Side-eye` under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.

**Check:** each screen and state is compared side by side with the prototype in all four colors.

### Phase 4: Movement and care

#### 14. Same files as Phase 3 (Modify), `THIRD_PARTY.md` (Create)

*   **Type / Scope**: Finish
*   **Proposed Changes**: Blink, glance, eyebrow, press states, reduced motion, keyboard order, Narrator names, Slint's required credit in Settings, and font licenses.

**Check:** the manual list below, and every budget in the goals.

### Phase 5: Live with it

Two weeks of normal use. The author notes jokes that land, jokes that do not, and anything wrong. Then decide on a version two.

### Verification Plan

*   **Build**: `cargo build --release`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
*   **Recording tests**: under 2 seconds, idle at each limit, video limit, lock, sleep gap, day start, daylight saving, changing the day start, a detour, a crash, erase while recording.
*   **Recognition tests**: every title in `tests/titles.toml`, unknown sites, private windows, Track websites off.
*   **Cece tests**: each trigger just below and at its limit, both joke modes, 30-second reopen, hush, private time, no repeats, every line within 90 characters.
*   **Storage tests**: new, reopened, locked, damaged, newer and full-disk files.
*   **Privacy check**: browse with a unique word in a title, quit, and search the whole data folder for it. Watch for network connections for 10 minutes and expect none.
*   **Manual**: the seven journeys, two screens with different scaling, taskbar light and dark, Windows taskbar restart, keyboard only, Narrator.

--------------------------------------------------------------------------------

*Drafted with EGM*
