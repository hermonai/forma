# Updates and privacy

FORMA tells you when a newer release is out. It never updates itself without asking, and
the check sends nothing about you or your designs.

## What you see

When a newer stable release exists, a small accent-coloured pill reading **Update to 0.14.0**
(the new version) appears in the title bar next to **Report a bug**. Nothing pops up by itself:
clicking the pill opens a small window with the new version, its release notes and three
choices. In a narrower window the pill shortens to **Update** so the document tabs keep their
room, then to its icon alone.

The release notes are written in English. When FORMA shows another language and the
release has notes in that language (a release file named `release-notes.<language>.md`, for
example `release-notes.de.md` or `release-notes.pt-BR.md`, then `release-notes.pt.md`), the
window shows those notes instead. The check downloads that file only when the release has it.
Otherwise the window shows the English notes, with a line saying that they are only available
in English.

- **Download** opens the file that fits your installation (see the table below) in your
  browser, or the release page when there isn't one.
- **Skip this version** hides the pill until an even newer release comes out.
- **Remind me later** hides it for three days.

FORMA checks every time it starts, so a release that came out since you last opened it shows
up straight away, and again once a day while it stays open.

**Preferences ▸ General ▸ Updates** has **Check for updates automatically** (on by default) and
**Check now**, which checks right away and shows the window even for a version you skipped.

**Help ▸ Check for updates** runs the same check, including from the macOS menu bar. The window
shows progress, offers the installation or download when a newer version exists, or says
**FORMA is up to date.** If the check fails, it shows the error instead. Manual checks work
even when automatic checks are turned off; builds that cannot check explain that in the window.

## Updating in one click

Where FORMA can replace itself safely, the window also has **Update now**:

| Installed as | Update now does |
|---|---|
| AppImage | Downloads the new AppImage next to the old one, verifies it, renames it over the old file and offers **Restart now**; a file named like a release (`forma-<version>-linux-<arch>.AppImage`) takes the new release's name, so tools such as Gearlever keep finding its update data, and any other name is kept |
| Windows installer (`.msi`) | **Install (closes FORMA)**: downloads and verifies the `.msi`, closes FORMA (asking about unsaved designs first) and starts the installer |
| Windows portable `.zip` or `.exe` | Downloads and verifies the package, swaps in the new `forma-studio.exe` (and `forma.exe`) and offers **Restart now**; the old file is removed at the next start |
| macOS | **Download and open**: downloads and verifies the `.dmg` and opens it; quit FORMA, then drag the new FORMA to Applications to replace the old copy (macOS won't replace an app that is running) |
| Flatpak, Snap, `.deb`, `.rpm`, `.tar.gz` | Nothing: your package manager updates these (the window shows the command), or you unpack the new archive |

Every download is verified before anything changes: its SHA-256 must match the release's
`SHA256SUMS.txt`, fetched over HTTPS from the same release, and, once the project signs its
releases, that list must carry a valid signature by FORMA's release key that names the
release (see [releasing](https://github.com/hermonai/forma/blob/main/docs/releasing.md#update-signing)).
A download that doesn't verify is deleted and the installed copy is left as it was; **Download**
still gets the package for a manual install. On macOS FORMA opens the disk image rather than
replacing the app itself: you drag the new app to Applications, as you did the first time. The
app and the disk image are signed with a Developer ID and notarized by Apple, so macOS opens the
new copy without a warning.

Update now needs write access to the installed file: an AppImage in a folder you can't write to
fails with a message, and **Download** is the way to update it.

### Programs that keep running after FORMA closes

Some FORMA programs don't belong to the window: the MCP server an AI app keeps running
(`forma-cli mcp`), a command-line run (`forma-cli run`, `exec`, ...) and, on macOS, the
Quick Look extensions Finder uses for design icons and previews. While one of them runs from the
installation, an updater can't replace it: FORMA's own, the ArtCraft Launcher, or a new app
dragged from the disk image.

So when you quit the last FORMA window:

- the Quick Look extensions are ended. They hold nothing, and macOS starts them again the next
  time Finder needs one;
- when an update is waiting (FORMA has found a newer version, including for a copy the
  ArtCraft Launcher manages, or one is ready to install), the MCP servers waiting for their next
  call are asked to stop, and each one stops only if it still has nothing to lose. AI apps start
  them again when they next need them. A program at work is never stopped without asking: an MCP
  server answering a call, or holding a design it hasn't saved or a render still running; a
  command-line run; or an MCP server serving over `--http`, which no AI app starts again. The
  window asks whether to **End them and quit** or **Leave them running**;
- without a known update, the MCP servers are left to the AI apps that use them.

Nothing is ended while another FORMA window is open, when the system shuts down, or for a
copy that its package manager or an AppImage updates. With **Check for updates automatically**
turned off, FORMA doesn't know of an update until you check, so only the Quick Look
extensions are ended. Before the update, the one-click update also closes these programs; one
at work is listed in the Update window, and **Close them and update** ends it.

### Windows: the installer fails with error 1603

Error 1603 is Windows Installer's general failure code, so it has several possible causes. One of
them is an AI app that uses FORMA over [MCP](https://github.com/hermonai/forma/blob/main/docs/mcp.md):
it keeps `forma.exe mcp` running, one for each open session. Windows Installer can't
overwrite a program that is running, so the update fails and the old version stays installed.

1. Save your designs, including any an AI app is working on without a FORMA window: ask it
   to save them. A headless MCP session loses its design when its process ends.
2. Quit every AI app that has FORMA's MCP server open.
3. Open Task Manager's **Details** tab and end any `forma.exe` that is still there. To
   find the `forma-studio.exe` processes it started, right-click a column heading, choose
   **Select columns**, turn on **Command line**, and end those whose command line has `--cli`.
4. Install the update: run **Update now** again from FORMA, or run the downloaded `.msi`.
5. Open the AI app again.

If it still fails, run the downloaded `.msi` from a terminal with a log, for example
`msiexec /i forma-windows-x64.msi /l*v install.log`, and attach `install.log` to a bug
report.

## Updating from 0.11 to 0.14

FORMA 0.11.0 to 0.14.0 only accept packages from the project's old GitHub address. Since
the repository moved to `github.com/hermonai/forma`, every release names the new address,
so these versions see that a newer release is out but find no package in it: **Update now** can't
install it, and **Download** opens the release page.

Download 0.15.0 or later once yourself, from the release page or the
[download links](https://github.com/hermonai/forma#make-a-bracket), and install it over the old
version as you first installed it. From 0.15.0 on, FORMA accepts either address, and
**Update now** works again. Package managers (Flatpak, Snap, WinGet, `.deb`, `.rpm`) aren't
affected.

## What is sent

One HTTPS request each time FORMA starts, and once a day while it stays open:

```text
GET https://api.github.com/repos/hermonai/forma/releases/latest
User-Agent: FORMA-update-check
Accept: application/vnd.github+json
X-GitHub-Api-Version: 2022-11-28
```

When FORMA shows a language other than English and the release has notes in that language,
the check also downloads that one notes file from the release's own
`github.com/hermonai/forma/releases/download/…` link, with the same User-Agent. The
name of that file shows GitHub which language the notes are in. **Update now** then downloads
`SHA256SUMS.txt` (and its signature) and the one package from the same kind of link, with the
same User-Agent. That's all: no version number, no machine or user identifier, no usage data, no cookies. GitHub
sees the request like any other visit to the API (your IP address, the time); see
[GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
FORMA compares the answer with its own version on your computer.

- Offline, or GitHub doesn't answer within 15 seconds: nothing is shown, and the check is tried
  again an hour later (or at the next start, whichever comes first).
- GitHub's rate limit for anonymous requests (60 an hour per address) is respected: when GitHub
  says to wait, FORMA waits that long, Check now and the check at start included.
- Update checks and downloads use environment proxies such as `HTTPS_PROXY` and `NO_PROXY` first.
  Windows also reads the HKCU system proxy, and macOS reads the system HTTP/HTTPS proxy; the proxy
  address is never logged. Linux users, and anyone using SOCKS or a PAC/WPAD script, should set
  the proxy in the environment.
- An administrator can set the hours between checks while FORMA stays open with the policy
  `UpdateCheckInterval`, 1 to 168 ([Managed deployment](managed-deployment.md)). The check at
  start stays. FORMA 0.54 or later.
- Turning off **Check for updates automatically** stops the checks; only **Check now** asks.
- Setting the environment variable `FORMA_UPDATE_CHECK=0` turns all checks off, for
  example on managed machines.
- On Windows an organization can turn the checks off, or keep them on, for everyone with a
  policy: see [Managing FORMA in an organization](managed-deployment.md).
- An organization can also point the checks, and the packages **Update now** downloads, at its
  own server with the policy `UpdateFeedUrl` (FORMA 0.54 or later): an https address that
  answers in the shape of GitHub's `releases/latest` (the minimal JSON is in
  [Your own update feed](managed-deployment.md#your-own-update-feed)). Then the request above
  goes to that address instead of GitHub, with the same `User-Agent`. Packages are still
  verified against the `SHA256SUMS.txt` of the same answer. When the feed fails, that check fails
  (the log says so) and tries again at the next check; GitHub is never asked.

Plugins that name a GitHub repository are checked on their own timer, at start and once a day: one
request for each such plugin, 20 at most, asking GitHub for that repository's latest release
(see [Plugins](https://github.com/hermonai/forma/blob/main/docs/plugins.md)). The policy
`UpdateCheckInterval` does not change it: with 168 the app's checks are weekly and the plugin
checks stay daily. The switches above turn these checks off too. The browser app and the Mac App
Store build skip them; builds you compile yourself and the Flatpak can still run them.

For FORMA itself, builds you compile yourself, the Flatpak and the browser app never check,
and Preferences shows no check controls for them. The browser app updates itself: reload the page to get the latest
version. When the network is unavailable, or the update can't finish downloading in time, the
saved version opens instead, and the download continues for the next reload.

## Managed by a launcher

When a launcher such as the ArtCraft Launcher installed FORMA, it also updates it. FORMA
notices this in two ways:

- the environment variable `FORMA_MANAGED_BY` is set; its value is the launcher's name, for
  example `ArtCraft Launcher`, and
- the ArtCraft Launcher's `installed.json` (in its per-user data folder, read-only) lists this
  FORMA: its recorded path is this executable, this AppImage or `.app`, or the folder this
  executable was unpacked into.

FORMA then still checks for a newer release, and the pill and **Check now** work as before, but
the window says **Update available: update FORMA in ArtCraft Launcher** and offers only
**Skip this version** and **Remind me later**. There is no **Update now**, **Download** or
AppImage replacement, so the launcher's record of what is installed stays right. Without the
variable or a record, nothing changes. Setting `FORMA_UPDATE_CHECK=0` still turns the checks
off.

## Which file Download gets

Releases attach the main packages under fixed names (see [releasing](https://github.com/hermonai/forma/blob/main/docs/releasing.md)),
and FORMA picks the one matching how it was installed:

| Installed as | Detected by | Download | How to update |
|---|---|---|---|
| AppImage | `APPIMAGE` is set | `forma-linux-<arch>.AppImage` | Replace the old AppImage with the new one |
| Flatpak | `FLATPAK_ID` is set | doesn't check (see below) | `flatpak update ai.hermon.forma` |
| Snap from the Snap Store | `SNAP` is set | release page | `sudo snap refresh forma` (snapd also refreshes by itself) |
| Snap from a downloaded file | `SNAP_REVISION` starts with `x` | `forma-linux-<arch>.snap` | `sudo snap install --dangerous ./forma-linux-<arch>.snap` |
| `.deb` from the [apt repository](getting-started.md#linux-apt-repository) | under `/usr`, dpkg knows `forma`, and `/etc/apt/sources.list.d/forma.list` (or `forma.sources`) exists | release page | `sudo apt update && sudo apt upgrade` |
| `.deb` | under `/usr`, dpkg knows `forma` | `forma-linux-<arch>.deb` | `sudo apt install ./forma-linux-<arch>.deb` |
| `.rpm` | under `/usr`, an rpm database exists | `forma-linux-<arch>.rpm` | `sudo dnf install ./forma-linux-<arch>.rpm` |
| `.tar.gz` | anywhere else on Linux | `forma-<version>-linux-<arch>.tar.gz` | Unpack over the old copy |
| Windows installer | under Program Files, or in the folder the installer recorded (an install just for you is updated just for you, with no administrator) | `forma-windows-<arch>.msi` | Run the installer |
| Windows portable | `forma.exe` beside it | `forma-windows-<arch>-portable.zip` | Unzip over the old copy |
| Windows `.exe` | anywhere else on Windows | `forma-windows-<arch>-portable.zip` (its `forma-studio.exe`; `FORMA-<version>-windows-x64.exe` for releases without the zip) | Replace the old `.exe` with the zip's `forma-studio.exe` |
| macOS | inside `FORMA.app` | `forma-macos-<arch>.dmg` | Quit FORMA, then drag the new app to Applications |

On macOS, FORMA 0.56 and older update from `forma-macos-universal.dmg`, which runs on
both kinds of Mac. Releases still publish it beside the two new disk images for now, so those
versions keep updating in one click.

Releases from 0.58.0 on no longer attach the raw `FORMA-<version>-windows-x64.exe`. A
standalone `.exe` of FORMA 0.53 or older looks only for that file, so its Download button
opens the release page: download the `.msi` or the portable zip once by hand, and later versions
update themselves.

The window shows the command for Snap, `.deb` and `.rpm` installations, with a Copy button.
With FORMA's [apt repository](getting-started.md#linux-apt-repository) added, a `.deb`
installation also updates with `sudo apt update && sudo apt upgrade`. The
Flatpak has no network permission and Flatpak itself (or your software center) offers its
updates, so it never checks. Release builds compare versions as [semver](https://semver.org): a nightly build counts
as the release it was built after, so it's offered only a newer stable release, and release
candidates are offered their final release.
