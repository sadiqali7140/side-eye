# Cece's lines

One line per row: `trigger | line`. Three files, one per joke level. A higher level includes the lower ones.

**Rules:** 90 characters at most once slots are filled. No exclamation marks, emoji or em dashes. She only knows app and site names, times and counts, never what was on a page.

**Slots:** `{t}` app or site, `{h}` duration, `{n}` visits, `{time}` clock time, `{d}` days, `{p}` percent, `{weekday}` day name.

| Trigger | When | Slots |
|---|---|---|
| `late_night` | Active after midnight | time, t |
| `many_visits` | One app opened again and again | t, n |
| `one_app` | One app takes most of the day | t, h |
| `long_stretch` | A long stretch with no break | t, h |
| `video` | Hours of video | t, h |
| `late_start` | First activity after noon | time |
| `early_finish` | Yesterday ended early | time |
| `short_day` | Very little time yesterday | h |
| `long_day` | Ten hours or more today | h |
| `weekend` | Hours on a weekend | h, weekday, t |
| `streak` | Same top app five days running | t |
| `return` | An app comes back after weeks | t, d |
| `brief_open` | An app opened for seconds | t, h |
| `gap` | Back after hours away | h |
| `week_ready`, `month_ready` | A finished week or month | none |
| `up`, `down` | Total against the period before | p |
| `any` | Any ordinary day | h |
| `app:NAME` | Time or visits in one named app. Picked before a matching `cat:` line | h, n |
| `cat:NAME` | Time or visits in one kind of app | t, h, n |

**Kinds of app for `cat:`** `design`, `chat`, `email`, `meetings`, `docs`, `sheets`, `notes`, `ai`, `code`, `social`, `jobs`, `bank`, `dating`, `health`, `food`, `shopping`, `adult`, `games`, `music`, `settings`

**Named apps for `app:`** `claude`, `stremio`, `figma`, `youtube`, `blender`, `discord`. Claude counts in the desktop app, a browser tab or a terminal it runs in, where that can be recognized. Stremio counts as video.
