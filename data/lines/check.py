"""Checks Cece's lines: format, triggers, slots, length and duplicates."""
import collections
import pathlib
import re

HERE = pathlib.Path(__file__).parent
FILL = {"t": "Google Calendar", "h": "10h 42m", "n": "142", "time": "12:14 AM",
        "d": "121", "p": "120", "weekday": "Saturday"}
SLOTS = {"late_night": "time t", "many_visits": "t n", "one_app": "t h", "long_stretch": "t h",
         "video": "t h", "late_start": "time", "early_finish": "time", "short_day": "h",
         "long_day": "h", "weekend": "h weekday t", "streak": "t", "return": "t d",
         "brief_open": "t h", "gap": "h", "week_ready": "", "month_ready": "",
         "up": "p", "down": "p", "any": "h"}
CATS = set("design chat email meetings docs sheets notes ai code social jobs bank dating health "
           "food shopping adult games music settings".split())
APPS = {"app:" + name for name in "claude stremio figma youtube blender discord".split()}

seen, problems, total = {}, 0, 0
for level in ("behaved", "flirty", "feral"):
    path = HERE / f"{level}.txt"
    if not path.exists():
        continue
    counts = collections.Counter()
    for number, row in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        trigger, _, line = row.partition(" | ")
        issues = []
        if trigger.startswith("cat:") and trigger[4:] in CATS:
            allowed = {"t", "h", "n"}
        elif trigger in APPS:
            allowed = {"h", "n"}
        elif trigger in SLOTS:
            allowed = set(SLOTS[trigger].split())
        else:
            allowed, issues = set(FILL), ["unknown trigger"]
        used = set(re.findall(r"\{(\w+)\}", line))
        if used - allowed:
            issues.append(f"slot not available: {used - allowed}")
        filled = re.sub(r"\{(\w+)\}", lambda m: FILL.get(m[1], m[0]), line)
        if len(filled) > 90:
            issues.append(f"{len(filled)} characters")
        if re.search("[!\u2014\u2013]", line):
            issues.append("banned punctuation")
        if line.lower() in seen:
            issues.append(f"repeats {seen[line.lower()]}")
        seen[line.lower()] = f"{level}:{number}"
        counts[trigger] += 1
        if issues:
            problems += 1
            print(f"{level}:{number} {'; '.join(issues)} | {line}")
    total += sum(counts.values())
    print(f"{level}: {sum(counts.values())} lines, {len(counts)} triggers")
print(f"total: {total} lines, {problems} with problems")
