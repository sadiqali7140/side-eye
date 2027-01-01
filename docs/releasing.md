# Releasing Side-eye

All work happens on `develop`. `main` only holds what has been released.

1. Work on `develop`, or on a branch that goes back into it.
2. When it's stable, raise the version, say what's new in [`CHANGELOG.md`](../CHANGELOG.md), and open a pull request from `develop` to `main`.
3. Once the tests pass, merge it with a merge commit. That releases it.

GitHub refuses direct pushes, force pushes and deletion on `main`, and a merge whose tests haven't passed. Keep `develop` after merging.

## Saying what's new

Every version needs its own heading in `CHANGELOG.md`, such as `## 1.4.1`. That text becomes the release's notes on GitHub, and the tests fail without it. Write for the people who use Side-eye: what they'll notice, under **New**, **Better** or **Fixed**.

## Raising the version

Raise `version` in [`app/Cargo.toml`](../app/Cargo.toml), and run any `cargo` command in `app/` so `Cargo.lock` follows. The [pipeline](../.github/workflows/pipeline.yml) does the rest.

| Change | Raise | Example |
|---|---|---|
| Fixes, new jokes | Last number | 1.1.0 to 1.1.1 |
| Something new | Middle number | 1.1.1 to 1.2.0 |
| A big change to what Side-eye is | First number | 1.2.0 to 2.0.0 |
| A trial that nobody should get by itself | Add a suffix | 1.2.0-beta.1 |

A merge into `main` with the same version only runs the tests.

If a version changes the data file, older ones can't open it afterwards, so there is no going back from it. 1.2.0 did that.

## What the pipeline does

1. Runs the tests, and checks the jokes.
2. Installs an old copy and lets it update. Also gives it a version that can't start, and checks that the old one comes back.
3. Installs it with the [installer](../app/installer/side-eye.iss) and removes it again.
4. If the version is new, builds `side-eye.exe`, puts it in `side-eye-setup.exe`, and publishes both with `latest.txt`, which holds its version and SHA-256.

If any step fails, nothing is released. A release is never changed afterwards: to fix a bad one, release a higher version.

## What an installed copy does

* Looks at `latest.txt` a minute after it starts, then every 6 hours. After a failure, it waits an hour.
* Downloads a newer version next to itself, compares the SHA-256, and runs it once to ask its version.
* Swaps the two when nothing of Side-eye is open and the PC has been untouched for a minute. Recording stops for a moment.
* Watches the new version for 15 seconds. If it stops with an error, the old one returns and that version is never tried again.

**Check now** in Settings looks straight away, and becomes **Update now** when there is something to start. So does the menu on the eye, with **Update to** and the version. Both switch at once. To stop it looking by itself, turn off **Update by itself**. Copies built by hand never update.

## What it relies on

Anyone who can merge into `main` can put a program on every PC that runs Side-eye, so the GitHub account needs two-factor sign-in. The SHA-256 catches damaged downloads, not a stolen account. The program isn't signed with a Windows certificate, so Windows may warn the first time someone opens a download.
