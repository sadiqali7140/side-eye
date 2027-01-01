# Side-eye

A time tracker for Windows 11 with a little fun in it. It quietly records which apps and sites you use, and Cece has something to say about it.

> 61 visits to Slack. Nobody's that interesting. I'd know.

![Side-eye in night mode](app/shots/side-eye-night.png)

## Who's Cece?

Say it out loud: CC, like the line in an email. She's copied on everything you do, and she's only here to comment on it. She won't set goals, block apps or tell you to take a break.

You choose how far she goes: **Behaved**, **Flirty** or **Feral**. Feral is dark and rude, so maybe not while sharing your screen. If you only want the numbers, turn on **Hush**.

## What it does

- Lives as an eye by the clock. Hover for a card, click for Today, Week, Month and Settings
- Shows your time by app and site, compared with last week
- Over 600 jokes, and you decide how often a new one turns up
- Keeps the last three months in one small file on your PC and never saves page titles. It goes online only to fetch new versions from GitHub, and you can turn that off

## Get it

**[Download the installer](https://github.com/sadiqali7140/side-eye/releases/latest/download/side-eye-setup.exe)** and open it. It installs for your account only, without an administrator, and keeps itself up to date. Windows may warn you the first time, because the file isn't signed. Remove it like any other app, in Windows Settings.

Rather not install anything? [side-eye.exe](https://github.com/sadiqali7140/side-eye/releases/latest/download/side-eye.exe) is the whole program. Put it in a folder of its own and open it.

To build it yourself, see [app/README.md](app/README.md).

## Good to know

- Chrome doesn't show which windows are Incognito, so those sites are recorded. Turn off Track websites to stop that
- Screen readers can't read the panel
- App names, site names and jokes are encrypted in the history file, and only your Windows account can open them. Times are not. Save a copy, in Settings, writes a readable spreadsheet: make one before you change PCs or reset Windows, or the history is lost

## Documents

- [Brief](docs/concepts_brief.md) and [spec](docs/designs/side-eye.md)
- [What's new](CHANGELOG.md)
- [How a new version gets released](docs/releasing.md)
- [Cece's lines](data/lines/README.md)
- [Chosen design](design/hallmark/side-eye/index.html) and its [notes](design/hallmark/notes.md)

## License

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

[MIT](LICENSE). Built with [Slint](https://slint.dev) under its Royalty-free license. Fonts are under the SIL Open Font License.
