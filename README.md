# Side-eye

A tiny Windows 11 app that records where your screen time goes, and has Cece comment on it.

> 61 visits to Slack. Nobody's that interesting. I'd know.

![Side-eye in night mode](app/shots/side-eye-night.png)

- Lives as an eye by the clock. Hover for a card, click for Today, Week, Month and Settings
- Over 600 jokes at three levels: Behaved, Flirty and Feral
- Keeps everything in one file on your PC and never saves page titles. It goes online only to fetch new versions from GitHub, and you can turn that off

## Get it

Download [side-eye.exe](https://github.com/sadiqali7140/side-eye/releases/latest/download/side-eye.exe), put it in a folder of its own and open it. It keeps itself up to date. Windows may warn you the first time, because the file isn't signed.

To build it yourself, see [app/README.md](app/README.md).

## Good to know

- Chrome doesn't show which windows are Incognito, so those sites are recorded. Turn off Track websites to stop that
- Screen readers can't read the panel
- App names, site names and jokes are encrypted in the history file, and only your Windows account can open them. Times are not. Save a copy, in Settings, writes a readable spreadsheet: make one before you change PCs or reset Windows, or the history is lost

## Documents

- [Brief](docs/concepts_brief.md) and [spec](docs/designs/side-eye.md)
- [How a new version gets released](docs/releasing.md)
- [Cece's lines](data/lines/README.md)
- [Chosen design](design/hallmark/side-eye/index.html) and its [notes](design/hallmark/notes.md)

## License

[![Made with Slint](https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-light.svg)](https://slint.dev)

[MIT](LICENSE). Built with [Slint](https://slint.dev) under its Royalty-free license. Fonts are under the SIL Open Font License.
