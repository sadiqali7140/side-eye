# Side-eye

* **Author:** Sadiq Ali
* **Date:** 2027-01-01
* **Status:** Approved by the author on 2027-01-01, with the changes now included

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
| The jokes run out | Reduced. About 600 lines, with rules against early repeats. |
| "Day total" is undefined | Settled below, and adjustable in Settings. |
| Hush leaves app names visible | Accepted by the author. Hush hides only the jokes. |

**What could still make this fail**

* **The jokes aren't funny.** This is now the biggest risk, and no amount of code fixes it. Lines must be written and read before the interface is finished, not after.
* **Windows hides the icon.** Windows 11 may put new icons under the arrow. If the eye is hidden, its signal is too. First launch must show how to drag it out.
* **The eye is too small to read.** It has to show two looks at about 16 pixels, on light and dark taskbars. This needs testing early.
* **Site names are missed.** Some pages do not name their site in the title. Those count as the browser.

## Cece

* **Voice:** the goth girl next door. Dry, observant and flirty. She notices everything and likes you more than she admits.
* **Sample lines:** "61 visits to Slack. Nobody's that interesting. I'd know." and "You left at 5:30 yesterday. Are they cute?"
* **About 600 lines**, drafted and selected by Claude. They live in [data/lines](../data/lines/README.md). The author can veto any of them.
* **Favorite apps get their own lines:** Claude, Stremio, Figma, YouTube, Blender and Discord. Stremio counts as video.
* **Rare lines:** some appear only for unusual moments, so there is always something unseen.
* **She stays quiet** when there is nothing worth saying.
* **Private browsing** never triggers a joke, at any level.

**Joke level** is a setting. Each level adds to the one before it, and the lines are split across all three.

| Level | What it adds | Lines |
|---|---|---|
| Behaved | Dry and safe for work | 161 |
| Flirty (default) | Teasing and forward, never explicit | 164 |
| Feral | Dark, crude and no topic off limits: death, money, health, dating, job hunting | 283 |

Below Feral, she never jokes about health, money, job hunting, adult sites, loneliness or bodies.

## What Counts as Time

| Rule | Default | In Settings |
|---|---|---|
| No mouse or keyboard input | Stops after 5 minutes, counted back to the last input | Yes |
| Video sites, video players and calls | Keep counting for up to 1 hour without input | Yes |
| A new day starts | 4:00 AM, so a late night belongs to the day before | Yes |
| Lock, sleep and shutdown | Stop at once | No |
| Switches under 2 seconds | Ignored | No |
| Private browsing | Counted as the browser only, where it can be detected | No |

## Settings

Everything is set in the interface. There is no config file to edit. Settings is one short view inside the panel, with nine controls and one button: joke level, when new jokes appear, color, hush, Track websites, idle limit, video and call limit, day start, and Start with Windows. Changes apply at once, with no Save button. New jokes can come on a timer or every time you open Side-eye. An Erase history button at the bottom asks for confirmation. Version and credits sit at the bottom.

**Track websites** is on by default. When it is off:

* All browser time counts under the browser's name, and page titles are not read at all.
* Cece makes no jokes about specific sites. Jokes about desktop apps still work.
* Online video stops counting at the normal idle limit, because the app can't tell it is video. The setting says so.
* Sites already recorded stay in the history.

The right-click menu has three items: Hush, Settings and Quit.

## Goals vs. Non-Goals

* **In-Scope Goals:**
  * Record time by app and known website, automatically
  * An eye icon that signals a new remark
  * A designed hover card: remark and top three apps
  * A designed panel: Today, Week and Month
  * Cece's 600 or so lines, based on real numbers
  * A line from Cece when last week or last month is complete
  * Hush, and one short Settings view
* **Out-of-Scope Non-Goals:**
  * Live text in the taskbar, or a wallpaper piece
  * HTML reports, exports, billing or projects
  * AI-written remarks (planned for version two), accounts, internet access or Windows notifications
  * Saving page titles, in data, logs or crash records
  * A config file, or any setting beyond those above

**It worked if,** after two weeks, it still makes the author laugh, they have shown it to people, and they never turned it off.

**Light means:** under 40 MB of memory with nothing open, and close to no processor use. This is a target to test, not a measurement.

## Chosen Look

* **Design:** Hallmark version B, "Peek". Cece hides behind your biggest app.
* **Colors:** night mode first, in the brown-black of the "Moon" version, then green, orange and blue. A quick switch sits beside Cece's name, and Settings has the same choice.
* **Cece's face:** "Knot", chosen by the author: a black bun, small hoops and a choker, in a loose ink line.

The prototype is on the branch `claude/design-hallmark-5ae839`, in `design/hallmark/side-eye/`.

## Planned for Version Two: Fresh Jokes from AI

A scheduled background job writes new lines for Cece, based on your habits. You choose the AI: a Claude model, another online provider, or a model running on your PC, such as one tuned with Unsloth or a Hermes model.

**What version one must do so this fits later**

* Keep lines as data with a level, trigger and text, separate from the app's code.
* Let new lines be added while the app is running.
* Pick lines the same way, whoever wrote them.

**What must be settled then**

* An online AI would receive some of your habits, which breaks "everything stays on the PC". It must be off by default and show exactly what is sent. A local model avoids this.
* A local model may need gigabytes of memory while it writes, so it should run only on a schedule and then close.
* New lines need a check for quality and joke level before Cece uses them.
* API keys must be stored in Windows Credential Manager, not in the data file.

## Alternatives Weighed

* **Live text in the taskbar:** Rejected by author after review: it is unofficial, and dropping it removes most of the technical risk.
* **Wallpaper piece:** Rejected by author for version one: the effort goes to the card, panel and jokes.
* **Tauri:** Rejected on weight: it runs a browser engine to draw the interface.
* **Direct2D, hand-drawn:** Rejected by author: Slint allows restyling with a live preview.
* **Building on ActivityWatch:** Not chosen: it adds a second background app and does more than this needs.

## Key Decisions & Staging for Next Steps

**Decided by the author:** Slint; icon only; styled hover card; the eye signal; Cece's name and voice; about 600 lines; hush hides only jokes; nine settings, all in the interface, including one to turn off website tracking; three joke levels; no wallpaper piece in version one.

**Next:**

1. The spec is drafted and approved one section at a time, then reviewed.
2. Impeccable and Hallmark each design the card, panel, settings and eye in their own session. The author compares both in Chrome.
3. Early tests, before the full build: the hover card on a real icon, the eye at real size, and the first batch of lines.
