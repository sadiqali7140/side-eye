# Side-eye

*   **Author:** Sadiq Ali
*   **Status:** Draft. Stage 1 of 4, waiting for approval. Technical plan, alternatives and build plan come next.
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
*   A config file, or settings beyond the eight in the brief.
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
*   **Then**: The eye blinks and turns to look at you, once, with no sound or popup. It stays that way until you open the card or panel, then looks away.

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

*   **Hover card:** will Windows reliably tell the app when you hover over the icon on this PC? It is documented, but not tested here.
*   **Drawing in Slint:** can its CPU-only renderer draw Cece's face and the rounded tiles sharply? This must be tested before the interface is built.
*   **The eye at 16 pixels:** "looking away" and "looking at you" must be easy to tell apart in a real taskbar.
*   **Claude in a terminal:** Windows may show only the terminal's name. Decide in the technical plan whether that counts as Claude.
