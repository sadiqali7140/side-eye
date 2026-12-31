# Side-eye

* **Author:** Sadiq Ali
* **Date:** 2027-01-01
* **Status:** Waiting for the author's approval

## Overview

Side-eye is a small Windows 11 app that records which apps and websites you use, and has someone comment on it. Her name is Cece, as in cc: she's copied on everything you do.

It lives as an eye icon by the clock. The eye looks away until Cece has something new to say, then looks straight at you. Hover to open a card with her remark and your top three apps. Click to open a panel with Today, Week and Month.

It is made for fun, by a designer, for their own use. The effort goes into two things: how the card and panel look and move, and whether Cece is funny.

## Analysis

Seven goldfish reviewed an earlier version with live text in the taskbar. The author then dropped the live text and the wallpaper piece. This table shows what that leaves. The full record is in [idea_review.md](egm/idea_review.md).

| Concern | Where it stands now |
|---|---|
| Taskbar text is unofficial and can break | Gone. A clock-side icon is officially supported. |
| The backup icon may never appear, or offers less | Gone. The icon is the only home. |
| A styled card on hover needs more than Slint offers | Solved in principle. Slint's own icon allows only a plain tooltip, but Windows tells an app when to open and close its own hover card. We make the icon with Windows' tools and draw the card in Slint. **Not tested yet.** |
| Cece is hidden until you hover | Reduced. The eye signals a new remark. |
| The jokes run out | Reduced. 169 lines, with rules against early repeats. |
| "Day total" is undefined | Settled below, and adjustable in a config file. |
| Hush leaves app names visible | Accepted by the author. Hush hides only the jokes. |

**What could still make this fail**

* **The jokes aren't funny.** This is now the biggest risk, and no amount of code fixes it. Lines must be written and read before the interface is finished, not after.
* **Windows hides the icon.** Windows 11 may put new icons under the arrow. If the eye is hidden, its signal is too. First launch must show how to drag it out.
* **The eye is too small to read.** It has to show two looks at about 16 pixels, on light and dark taskbars. This needs testing early.
* **Site names are missed.** Some pages do not name their site in the title. Those count as the browser.

## Cece

* **Voice:** the goth girl next door. Dry, observant, flirty and never explicit. She notices everything and likes you more than she admits.
* **Sample lines:** "61 visits to Slack. Nobody's that interesting. I'd know." and "You left at 5:30 yesterday. Are they cute?"
* **169 lines**, drafted and selected by Claude. The author can veto any of them.
* **Rare lines:** some appear only for unusual moments, so there is always something unseen.
* **She stays quiet** when there is nothing worth saying.
* **Off limits:** health, money, job hunting, adult sites, loneliness and body. Private browsing never triggers a joke.
* **Editable:** lines live in a text file, so they can change without rebuilding the app.

## What Counts as Time

These are starting values in the config file.

| Rule | Default |
|---|---|
| No mouse or keyboard input | Stops after 3 minutes, counted back to the last input |
| Video sites, video players and calls | Keep counting for up to 2 hours without input |
| Lock, sleep and shutdown | Stop at once |
| Switches under 2 seconds | Ignored |
| A new day starts | 4:00 AM, so a late night belongs to the day before |
| Private browsing | Counted as the browser only, where it can be detected |

The config file also holds the site list, how many new remarks Cece makes a day, and the hover delay. The right-click menu stays short: Hush, Start with Windows, Edit config, About, Quit.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Record time by app and known website, automatically
  * An eye icon that signals a new remark
  * A designed hover card: remark and top three apps
  * A designed panel: Today, Week and Month
  * Cece's 169 lines, based on real numbers
  * A line from Cece when last week or last month is complete
  * Hush, and a config file
* **Out-of-Scope Non-Goals:**
  * Live text in the taskbar, or a wallpaper piece
  * HTML reports, exports, billing or projects
  * AI-written remarks, accounts, internet access or Windows notifications
  * Saving page titles, in data, logs or crash records
  * A settings screen

**It worked if,** after two weeks, it still makes the author laugh, they have shown it to people, and they never turned it off.

**Light means:** under 40 MB of memory with nothing open, and close to no processor use. This is a target to test, not a measurement.

## Alternatives Weighed

* **Live text in the taskbar:** Rejected by author after review: it is unofficial, and dropping it removes most of the technical risk.
* **Wallpaper piece:** Rejected by author for version one: the effort goes to the card, panel and jokes.
* **Tauri:** Rejected on weight: it runs a browser engine to draw the interface.
* **Direct2D, hand-drawn:** Rejected by author: Slint allows restyling with a live preview.
* **Building on ActivityWatch:** Not chosen: it adds a second background app and does more than this needs.

## Key Decisions & Staging for Next Steps

**Decided by the author:** Slint; icon only; styled hover card; the eye signal; Cece's name and voice; 169 lines; hush hides only jokes; time rules in a config file; no wallpaper piece in version one.

**Proposed here, and approved with this brief:** the time rules above, the 4:00 AM day, the off-limits topics and the short menu.

**Next:**

1. The author approves this brief.
2. The spec is drafted and approved one section at a time, then reviewed.
3. Impeccable and Hallmark each design the card, panel and eye in their own session. The author compares both in Chrome.
4. Early tests, before the full build: the hover card on a real icon, the eye at real size, and the first batch of lines.
