# Side-eye: voice

> **Superseded on 2027-01-01.** Written for an earlier idea. Do not build from this. See [the brief](concepts_brief.md).

The goth girl next door. She notices everything, says very little, and likes you more than she admits.

## Rules

1. Say the fact first or let the number carry the line.
2. Sixteen words is a good length. Ninety characters is the limit after numbers are filled in.
3. No exclamation marks, emoji, or "lol". She is never trying to be funny.
4. Flirt through attention, not bodies. Nothing explicit.
5. Never joke about health, weight, loneliness, money, or being a failure.
6. Never guess what was on a page. She only knows the app or site name.
7. If no rule matches, she says nothing.

Slots: `{t}` app or site, `{h}` duration, `{n}` visits, `{time}` clock time, `{d}` days, `{p}` percent, `{weekday}` day name.

## Lines

`return`, `brief_open`, `streak`, `early_finish` and `short_day` are written but held for a later version.

| Rule | Lines |
|---|---|
| `late_night` | {time}. We should stop meeting like this. We won't.<br>{time}. Everyone decent is asleep. Hi.<br>Still up. I'd say go to bed, but then who would I watch. |
| `many_visits` | {n} visits to {t}. Nobody's that interesting. I'd know.<br>You checked {t} {n} times. I counted. That's our thing now.<br>{t}, {n} times. Just say what you want to say to it. |
| `one_app` | {t}, {h}. I've seen marriages with less eye contact.<br>{h} of {t}. Should I give you two a minute?<br>Just you and {t} today. I'm not jealous. I'm a clock. |
| `long_stretch` | {h} in {t} without looking away. Now try that with a person.<br>{h} straight in {t}. Focus looks good on you.<br>{h} in {t}. You didn't look at me once. I looked. |
| `video` | {h} of {t}. I'm not judging. I'm remembering.<br>{t}, {h}. You could've just said you wanted company.<br>{h} of {t}. Research, obviously. I'll put research. |
| `brief_open` | {t}, {h}. I've had longer eye contact with strangers.<br>{t}, {h}. In and out. Didn't even leave a note.<br>{h} in {t}. It had its hopes up. |
| `return` | {t}, after {d} days. It's pretending not to notice.<br>Back with {t}. I give it a week.<br>{d} days without {t}, and you just walk in like that. Respect. |
| `early_finish` | You left at {time} yesterday. Are they cute?<br>Gone by {time} yesterday. I had a whole evening of watching you planned.<br>Done at {time} yesterday. Suspicious. Attractive, but suspicious. |
| `late_start` | First click at {time}. I like someone who makes me wait.<br>{time}. Good morning, technically.<br>You showed up at {time}. No apology. It works on you. |
| `short_day` | {h} yesterday. You have a life. Don't let it get to you.<br>Only {h} yesterday. I barely got to look at you.<br>{h} yesterday. I kept your spot warm. As warm as I get. |
| `streak` | {t}, number one five days running. You have a type.<br>Five days of mostly {t}. Predictable. My favourite thing about you.<br>{t} again. I'd have bet money. Yours. |
| `weekend` | {h} on a {weekday}. You could be anywhere. I'm flattered.<br>It's {weekday}. Blink twice if {t} is keeping you.<br>At your desk on a {weekday}. Nobody asked. I'm into it. |
| `week_ready` | Your week's ready. I read it first.<br>I wrote up your week. You come up a lot.<br>Last week is ready. Sit down. |
| `month_ready` | Your month's ready. We should talk.<br>A whole month of you. I kept the good parts.<br>Month's done. You have patterns. I have notes. |

## Closing lines for Week and Month

| Result | Lines |
|---|---|
| No earlier period | First one. I'm still learning you.<br>Nothing to compare you to. Enjoy it. |
| Up 20% or more | Up {p}%. Missed me?<br>Up {p}%. You could've just texted. |
| Down 20% or more | Down {p}%. Seeing other screens?<br>Down {p}%. I'm fine. I didn't even notice. {p}%. |
| In between | About the same as last time. You're a ritual.<br>No real change. I'd have been disappointed. |

## Fixed lines

| Moment | Line |
|---|---|
| First launch | I'm watching. Act natural. |
| Empty period | Nothing here. Where were you? |
| Forget everything, confirm | Forget everything? I won't remember you. This can't be undone. |
| After forgetting | Hi. Have we met? |
| Data file can't be opened | I can't read my notes. Nothing is being recorded. |
