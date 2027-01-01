# Cece's face

**Decided:** the author chose **Knot**, from a second round of faces in Bun's ink line. She is in [faces-ink.js](faces-ink.js). The rest of this page is the record of round one, where Fringe was my pick.

Open [index.html](index.html). It works from disk and on a phone.

## The pick

**Fringe:** cut paper, a choppy black fringe over one eye, a dyed streak and one earring. The one eye you can see is the eye in the taskbar.

| Face | Style | Taskbar eye | At 40 px (counts twice) | Fits A to D | Moves | Slint | Total |
|---|---|---|---|---|---|---|---|
| **Fringe** | Cut paper | Her own | 5 | 5 | 3 | 4 | **22** |
| Crop | Ink line | Separate logo | 4 | 4 | 5 | 3 | 20 |
| Profile | Geometric | Her own | 4 | 4 | 3 | 5 | 20 |
| Specs | Cut paper | Separate logo | 4 | 4 | 4 | 4 | 20 |
| Bob | Geometric | Separate logo | 3 | 4 | 4 | 5 | 19 |
| Bun | Ink line | Her own | 3 | 3 | 5 | 3 | 17 |

These are my own scores, judged by eye. The reasons are on the page. It was close: with 40 px counted once, Fringe leads by one point.

## What the reviewer changed

A fresh reviewer said to keep her but redraw parts. All of this was done:

* **Asleep** looked like an eyepatch. Now the whole lid closes along the lower edge of the eye.
* **Alarmed** looked like Halloween. Now the pupil stays full size and the mouth is a smooth oval.
* **The broken taskbar eye** had a cross that read as dead. Now it's a wide eye with a red alert dot.
* **Pleased** looked like bored at 40 px. The mouth moves further, and the lower lid lifts.
* **More to her:** a wider face, a liner wing, an earring, and a hair streak that takes the theme color.
* **The reasons** for the other five were unfair in places, so they were rewritten.

She has a mild echo of a cartoon girl with hair over one eye. The adult jaw, the cropped cut, the streak and the earring keep her apart. Worth a second look before anything is made public.

## Expressions

| Expression | When |
|---|---|
| Bored side-eye | Resting, and when she has no joke |
| Smirk | A Flirty line |
| Unimpressed | A Behaved line, and nothing recorded yet |
| Pleased | A Feral line, and first launch |
| Asleep | Hush |
| Alarmed | Recording is broken |

## Movement

| What | How | Time |
|---|---|---|
| Hover | Brow up, lid lifts, she looks at you | 130 ms |
| Press | Squint, brow down | 60 ms |
| Click | A smirk, then back | 140 ms, held 700 ms, back in 260 ms |
| Blink | Every 5 to 10 seconds | 240 ms |
| Glance | Toward a nearby pointer, or a tap | 180 ms |

Nothing loops. With reduced motion she changes pose without moving, and doesn't blink or glance.

## Hard in Slint

* The eye is cut to a six-sided shape. If the CPU renderer can't clip to it, draw the lid as its own shape and cover the overflow with skin.
* Check that path drawing works in Slint's CPU renderer before anything else.
* The taskbar eye needs pre-drawn frames.

## Not tested

A real phone, a real Windows tray, and Slint.
