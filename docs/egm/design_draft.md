# Side-eye

*   **Author:** Sadiq Ali
*   **Status:** Draft. Stage 1 (goals and journeys) approved on 2027-01-01. Stage 2 (technical plan) waiting for approval. Alternatives and the build plan come next.
*   **Date:** 2027-01-01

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
