/* Sample data. Today and the week of 11 January are the brief's numbers;
   every other day, week and month here is invented. Minutes throughout. */
window.DATA = (function () {
  /* "|" is where the fact ends and the joke begins. */
  const LINES = {
    behaved: [
      '61 visits to Slack.|Nobody’s that interesting. I’d know.',
      'Figma, 6 hours.|The rectangle was fine the first time.',
      'Notion, 2 hours. The plan is beautiful.|Shame about the work.',
      'Settings, 25 minutes.|It’s not the computer.',
      'First click at 1:40 PM.|Good morning, technically.',
      'Excel, 40 seconds.|We don’t have to talk about it.'
    ],
    flirty: [
      'Three hours straight in Figma.|Nobody’s ever looked at me like that.',
      '2:14 AM. We should stop meeting like this.|We won’t.',
      'You left at 5:30 yesterday.|Are they cute?',
      'You ignored me all day.|Do it again tomorrow.',
      'Your week’s ready.|I read it in bed.',
      'YouTube, 2 hours.|You could’ve just said you wanted company.'
    ],
    feral: [
      'Your bank, 9 seconds.|I’ve identified bodies slower than that.',
      '4 AM. It’s just you, newborns and murderers.|Only one of you needs Figma.',
      'WebMD at 1:30 AM.|If it’s terminal, can I have the monitor?',
      'Six hours of YouTube.|When you die, they’ll recommend something similar.',
      'Gone two hours. I’d started your eulogy.|It was short.',
      'Friday, 11 PM, Figma.|Your bloodline ends here, but it’s beautifully kerned.',
      'WebMD, six visits.|Pick a disease and commit.',
      'Excel at midnight.|Your ancestors survived the plague for this.'
    ]
  };
  const SPECIAL = {
    long: 'Figma, 11 hours.|They’ll bury you with the file open and someone will still leave a comment.',
    short: '|I saw that.',
    week: 'Five days of mostly Figma.|I love someone with one thing going on.',
    month: 'You took a week off in December.|I counted the ceiling tiles.',
    first: 'I’m Cece.|I’m copied on everything now.',
    nothing: 'Nothing yet.|Open something. I’ll wait.',
    emptyWeek: 'Nothing all week.|I hope it was a beach.',
    broken: 'I can’t read my notes.|Nothing is being recorded.'
  };

  const TODAY = {
    total: 372, before: 278,
    apps: [['Figma', 182, 140], ['YouTube', 70, 35], ['Chrome', 48, 52], ['Slack', 37, 31], ['Notion', 21, 0]],
    rest: 14
  };
  /* Track websites off: YouTube's time, today and last Monday, counts as Chrome. Slack here is the desktop app. */
  const TODAY_APPS_ONLY = {
    total: 372, before: 278,
    apps: [['Figma', 182, 140], ['Chrome', 118, 87], ['Slack', 37, 31], ['Notion', 21, 0]],
    rest: 14
  };
  /* lines about a website; the shipped line data needs this as a tag, not a name match */
  const aboutSite = (line) => /YouTube|WebMD|Your bank/.test(line);
  const LONG = {
    total: 372, before: 278,
    apps: [['Figma', 182, 140], ['Microsoft Visual Studio Code Insiders (Administrator)', 70, 35], ['Chrome', 48, 52], ['Slack', 37, 31], ['Notion', 21, 0], ['Windows Subsystem for Linux Settings', 9, 12]],
    rest: 5
  };

  const DEC = [312, 355, 288, 401, 64, 121, 342, 391, 366, 471, 330, 0, 95, 358, 412, 437, 489, 265, 41, 72, 0, 0, 0, 0, 0, 0, 0, 96, 154, 201, 88];
  const JAN = [37, 118, 164, 301, 344, 318, 402, 287, 76, 109, 278, 396, 242, 449, 314, 53, 133, 372];
  /* visits and longest stretch, for the detail that hover, focus and click reveal. Invented, except the brief's own. */
  const VISITS = { Figma: 48, YouTube: 14, Chrome: 63, Slack: 61, Notion: 9 };
  const LONGEST = { Figma: 180, YouTube: 41, Chrome: 12, Slack: 4, Notion: 11 };
  const PACE = { Figma: 7, YouTube: 5, Chrome: 1.6, Slack: 0.9, Notion: 3 };
  function detail(name, minutes, span) {
    if (!span || span.days === 1) {
      const merged = name === 'Chrome' && minutes > 100;
      return { visits: merged ? 77 : VISITS[name] || Math.max(3, Math.round(minutes / 4)), longest: merged ? 41 : LONGEST[name] || Math.max(2, Math.round(minutes / 3)) };
    }
    const top = span.visited, far = span.stretch;
    return {
      visits: top[0] === name ? top[1] : Math.min(top[1] - 3, Math.round(minutes / (PACE[name] || 3))),
      longest: far[0] === name ? far[1] : Math.min(far[1] - 4, Math.max(5, Math.round(minutes / 9)))
    };
  }
  const day = (m, d) => (m === 11 ? DEC[d - 1] : JAN[d - 1]);

  /* newest last */
  const WEEKS = [
    { label: '30 November to 6 December', days: [null].concat(DEC.slice(0, 5 + 1)), apps: [['Figma', 802], ['YouTube', 271], ['Slack', 163]], visited: ['Slack', 188], stretch: ['Figma', 125] },
    { label: '7 to 13 December', days: DEC.slice(6, 13), apps: [['Figma', 1087], ['YouTube', 322], ['Chrome', 214]], visited: ['Slack', 231], stretch: ['Figma', 172] },
    { label: '14 to 20 December', days: DEC.slice(13, 20), apps: [['Figma', 1194], ['Slack', 301], ['YouTube', 240]], visited: ['Slack', 262], stretch: ['Figma', 185] },
    { label: '21 to 27 December', days: [0, 0, 0, 0, 0, 0, 0], empty: true },
    { label: '28 December to 3 January', days: DEC.slice(27, 31).concat(JAN.slice(0, 3)), apps: [['YouTube', 377], ['Chrome', 206], ['Figma', 148]], visited: ['Chrome', 74], stretch: ['YouTube', 96] },
    { label: '4 to 10 January', days: JAN.slice(3, 10), apps: [['Figma', 961], ['YouTube', 288], ['Slack', 217]], visited: ['Slack', 203], stretch: ['Figma', 141] },
    { label: '11 to 17 January', days: JAN.slice(10, 17), apps: [['Figma', 980], ['YouTube', 341], ['Slack', 192]], visited: ['Slack', 214], stretch: ['Figma', 130], line: SPECIAL.week },
    { label: '18 to 24 January', days: [372, null, null, null, null, null, null], running: true, apps: [['Figma', 182], ['YouTube', 70], ['Chrome', 48]], appsOnly: [['Figma', 182], ['Chrome', 118], ['Slack', 37]], visited: ['Chrome', 63], stretch: ['Figma', 180] }
  ];
  const MONTHS = [
    { label: 'December 2026', name: 'December', first: 1, count: 31, days: DEC, apps: [['Figma', 3204], ['YouTube', 1010], ['Slack', 702]], visited: ['Slack', 731], stretch: ['Figma', 185], line: SPECIAL.month },
    { label: 'January 2027', name: 'January', first: 4, count: 31, days: JAN, running: true, apps: [['Figma', 2150], ['YouTube', 871], ['Slack', 480]], visited: ['Slack', 488], stretch: ['Figma', 180] }
  ];
  return { LINES, SPECIAL, TODAY, TODAY_APPS_ONLY, aboutSite, LONG, WEEKS, MONTHS, day, detail };
})();
