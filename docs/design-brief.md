# Side-eye: shared design brief

Two design sessions work from this page: one with Impeccable, one with Hallmark. Both show the same content and states, so the comparison is about design. Layout, type, color, shape, motion and character are open.

Read [the brief](concepts_brief.md) and [Cece's lines](cece.md) first.

## Priorities

1. It should be good enough to show other designers.
2. Cece is the star. Her line is what people read first.
3. It must feel tiny and quick: few controls, nothing to learn.

## Design these

| Surface | Must contain |
|---|---|
| **Eye icon** | Two states: looking away, and looking at you. Shown at 16, 20, 24 and 32 px, on light and dark taskbars, plus a hush version |
| **Hover card** | Cece's name, her line, the day's total, top three apps with times. About 300 px wide |
| **Panel: Today** | Total, her line, up to six apps with times and a comparison, "Everything else" |
| **Panel: Week** | Total, seven days, top three apps, busiest day, most visited, longest stretch, her closing line, previous and next |
| **Panel: Month** | The same for a month, with every day visible |
| **Panel: Settings** | Joke level (Behaved, Flirty, Feral), Hush, Track websites (on by default), idle limit, video and call limit, day start, Start with Windows; version and credits below |
| **Right-click menu** | Hush, Settings, Quit |

The panel is about 340 px wide, up to 560 px tall, and opens above the clock at the bottom right.

## States

* First launch: "I'm Cece. I'm copied on everything now." Asks about starting with Windows and shows how to drag the icon out from under the arrow.
* Nothing recorded yet, and an empty week.
* No joke right now: she stays quiet, and the card still looks finished.
* Hush on: no jokes; app names and times remain.
* A new remark arriving: the eye moves from away to you.
* Long app name, long line (90 characters), and a line of three words.
* Track websites off: YouTube and other sites disappear and their time counts as Chrome. Today becomes Figma 3h 02m, Chrome 1h 58m, Slack 37m, Notion 21m, Everything else 14m. Under the setting: "Browsers count as one app. Online video stops at the idle limit."
* Something is broken: "I can't read my notes. Nothing is being recorded."

## Sample data

* **Today, 6h 12m:** Figma 3h 02m, YouTube 1h 10m, Chrome 48m, Slack 37m, Notion 21m, Everything else 14m
* **Week, 31h 05m:** Mon 4h 38m, Tue 6h 36m, Wed 4h 02m, Thu 7h 29m, Fri 5h 14m, Sat 53m, Sun 2h 13m. Figma 16h 20m, YouTube 5h 41m, Slack 3h 12m. Busiest: Thursday. Most visited: Slack, 214. Longest stretch: Figma, 2h 10m
* **Month:** invent believable days and label them as sample data
* **Lines:** use Cece's from `cece.md`. Show at least one from each level

## Limits

* The final app is built in Slint with a CPU-only renderer. Use solid colors, simple gradients, shapes, text, opacity, position and size. No blur, glass, web shaders, video or large images.
* Bundle at most two font families, with licenses that allow it.
* No looping animation. Motion lasts under 250 ms, except the eye, which may take up to 600 ms. Respect reduced motion.
* Everything works by keyboard. Text contrast is at least 4.5:1.
* It sits over any wallpaper, beside a light or dark Windows taskbar.
* No em dashes, exclamation marks or emoji in the interface.

## Deliver

One folder with:

* `index.html`: a working prototype that opens directly in Chrome. It shows a plain mock desktop with a taskbar. Hover the eye for the card, click for the panel, right-click for the menu. A small control strip outside the design switches states.
* `notes.md`: the idea in three sentences, colors, fonts and sizes, motion, and anything that will be hard in Slint.

Don't open the other session's work or anything in `docs/design/` and `docs/designs/`. Those are old and would bias the result.

## Round two: Hallmark concepts

The author chose Hallmark over Impeccable and wants more range before settling. Everything above still applies, except where this section says otherwise.

**Four versions, A to D**

* **A** keeps the two-ink poster idea and improves it.
* **B, C and D** are new concepts. Each differs from the others in layout, type, color and how Cece's line is staged, not only in palette.

**The eye, in every version**

* **Simple:** a few flat shapes, readable at 16 px. It should look like a symbol, not anatomy.
* **Less creepy:** friendly, dry and a little bored. No realistic iris, lashes, veins, wet highlights or wide stare.
* **Animated:** it blinks now and then, glances toward the pointer when the pointer is near, and turns to you when there is a new remark. It reacts to hover, click and press, and closes for hush.
* **Cheap:** it moves in short bursts and is still in between. In the taskbar it moves only for a new remark, hover, press and hush. With reduced motion it changes pose without moving.

**Interaction, on every control**

* Hover, press, click result, keyboard focus and selected each look different. This covers the eye, tabs, app rows, bars, days, buttons, switches, steppers, joke levels and menu items.
* Press responds within 100 ms. Hover and release take 80 to 180 ms.
* Hovering or focusing an app or a day shows something useful, such as visits or the exact time. Nothing essential is available only on hover.
* Things that do nothing when clicked must not look clickable.

## Cece's avatar

Starts once the four versions are finished and shared, without waiting for the author's feedback on them. Claude explores several and picks one; the author can overrule it.

**Decided by the author**

* **Form:** a simple face, made of a few flat shapes.
* **Goth level:** only a hint, such as dark liner or a black fringe. Her voice does the rest.
* **Resting expression:** bored side-eye. Half-closed eyes, looking off to one side.
* **Movement:** small reactions. She blinks, glances, and raises an eyebrow on hover and click.
* **Not:** too cute, and nothing Halloween (bats, skulls, cobwebs, coffins).
* **Style:** must match the version that gets picked. Try all three: geometric, loose ink line and cut paper.
* **Link to the taskbar eye:** explore both. (1) The taskbar shows one of her own eyes. (2) The eye is the app's logo, she is the person, and they share only a style.

**Also required**

* An adult, never sexualized. Simple and friendly, not creepy. No resemblance to a real person or an existing character.
* Works at 40 px and 160 px, on the hover card, in the panel and at first launch.
* Expressions: bored side-eye, smirk, unimpressed, pleased, asleep for hush, alarmed when recording breaks.
* Colors and line weight can change to suit any of the four versions, because the version isn't chosen yet.

**Choosing:** at least six faces: each of the three styles with each of the two eye links. Judge each on character at 40 px, fit with all four versions, how well she moves, and how easily Slint can draw her. Show the winner in all four versions, and keep the runners-up with the reason each lost.
