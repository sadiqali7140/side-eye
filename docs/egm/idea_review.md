# Side-eye: goldfish review of the idea

> A record of what seven reviewers said about the live-text version. The current decisions are in [the brief](../concepts_brief.md).

* **Author:** Sadiq Ali
* **Date:** 2027-01-01
* **Stage:** Brainstorm. This is a working brief, not a specification.

## Overview

Side-eye is a small Windows 11 app, built in Rust and Slint, made for fun by a designer for their own use. It records time by foreground app and known website, then comments on it in a dry, flirty voice.

* **Taskbar (home):** live text with the day's total above the current app's name. An icon beside the clock is the backup.
* **Hover:** a small styled card with one remark and the top three apps.
* **Click:** a panel with Today, Week and Month.
* **Wallpaper piece:** its own design, with the remark large above a strip of the day by hour. It is the first thing cut.

Everything stays on the PC. Browser titles are used to recognize a site and are never saved. When features compete, craft and fun beat perfectly accurate tracking.

It worked if, after two weeks, it still makes the author laugh, they have shown it to people, and they never turned it off.

### Review status

Seven reviewers judged the concept separately, each in a fresh context, without seeing the earlier attempt.

| Lens | Focus | Status |
| --- | --- | --- |
| `egm-design` | Architecture | completed |
| `egm-codebase-details` | Finding out what went wrong | completed |
| `egm-zoom-out` | Simplicity and scope | completed |
| `egm-comprehension` | Use and clarity | completed |
| `egm-implementation-readiness` | Readiness to build | completed |
| `egm-structural` | Structure and upkeep | completed |
| `egm-inventive-catalyst` | Resolving trade-offs | completed |

**How far to trust this:** no reviewer ran a test or looked anything up. Claims marked **(check)** come from general knowledge and need confirming.

## Analysis

The reviewers think the concept is worth pursuing, and none asked to reverse a settled decision. It is not ready to specify. Two foundations are unproven: the text living reliably in this taskbar, and the jokes staying funny.

Severity labels: 🔴 Blocker means settle it before writing the spec. 🟡 Major means it would cause real trouble if left open. 🟢 Nit means small. Where reviewers disagreed, the highest rating is shown.

### 🔴 1. The taskbar text is unproven with Slint

TrafficMonitor shows that a native window can sit in the taskbar. It does not show that a Slint window can. Nobody knows yet whether it can be placed there with a clean transparent background, correct scaling, and working hover and click. Attaching it to the taskbar could also let a freeze in Side-eye freeze the taskbar **(check)**. Hover and click both start here, so a late failure would undo the interaction design.

**Suggested test:** put fake text in the taskbar of the author's own PC before designing further. Compare three routes:

1. A Slint window attached to the taskbar.
2. A small native Windows window for the two lines, with Slint for the card and panel.
3. A window floating over the taskbar without being attached.

It should stay readable and clickable through a Windows Explorer restart, sleep and wake, a scaling change, a theme change and a full-screen app. Deliberately freezing it should not freeze the taskbar. This PC reports Windows build 26300. If that is a preview build **(check)**, taskbar changes may arrive here sooner.

### 🔴 2. The voice is the product, but it has no plan

Six of the seven lenses raised stale jokes. The taskbar has a backup; the jokes do not. The author also writes the lines, so they already know every punchline.

* **Repetition:** a steady routine sets off the same lines every day. There is no line count, repeat rule, or rule for when a remark changes.
* **Visibility:** the always-visible text never says anything funny. Remarks wait behind a hover, and the only large display of them is the first thing cut.

**Suggestions:**

* Hold one remark for a while, so hovering again does not draw a new one.
* Remember what was shown and set a minimum gap before repeats. Keep some lines rare.
* Allow silence when there is nothing worth saying.
* Keep lines in an editable text file, separate from the code.
* Test early: write a batch, read it against real days, and cut what no longer lands.

Estimates of how many lines are needed varied. One reviewer suggested 30 for a first trial; another suggested 100 to 150 for version one. Both are judgments, not measurements.

### 🔴 3. "The day's total" has no definition

The concept does not mention idle time, screen lock, sleep, video watched without touching the mouse, or when a day starts. Fun over accuracy excuses being a few minutes out. It does not excuse "nine hours in Figma" when the author was at lunch.

**Suggestions:** stop on lock and sleep, and pause after a fixed idle period. Let remarks fire only on numbers the app is sure about. Gaps can become material too, such as a line about vanishing for two hours.

### 🔴 4. "If Windows blocks it" may never trigger

Windows probably will not report a block. The text may be hidden, covered or misplaced while the app thinks all is well, so the icon never appears.

**Suggestions:** either check regularly that the text exists, is visible and is in the right place, or keep the icon there all the time. Five reviewers raised the always-present icon. It removes the switching problem and gives Hush and Quit a permanent home. The cost is a second item in the taskbar.

### 🔴 5. The backup icon cannot offer the same experience

By the known facts, Slint's icon has only a plain-text tooltip and a click. The live text and the styled hover card would both go. Windows 11 may also tuck new icons into the overflow menu **(check)**.

**Suggestion:** accept a simpler backup. The tooltip shows the total and app, and a click opens the panel with the remark at the top. A styled hover card on the icon would need extra native code.

### 🔴 6. Showing people the app also shows them your day

Showing it to people is a success goal, but the taskbar is visible in screen shares and client calls. Hush hides remarks only, so app and site names remain.

**Suggestions:** make Hush reachable in one or two clicks and consider letting it hide names too. Windows can also exclude a window from screen capture, but whether that works inside the taskbar is unknown **(check)**. It would not help with projectors or people nearby.

### 🟡 Other major points

* **The two lines can be misread.** "6h 12m" above "Figma" looks like six hours in Figma. Keep the content, but separate the lines visually or add a short label, then test it on someone who has not been told.
* **Site recognition will often miss.** Many titles omit the site name, and an article about YouTube can look like YouTube. Start with a short list of sites the author uses, and count the rest as the browser. Because titles are not saved, past misses cannot be corrected.
* **Private browsing is not covered.** Reviewers suggest recording it as the browser only, where it can be detected **(check for each browser)**.
* **The privacy promise must cover logs and crash records**, not only the main data.
* **The app can fail silently.** A stopped tracker can look like a quiet day. Tracking should continue when the taskbar text fails, and the app should say so plainly: "Windows removed the taskbar text. Still recording." A small local log without titles would help find the cause.
* **Rare moments are hard to see.** A preview mode with invented data would let the author view month-end lines, an empty first day or the backup icon on demand. It could double as a safe demo.
* **Taskbar layout is open.** Position, maximum width, long names, a crowded taskbar, auto-hide and several monitors all need an answer. Reviewers suggest supporting only the author's own setup at first.
* **"Report is ready" is unclear.** Week and Month are always viewable, so nothing becomes ready. One reading is that last week is now complete, announced once in the hover card.
* **First run and empty states are missing.** Week and Month start nearly empty, and a two-week trial cannot fill Month.
* **Hush, pause and quit could be confused.** Someone may think Hush stops recording.
* **The voice needs limits beyond "never explicit".** Health, banking, job hunting and adult sites could make a joke land badly. A few approved and rejected sample lines would define the voice better than a mood does.
* **Accessibility is absent.** Taskbar text may be out of reach of the keyboard and screen readers **(check)**. Everything on the hover card should also be in the panel, and the panel needs a keyboard route.
* **History needs a durable format.** Store start and end times, not only daily totals, so numbers can be explained and recalculated. Save often, and copy the file before changing its format.
* **The wallpaper piece is a second unsupported Windows trick** if built as a live window. See contradiction 5 below.

### 🟢 Small points

* Do not count or show Side-eye itself as the current app.
* Show hours and minutes, not seconds. Ignore very brief app switches.
* The hover card needs a short delay and must not take keyboard focus.
* Start with Windows and allow only one running copy, or "never turned it off" can fail by accident.
* "Light" needs a number. One suggested starting target is under 1% processor use when idle and under 100 MB of memory.
* The Slint credit needs a home, such as an About line. **(Check the exact license wording.)**

### Contradictions and ways through them

| # | Contradiction | Pattern | Way through | What it costs |
| --- | --- | --- | --- | --- |
| 1 | Always funny, but a finite set of lines | Preliminary Action, Segmentation | Choose a few remarks a day; tag lines by trigger and rarity | More writing up front; rare lines may go unseen |
| 2 | Visible personality, but a factual taskbar | Dynamics | Keep total over app, with a rare signal that she has something to say | Movement can distract, and it bends a settled format |
| 3 | Live taskbar text, but no official support | Self-Service, Beforehand Cushioning, Extraction | The text checks and reattaches itself; the panel carries the voice if it cannot | Two ways in to maintain |
| 4 | Loose tracking, but jokes built on real numbers | Extraction, Blessing in Disguise | Separate "good enough to chart" from "sure enough to tease about" | Fewer remarks appear |
| 5 | A wallpaper piece, but no way to pin a window | Cheap Dispensables | Draw a picture and set it as the real wallpaper, which should survive Win+D | Not interactive; replaces the author's wallpaper, which must be saved and restored |
| 6 | Showing it off, but keeping the day private | Extraction | Separate what is recorded from what is shown | Hush does more than its name suggests |

**Ideal Final Result:** one small recorder that never depends on anything visible. One shared "what she has to say" feeds every surface. If a surface fails, time is still recorded and the voice still has somewhere to appear.

### Where the reviewers disagreed

* **What to prove first.** Most put the taskbar test first. The use and clarity lens wanted to settle how remarks surface and stay fresh before any taskbar work. The two tests do not depend on each other.
* **When to drop the wallpaper piece.** Three reviewers would move it out of version one now. The inventive lens thinks the picture route might make it cheap enough to survive, but would still cut it first.
* **Month view.** One reviewer would add it after the trial. Others keep it but build it late.

## Goals vs. Non-Goals

* **In-Scope Goals** (set by the author):
  * Time recorded by foreground app and known website
  * Live taskbar text with the day's total over the current app, and an icon as backup
  * A styled hover card with one remark and the top three apps
  * A click-open panel with Today, Week and Month
  * Pre-written remarks based on real numbers, with a hush mode
  * A line when a weekly or monthly report is ready
  * The wallpaper piece, if time allows
* **Out-of-Scope Non-Goals** (set by the author):
  * HTML reports or exports
  * Billing or projects
  * AI-written remarks
  * Explicit content
  * Saving browser titles
  * Sending data off the PC
  * A large settings area
* **Further exclusions suggested by reviewers, not yet agreed:** a site-rule editor, a browser extension, Windows notifications, usage analytics, and support for every monitor and taskbar layout.

## Alternatives Weighed

**Already ruled out by the author's decisions**

* **Wallpaper as the main home:** the author chose the taskbar, with the wallpaper as an add-on.
* **Icon only, without live text:** the author chose live text with the icon as backup.
* **HTML reports:** the author wants all reports in the app.

**Raised by reviewers; the author has not ruled on these**

* **Build on ActivityWatch**, an existing local tracker. It would remove most tracking work. The reviewer advised against it because it adds a second background app and stores window titles by default **(check)**. It could help compare totals during the trial.
* **Use ManicTime or RescueTime.** They cover reports, but not the voice or the taskbar design.
* **Write a TrafficMonitor plugin.** This could be a quick test or a fallback host **(check)**. It would tie Side-eye to another app and limit its look.
* **Host the wallpaper piece in Rainmeter.** This is an existing home for desktop widgets, but another app to run.
* **Pin a live window behind the desktop icons.** Windows does not support this. Six reviewers preferred the picture route if the piece is built.

## Key Decisions & Staging for Next Steps

### Settled, to carry forward

* Rust and Slint, taskbar first, live text with an icon as backup
* Day total over app name
* Styled hover card, and all reports inside the app
* Flirty, pre-written voice with hush
* Craft and fun before perfect accuracy
* Wallpaper piece cut first

### Decisions the author still needs to make

**Settle before the spec**

1. **How does a remark reach you when you are not hovering?** Options raised: only on hover, a small "she has something to say" signal, or a rare swap of the taskbar's second line. The last two bend the settled taskbar format.
2. **How many lines will you write, how often may one repeat, and how long does a remark stay?**
3. **What counts as time?** Decide the idle limit, whether video and calls count, and whether a day starts at midnight or later, such as 4 a.m.
4. **Is the icon always there, or only when the taskbar text fails?**
5. **Is a simpler backup acceptable?** That means a plain tooltip, with a click opening the panel. If the taskbar text broke for a month, would you still run Side-eye?
6. **What does Hush cover?** Decide whether it hides app and site names, applies to report lines, and ends by itself.
7. **If Slint cannot draw the taskbar text, may native Windows code draw those two lines?** Slint would still draw the card and panel.

**Can be settled while drafting**

8. Does the wallpaper piece leave version one now, or stay as the first cut? If it is built, may it replace your actual wallpaper and update about hourly?
9. Does Month ship at the start or after the two-week trial?
10. In a browser, does the taskbar show the site or the browser? Which sites matter to you?
11. What happens in private browsing windows?
12. Which topics are off limits for jokes?
13. What does "report is ready" mean, and where does it appear?
14. Which monitors, scaling and taskbar alignment do you use, and is the Widgets button on?
15. Do you need pause tracking, "forget this app" or "delete today"? How long is history kept?

### Suggested order of work

This follows the majority view and depends on the answers above.

1. Test fake text in the real taskbar. Write and try a first batch of lines at the same time.
2. Build the recorder and run it for a few real days.
3. Add the live text, icon and hover card, and try the remarks against real numbers.
4. Build the panel.
5. Run the two-week trial.
6. Return to the wallpaper piece if it is still wanted.
