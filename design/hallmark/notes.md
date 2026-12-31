# Side-eye, the Hallmark version

Open [index.html](index.html) in Chrome. No server is needed.

## The idea

Side-eye is a two-ink gig poster that happens to live by the clock: grey newsprint, black liner, one orange ink and one teal ink. Orange is Cece and teal is you, so where her copy of your day crosses the real thing, the ink prints dark moss, and that overlap draws the charts and her eye. Almost nothing moves except the eye, which has a heavy orange lid, a winged liner and a habit of looking at the clock until she has something to say.

## How each line is set

A joke has a fact and a turn. The fact is small, in plain type. The turn is large, in poster capitals. In the line data this is one mark, `61 visits to Slack.|Nobody's that interesting. I'd know.`, so all 500 or so lines need that mark placed by hand. A line with no split is set large in full.

When Cece is quiet, the day's total takes the big space instead, and the eye looks away. That is why the card still looks finished without a joke.

## How the direction was chosen

Hallmark's own tool dealt three themes. All three pictures were looked at before choosing.

| Dealt | Theme | Decision |
|---|---|---|
| 1 | **Overprint** | **Chosen.** A flyer for a night you weren't invited to suits Cece better than a dark room would. It uses only flat fills, which a CPU renderer draws easily. Its two crossing inks also give the app a real idea: her copy laid over your day. |
| 2 | Sticker | Rejected. Hot pink, lime and tilted cards are cheerful and loud. Cece is dry. Tilted cards also waste space in a 300 px card. |
| 3 | Hum | Rejected. Torn paper and rounded letters read as a reading app for children. It also depends on grain and paper texture, which the renderer limits rule out. |

There was no second deal. Dark purple was avoided: the goth part is the liner, the deadpan and the flat black, not the background.

**Where this departs from the theme**

* It uses no paper grain and no blend modes, because of the renderer limits. Moss is a fixed color, painted where the two shapes overlap.
* Overprint normally uses a third family, Archivo Narrow. Here that is Archivo at a narrow width, so the app bundles two families.
* The theme sets nothing in motion. The brief wanted the card and panel to move, so they get one short entrance.
* The theme bans shapes drawn to show off the overlap. The eye is the app's icon, not decoration, so it stays.

## Colors

| Name | Value | Job |
|---|---|---|
| Paper | `oklch(91.5% 0.014 92)` | Card, panel, menu, white of the eye |
| Ink | `oklch(17% 0.008 60)` | Text, rules, tab bar, liner, the broken state |
| Orange | `oklch(71% 0.19 50)` | Cece: her field, her eyelid, last Monday, and the day she marks as busiest |
| Teal | `oklch(65% 0.12 212)` | You: your time, the open tab, the main button, her iris |
| Moss | `oklch(35.5% 0.121 142)` | Only where orange and teal cross. Never holds text |
| Muted | `oklch(42% 0.012 70)` | Secondary text |

Hush replaces the orange field with a darker paper. A broken recorder replaces it with ink. All values are in [tokens.css](tokens.css). Slint needs them converted to hex.

## Fonts and sizes

| Font | Used for |
|---|---|
| Anybody, width 140, weight 900 | Cece's jokes, her name, totals. Always capitals |
| Archivo 400 and 600 | Everything else |
| Archivo 600, width 80 | Chart labels, dates, small facts |

Both are under the SIL Open Font License, and the license files are in [fonts/](fonts/). The four files are fixed cuts of the variable originals, trimmed to Latin letters. The subsetting kept accented European letters but not Cyrillic, Greek or Asian scripts, so app names in those need a system fallback.

Sizes in px: 12, 13, 14, 16, 19, 23, 28, 33, 44. A joke takes the biggest size at which its longest word fits and it stays within its line count: 44 or 33 up to two lines, 28 up to three, 23 up to four, then 19. Below that it would drop to 16, which no sample line needs.

## Motion

| What | How | Time |
|---|---|---|
| Eye looks at you | The lid lifts, then the iris crosses | 520 ms |
| Eye looks away | The same, reversed | 520 ms |
| Card, panel and menu open | Rise 8 px and fade in | 160 ms |
| Bars, when a panel opens | Pull out from zero | 220 ms |
| Hover over Quit | She looks at you | 300 ms |

Tabs, buttons and switches change at once. Nothing loops. With reduced motion on, everything jumps to its end state.

## The eye

One drawing in [eye.js](eye.js), controlled by two numbers: where she looks, and how far the lid is down. Line weight and iris size change at 16, 20 and 24 px and up. States: away, at you, hush (shut), and broken (crossed out). In the card she keeps a slightly heavy lid even when looking at you. In the taskbar the eye opens fully, so the two states differ in shape and not just in color.

## Sample data

* Today and the week of 11 to 17 January are the brief's numbers.
* **Invented:** last Monday's split by app, every other day and week, December and January, all visit counts except Slack's 214, and all stretches except Figma's 2h 10m.
* Today is a pretend Monday, 18 January 2027, so the comparison with last Monday's 4h 38m comes from the brief's own week.
* Cece's lines are not matched to the sample numbers. Some mention times the panel does not show.

**New lines written here, for your veto**

* "You took a week off in December. I counted the ceiling tiles."
* "Nothing all week. I hope it was a beach."
* "Nothing yet. Open something. I'll wait."
* "I saw that." This is the three-word test.

Settings labels, help text and the broken-state advice are also new.

## Track websites

A switch in Settings, on by default. The control strip has it too, and it works with every other state.

When it is off:

* Today and the card show YouTube's time under Chrome. Last Monday moves the same way, so the comparison still adds up: Chrome is 31m more, and the day is still 1h 34m more.
* Lines about a website are skipped at every level. In this sample those are YouTube, WebMD and the bank. Slack stays, because here it is the desktop app.
* If her current line names a site, she switches to one that doesn't.
* The helper text appears under the switch. It is hidden when the switch is on, because it would not be true then.
* Past weeks and both months keep their sites. The current week holds only today, so it matches Today.

For the real app, each line needs a tag saying whether it is about a website. The prototype matches names, which will not scale to 500 lines.

To make room, the joke in Settings is smaller (19 px) and the level description sits beside its label.

## Hard in Slint

* **Tray animation.** Windows tray icons are bitmaps. The eye needs about 10 pre-drawn frames per look, for each size and taskbar color, swapped on a timer. Not tested.
* **The eye in the card.** The iris and moss are clipped to a curved shape. If Slint's software renderer cannot clip to a path, use the same pre-drawn frames at card size.
* **Joke sizes.** Slint has no built-in fit to box. Measure the text in Rust, or store a size with each line.
* **Fixed fonts only.** Do not rely on variable width in Slint. Use the four files here.
* **Tight letters.** Line height is 1.02 and tracking is slightly negative. Check how Slint spaces lines of capitals.
* **The hover card.** Showing it from a tray icon is still untested, as the main brief says.
* **Long app names.** They cut off with an ellipsis. The full name shows on hover here, and would need a small tooltip in Slint.
* **Dragging the eye out.** The prototype lets you try it. The real app can only show the picture, because Windows owns that area.

## Checks

**Tested in Chrome, opened from disk, with a script.** 58 checks passed, with no console errors: hover, click, right-click, outside click, Escape, tab and arrow keys, the joke level, switches and steppers, Track websites on and off, paging, the month calendar, dragging the eye out, Quit, reduced motion, and page widths from 320 to 1920. Every line in the picker was also opened in the card, Today and Settings. All fit without scrolling with Track websites on. With it off, the 90-character line in Settings may scroll the credits.

**Hallmark's sweep.** Floor 0 fails. Reflex 0 open, 2 waived (72 and 75, only in the long-text state). 1 finish note answered (F4) and 2 warnings dismissed (41). The reasons are at the top of [style.css](style.css). It ran on the desktop and on the main panel, card and menu states, not on every combination of states.

**Fresh reviewer.** It asked for fixes and found 8 things. Seven are fixed:

* Settings showed a joke even when she was quiet, broken or brand new.
* The default joke said three hours in Figma, but the week's longest stretch said less.
* The color key fell off the bottom with six apps and a long line.
* The total was as loud as her line, so it is now smaller.
* Sample data was not labelled. The control strip now says so.
* The broken card said a click would try again, but it opens the panel.
* Three labels were unclear.

One was tried and dropped: keeping a sliver of orange lid in the taskbar when she looks at you. At 16 px it turned to mud. Her iris was moved clear of the liner instead.

**Not tested**

* Real Windows tray icons, display scaling, high contrast mode and screen readers
* Anything in Slint

**What would help most:** her real lines with the split marked, so every one can be run through the size check.
