# Side-eye, Hallmark designs

Open [compare.html](compare.html) in Chrome to see all four versions side by side. No server is needed.

## The chosen design: B, with colors

The author picked B and asked for a night mode first, then other colors, and a fuller avatar. Open [side-eye/index.html](side-eye/index.html).

| Color | Ground | Accent | Her streak |
|---|---|---|---|
| **Night** (starts here) | Brown-black, from version C | Soft pink | Pink |
| **Green** | B's forest green | Peach | Orange |
| **Orange** | Burnt orange | Butter yellow | Teal |
| **Blue** | Deep blue | Coral pink | Coral |

* **Quick switch:** the split circle beside her name. Each click moves to the next color. Settings has a "Color" row with all four.
* **Night has no bright surface.** The biggest app's tile is a dim rose instead of cream, and the prototype page is dark too.
* The choice is remembered.
* **Settings now holds ten controls:** the brief's seven, plus Color, New joke and Erase history. The brief needs updating.
* Settings puts Cece beside her line, which makes room for the new row.
* B itself is unchanged in [b/](b/index.html). The colors are in [themes.css](side-eye/themes.css): one block of values per color, so adding another is quick.

**My choices, easy to change:** night is the default, green is the deep green from B and not a pale sage, and night doesn't switch on by itself in the evening.

**Checks:** 26 checks pass for the color switch with mouse, keyboard and touch. Every state was drawn in all four colors, and nothing scrolls or gets cut off.

**Polish, at the author's request.** Text color now has four jobs: bright for the number, soft for names, amber for more, green-blue for less. The big tile also shows its share, visits and longest stretch. The week has an average line. Settings is in three groups. A fresh reviewer had five findings: four are fixed. The font credit moved to a tooltip on the version line.

**Her face is Knot,** chosen by the author: Bun's ink line with filled-in hair, small hoops and a choker. Add `&face=marks` (or any other face name) to the page's address to see another.

### New joke and Erase history

Both were asked for after the color round, and exist only in `side-eye/`.

**New joke** sits under Joke level. It steps through every time I open it, 30 minutes, 1 hour (the default), 2 hours and 3 hours.

* With "every time I open it", each opening of the card or panel shows the next line from the chosen level, in order, so none repeats until all have been shown.
* Going from card to panel, changing tabs, or coming back within 30 seconds all count as the same opening.
* Hush still wins. The eye never announces anything in this mode, so the prototype's "New remark arrives" button is off.
* The prototype doesn't run the real timers. "New remark arrives" stands in for them.
* Week, Month and the empty states keep their own lines.

**Erase history** is the last thing in Settings, outside the groups.

* The question slides up over the lower half of Settings. Keep is focused, Escape also keeps, and Cece looks away until you reach for Erase.
* After Erase, Today, Week, Month and the card are empty, and she says "Hi. Have we met?" Settings don't change.
* It's off while the file can't be read, because nothing could be promised then. That was my choice.

**How it all fits without scrolling:** her name is hidden in Settings because her face is there, her line is one size smaller, the "On this PC" heading is gone, and the Track websites help is now one line: "Browsers are one app. Video stops at the idle limit."

**Checks:** 54 checks pass for the two additions with mouse, keyboard and touch, including text contrast in all four colors. Settings was also measured with every sample line, every joke level, websites on and off, hushed, empty and broken, at desktop and phone size: nothing scrolls. Pictures: [Settings](side-eye/settings-night.png), [the question](side-eye/erase-night.png).

**In `shared/`:** the core calls two optional hooks, `shown` and `escape`, that only this design defines. Versions A to D look and behave as before.

Cece's face has its own page and notes in [avatar/](avatar/index.html).

## Round two: four versions

| Version | In one sentence | Direction | Her line |
|---|---|---|---|
| [A: Poster](a/index.html) | A two-ink gig poster where orange is Cece, teal is you, and moss is where last Monday and today cross | Overprint, kept from round one | A headline in wide capitals |
| [B: Peek](b/index.html) | Your day is a wall of tiles sized by time, and she hides behind the biggest one | Squeeze, dealt 1 of 3 | Big and plain, straight on the green |
| [C: Moon](c/index.html) | A quiet night where she is a moon, and so is every app and day: fuller means longer | Spore, dealt 3 of 3 | A caption under the moon |
| [D: Texts](d/index.html) | Your day is what you sent, and she texts back twice: the fact, then the joke | Custom, not a dealt theme | Two messages |

### What was dealt and rejected

The tool deals three themes at a time. All the pictures behind the choices were looked at first.

| Deal | Theme | Decision |
|---|---|---|
| Playful, second deal | **Squeeze** | **Chosen for B.** Solid green, soft tiles and heavy round type suit someone hiding behind things |
| | Hum | Rejected again. It reads as a children's app and needs paper texture |
| | Halftone | Rejected. Cream, black and one red is too close to A's poster, and dot screens are slow to draw |
| Atmospheric, third deal | **Spore** | **Chosen for C.** A brown-black night with parchment and a little pink. The moons need a dark ground, and this one isn't purple |
| | Terminal | Rejected. Green code on black says developer tool, not Cece |
| | Ultraviolet | Rejected. Purple on black is the obvious goth look |

The other six deals were read as text only and passed over: Arcade, Paste-up, Ribbon, Manifesto, Newsprint, Brutal, Formwork, Editorial, Wayfind, Console, Sticker, Furrow, Blueprint, Terrazzo, Lumen and Bloom. Most were square, printed and close to A.

D is a custom direction, because no dealt theme staged her line as a reply. The first idea for it was passing paper notes, which looked too much like A.

### Fonts and colors

All fonts are free under the SIL Open Font License. The license files are in [fonts/](fonts/). Each version also carries its fonts inside its own `fonts.css`, because font files are blocked when a page is shown in a locked-down frame, such as a published copy. Slint should use the files.

| Version | Fonts | Ground | Text | Hers | Yours |
|---|---|---|---|---|---|
| A | Anybody, Archivo | Newsprint `oklch(91.5% 0.014 92)` | Ink `oklch(17% 0.008 60)` | Orange `oklch(71% 0.19 50)` | Teal `oklch(65% 0.12 212)` |
| B | Gabarito, Manrope | Forest green `oklch(41% 0.1 154)` | Warm white `oklch(99% 0.005 90)` | Peach lids and controls `oklch(83% 0.115 56)` | Lighter green tiles, one pale tile |
| C | Young Serif, Instrument Sans | Brown-black `oklch(15% 0.012 60)` | Parchment `oklch(93% 0.022 85)` | Parchment moon | Parchment phases; pink `oklch(77% 0.09 30)` when chosen |
| D | Solway, Hanken Grotesk | Sky `oklch(91% 0.035 235)` | Navy `oklch(25% 0.075 268)` | Red `oklch(54% 0.205 18)` | White rows with blue fill |

Every value is in that version's `tokens.css`. Joke sizes run from about 18 to 44 px and step down until the line fits.

### The eye

| Version | Drawing | Looking away | Looking at you | Hush | Broken |
|---|---|---|---|---|---|
| A | A disc, a dot and an orange lid | Lid lower, dot to the side | Half-lidded, dot in the middle | Lid shut, grey | Cross |
| B | Two discs, two dots, two peach lids | Lids half down | Lids up | Two closed curves | Two bare crosses |
| C | One moon, cut flat across the top, and a dot | Cut lower, dot to the side | Dot in the middle | Whole moon, dimmed, one closed curve | Cross |
| D | A round red face with two flat-topped eyes and a flat mouth | Eyes slide aside and narrow | Eyes open and level | Two lines, no longer red | Two crosses, no longer red |

**How it moves,** the same in all four:

* Blinks once every 5 to 10 seconds, only in the card and panel. In the taskbar it doesn't.
* Glances in one of eight directions when the pointer is within 190 px, then goes back.
* For a new remark: blinks, then opens looking at you. About 410 ms.
* Hover opens the lid, press squints, click blinks.
* Reduced motion: no blinking or glancing. Poses change without moving.

### Interaction

* Every control has its own look for rest, hover, press, chosen, chosen and hovered, and keyboard focus.
* Press shows within 40 ms, hover takes 110 ms and release takes 160 ms.
* Pointing at an app shows its visits and longest stretch. Pointing at a day shows its exact time and how far it is from average.
* Clicking an app or day keeps that detail in view. Clicking again lets go. Arrow keys move through them.
* Clicking an app in the hover card opens Today with that app already chosen.
* "Everything else" does nothing, so it has no button look.

### On a phone

This is for viewing the prototype only. The app itself is for Windows.

* [compare.html](compare.html) shows one version at a time, with an A to D switch at the top. All four stay in the same state, so switching compares like with like. I chose this over four stacked versions, which would mean scrolling past three to compare two.
* The controls fold away behind one button, so the design comes first.
* Each version on its own opens on the hover card, because an empty desktop looks broken on a small screen.
* **Tap** the eye for the card, **tap again** for the panel, and **hold** for the menu. Tapping outside closes it. Tapping an app or day keeps its detail in view.
* A tap near Cece gets one glance.
* Hover colors are off on touch, or they would stick after a tap.
* App rows and calendar days keep their Windows size, so they are smaller than usual for a finger.
* Round one's page is not adapted for phones.

### Sample data

Today and the week of 11 to 17 January are the brief's numbers. Everything else is invented: other days, weeks and months, last Monday's split, every visit count except Slack's 214, and every longest stretch except Figma's 2h 10m.

In B, tiles match time by area until one gets thinner than 26 px, then it stays 26 px so it can be read. An app with no time last Monday gets 40 px, so "none last Monday" fits.

### Hard in Slint

**All four**

* **Tray eyes** need pre-drawn frames for each size and taskbar color. Not tested.
* **Glancing** only works while the pointer is over Side-eye's own window. Outside it, the app would have to ask Windows where the pointer is.
* **Moving from the icon onto the hover card** needs the app to keep the card open itself. Windows won't do it.
* **Joke fitting** needs text measured in Rust.

**One version only**

| Version | What will be hard |
|---|---|
| A | Clipping the lid to a circle. Wide fixed font files, not a variable font |
| B | Cutting the eyes off at the tile edge. Working out the tile sizes in Rust |
| C | The moon phases are curved paths. Draw about 20 once and reuse them |
| D | Message corners have different sizes. Check that Slint's CPU renderer draws those well |

### Checks

**In Chrome, opened from disk, with real pointer and keyboard input.** 413 scripted checks pass across the four versions and the comparison page, with no console errors. They cover hover, press, click, right-click, dragging the eye out, every tab and setting, arrow keys, Escape, focus rings, blinking, glancing, reduced motion, text contrast while pressed, and page widths from 320 to 1920. All 30 states were also rendered in each version. Nothing scrolls, and every line in the picker fits.

**At 390 px with touch,** using Chrome's phone emulation: 85 more checks pass. They cover tap, tap again, hold, tapping apps, days and settings, the folding controls, the A to D switch, and no sideways scrolling.

**Hallmark's sweep.** 0 fails and nothing left open on five screens per version. Two rules are waived, with reasons at the top of each `style.css`: tight line spacing on long jokes (75), and tile height in B (39b). B also waives tile padding (72).

**Fresh reviewers,** one per version. They found 23 things, and all are fixed. The main ones:

* **All:** week and month totals disappeared when you pointed at a day. They now stay.
* **A:** two pressed buttons had unreadable text. Orange and moss marked the busiest day as well as last Monday. Now they mean only last Monday.
* **B:** days off looked the same as short days. "Broken" looked like "looking at you" in the taskbar.
* **C:** the moon's curved lid looked like horns. It's now cut straight.
* **D:** bars ran under the text. Cece had a message bubble even when quiet.

The reviewers read code and screenshots. They didn't see the motion.

**Not tested:** a real Windows tray, display scaling, high contrast mode, screen readers, a real phone, and anything in Slint.

## Round one

This is the first design, kept as it was. Open [index.html](index.html).

Open [index.html](index.html) in Chrome. No server is needed.

### The idea

Side-eye is a two-ink gig poster that happens to live by the clock: grey newsprint, black liner, one orange ink and one teal ink. Orange is Cece and teal is you, so where her copy of your day crosses the real thing, the ink prints dark moss, and that overlap draws the charts and her eye. Almost nothing moves except the eye, which has a heavy orange lid, a winged liner and a habit of looking at the clock until she has something to say.

### How each line is set

A joke has a fact and a turn. The fact is small, in plain type. The turn is large, in poster capitals. In the line data this is one mark, `61 visits to Slack.|Nobody's that interesting. I'd know.`, so all 500 or so lines need that mark placed by hand. A line with no split is set large in full.

When Cece is quiet, the day's total takes the big space instead, and the eye looks away. That is why the card still looks finished without a joke.

### How the direction was chosen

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

### Colors

| Name | Value | Job |
|---|---|---|
| Paper | `oklch(91.5% 0.014 92)` | Card, panel, menu, white of the eye |
| Ink | `oklch(17% 0.008 60)` | Text, rules, tab bar, liner, the broken state |
| Orange | `oklch(71% 0.19 50)` | Cece: her field, her eyelid, last Monday, and the day she marks as busiest |
| Teal | `oklch(65% 0.12 212)` | You: your time, the open tab, the main button, her iris |
| Moss | `oklch(35.5% 0.121 142)` | Only where orange and teal cross. Never holds text |
| Muted | `oklch(42% 0.012 70)` | Secondary text |

Hush replaces the orange field with a darker paper. A broken recorder replaces it with ink. All values are in [tokens.css](tokens.css). Slint needs them converted to hex.

### Fonts and sizes

| Font | Used for |
|---|---|
| Anybody, width 140, weight 900 | Cece's jokes, her name, totals. Always capitals |
| Archivo 400 and 600 | Everything else |
| Archivo 600, width 80 | Chart labels, dates, small facts |

Both are under the SIL Open Font License, and the license files are in [fonts/](fonts/). The four files are fixed cuts of the variable originals, trimmed to Latin letters. The subsetting kept accented European letters but not Cyrillic, Greek or Asian scripts, so app names in those need a system fallback.

Sizes in px: 12, 13, 14, 16, 19, 23, 28, 33, 44. A joke takes the biggest size at which its longest word fits and it stays within its line count: 44 or 33 up to two lines, 28 up to three, 23 up to four, then 19. Below that it would drop to 16, which no sample line needs.

### Motion

| What | How | Time |
|---|---|---|
| Eye looks at you | The lid lifts, then the iris crosses | 520 ms |
| Eye looks away | The same, reversed | 520 ms |
| Card, panel and menu open | Rise 8 px and fade in | 160 ms |
| Bars, when a panel opens | Pull out from zero | 220 ms |
| Hover over Quit | She looks at you | 300 ms |

Tabs, buttons and switches change at once. Nothing loops. With reduced motion on, everything jumps to its end state.

### The eye

One drawing in [eye.js](eye.js), controlled by two numbers: where she looks, and how far the lid is down. Line weight and iris size change at 16, 20 and 24 px and up. States: away, at you, hush (shut), and broken (crossed out). In the card she keeps a slightly heavy lid even when looking at you. In the taskbar the eye opens fully, so the two states differ in shape and not just in color.

### Sample data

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

### Track websites

A switch in Settings, on by default. The control strip has it too, and it works with every other state.

When it is off:

* Today and the card show YouTube's time under Chrome. Last Monday moves the same way, so the comparison still adds up: Chrome is 31m more, and the day is still 1h 34m more.
* Lines about a website are skipped at every level. In this sample those are YouTube, WebMD and the bank. Slack stays, because here it is the desktop app.
* If her current line names a site, she switches to one that doesn't.
* The helper text appears under the switch. It is hidden when the switch is on, because it would not be true then.
* Past weeks and both months keep their sites. The current week holds only today, so it matches Today.

For the real app, each line needs a tag saying whether it is about a website. The prototype matches names, which will not scale to 500 lines.

To make room, the joke in Settings is smaller (19 px) and the level description sits beside its label.

### Hard in Slint

* **Tray animation.** Windows tray icons are bitmaps. The eye needs about 10 pre-drawn frames per look, for each size and taskbar color, swapped on a timer. Not tested.
* **The eye in the card.** The iris and moss are clipped to a curved shape. If Slint's software renderer cannot clip to a path, use the same pre-drawn frames at card size.
* **Joke sizes.** Slint has no built-in fit to box. Measure the text in Rust, or store a size with each line.
* **Fixed fonts only.** Do not rely on variable width in Slint. Use the four files here.
* **Tight letters.** Line height is 1.02 and tracking is slightly negative. Check how Slint spaces lines of capitals.
* **The hover card.** Showing it from a tray icon is still untested, as the main brief says.
* **Long app names.** They cut off with an ellipsis. The full name shows on hover here, and would need a small tooltip in Slint.
* **Dragging the eye out.** The prototype lets you try it. The real app can only show the picture, because Windows owns that area.

### Checks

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
