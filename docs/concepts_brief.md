# Side-eye

* **Author:** Sadiq Ali
* **Date:** 2027-01-01

## Overview

Side-eye is a small Windows desktop app that records which apps and websites you spend time on. It sits on the wallpaper as a widget showing today's total and one dry remark. Click it, and it expands into Today, Week and Month.

It is for one person: a designer who wants an honest record of where the day went, on a PC that should not notice the app is running. The numbers are plain. The personality is in the writing.

## Analysis

**What could make this fail**

* **The jokes wear out.** A remark is funny once. Remarks must be rare, tied to real numbers, and never repeated within 30 days. Silence is an allowed result.
* **The widget hides when you look for it.** Windows' Show Desktop (Win+D) can cover an ordinary window with the desktop. This is the largest technical risk and must be proven first.
* **The numbers are wrong in a way you notice.** Walking away from the PC, or watching a long video without touching the mouse, both look like "no input". Each needs its own rule.
* **Site recognition is partial.** Side-eye reads tab titles, and some sites do not put their name in the title. Those count under the browser's name.
* **It embarrasses you on a screen share.** Hush mode hides the remarks. It does not hide app names or times.

**Strongest argument against building it:** ActivityWatch and similar tools already track app time locally. They do not offer a small wallpaper widget with a voice. If the widget and voice do not get used after two weeks, the project has no other reason to exist.

## Goals vs. Non-Goals

* **In-Scope Goals:** automatic app and known-site tracking; wallpaper widget; expansion from the widget or tray icon; Today, Week and Month views inside the app; written remarks; hush mode; local storage only.
* **Out-of-Scope Non-Goals:** projects, billing, manual entries, corrections, exports, HTML reports, AI, accounts, internet access, notifications, goals, app blocking, Mac or Linux.

## Alternatives Weighed

* **Reports as HTML files:** Rejected by author: reports must live in the desktop UI.
* **Direct2D, hand-drawn:** Rejected by author: lighter than Slint, but design changes need code edits and there is no live preview.
* **Tauri:** Rejected on weight: it keeps a WebView2 browser process running for a widget that is always visible. It is the only option that could run React Bits components as they are.
* **Projects and client billing:** Rejected by author: the record is for fun, not for invoices.
* **Whimsical visuals (tree rings, weather, paintings):** Rejected by author: the interface stays plain.
* **Saving full page titles:** Rejected by author: only the recognized site name is saved.

## Key Decisions & Staging for Next Steps

| Decision | Choice | Decided by |
|---|---|---|
| Shape | One widget that expands | Author |
| Widget content | Today's total and one remark | Author |
| Taskbar | Tray icon: hover for total, click to expand | Author, within Windows 11's limits |
| UI toolkit | Slint | Author |
| Browser detail | Recognize known sites, never save titles | Author |
| Voice | Goth girl next door, flirty, with hush mode | Author |
| Report delivery | A line on the widget | Author |
| Visual direction | Compare an Impeccable and a Hallmark version | Author, final pick open |
| Name | Side-eye | Drafter's proposal |
| Storage | One SQLite file | Drafter's proposal |
