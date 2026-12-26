# FramePlayerX user guide

FramePlayerX plays flat, 180°, 360° and fisheye videos, in 2D or 3D, on the
Steam Frame. Your videos can be on the headset, a microSD card, a USB drive,
your network or a media server. It runs standalone on the headset, or
[on a PC](#on-a-pc) through SteamVR.

- **Set up**: [Install](#install), [Updating](#updating),
  [Uninstall](#uninstall)
- **Find your videos**: [Sources](#sources),
  [Browsing and history](#browsing-and-history),
  [Up next and playlists](#up-next-and-playlists)
- **Watch**: [Controls](#controls), [Video formats](#video-formats),
  [Adjusting a video](#adjusting-a-video),
  [Audio and subtitles](#audio-and-subtitles),
  [Passthrough videos](#passthrough-videos)
- **Smooth playback**: [Display](#display),
  [Hardware decoding](#hardware-decoding),
  [Server transcoding](#server-transcoding)
- **More**: [On a PC](#on-a-pc), [Haptics](#haptics),
  [Remote control](#remote-control), [Casting](#casting),
  [Language](#language), [Troubleshooting](#troubleshooting)

## Install

FramePlayerX runs standalone on the headset, or on your PC through SteamVR. You
can install both.

| Runs on | Way to install it | What you need |
|---|---|---|
| Headset | [On the headset](#on-the-headset) | Only the headset, in Desktop Mode |
| Headset | [With Frame Control](#with-frame-control) | A PC with Frame Control, and Developer Mode on the headset |
| Headset | [From a PC's terminal](#from-a-pcs-terminal) | A PC with a terminal, and Developer Mode on the headset |
| Headset | [By hand](#by-hand) | The release's zip file |
| PC | [Windows PC](#windows-pc) | SteamVR, and Windows 10 or 11 |
| PC | [Linux PC](#linux-pc) | SteamVR, and a 64-bit Linux |
| PC | [PC without installing](#pc-without-installing) | SteamVR, and the release's zip file |

Afterwards, start FramePlayerX from your Steam library on the headset, or from
the Start or app menu on a PC. The videos on the headset or PC are under **On
this device**; for others, [add a source](#sources).

### On the headset

1. In Desktop Mode, open this page in the headset's browser and press the
   button to download the installer:

   <a href="https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/Install-FramePlayerX.desktop"><img src="../assets/install-button.svg" alt="Install in Desktop Mode" width="240" /></a>

2. Open `Install-FramePlayerX.desktop` from your Downloads folder, and
   confirm that you trust it.

A terminal window opens and installs the latest stable release. It checks the
download, adds FramePlayerX to your Steam library, and removes other copies of
the app. Your settings and watch history stay.

The installer may ask to close Steam. FramePlayerX then shows up once you
return to Gaming Mode, which the installer offers to do. To reinstall, run the
same file again.

**Without downloading a file:** open Konsole, paste this (right-click ›
Paste) and press Enter:

```
curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash
```

For the newest release, betas included, paste this instead:

```
curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash -s -- --beta
```

### With Frame Control

[Frame Control](https://github.com/saphid/frame-control) is an app for your
PC. The headset needs **Developer Mode** on (Steam Settings › System ›
Developer Mode) and to be paired with your PC once, in Frame Control.

With Frame Control running, paste this into the address bar of your PC's
browser:

```
frame-control://install?manifest=https%3A%2F%2Fgithub.com%2Ffrankyfife%2Fframeplayerx_ff%2Freleases%2Flatest%2Fdownload%2Fframeplayerx.json
```

Frame Control installs the latest release into `~/devkit-game/FramePlayerX`,
adds it to your Steam library and lists it under its **Sideloaded titles**.

### From a PC's terminal

1. Turn on **Developer Mode** on the headset (Steam Settings › System ›
   Developer Mode).
2. Download `frameplayerx-install` for your PC from the
   [latest release](https://github.com/frankyfife/frameplayerx_ff/releases/latest).
3. On the headset, open Steam Settings › Developer › Pair new host and keep it
   showing.
4. In a terminal on your PC, pair once with the headset's IP address, then
   install:

   ```
   frameplayerx-install pair 192.168.0.68
   frameplayerx-install
   ```

A PC already paired by Frame Control or Valve's SteamOS Devkit Client needs no
pairing.

| Command | What it does |
|---|---|
| `frameplayerx-install --channel beta` | Installs the newest release, betas included |
| `frameplayerx-install --zip FILE` | Installs a release zip you downloaded |
| `frameplayerx-install status` | Shows what is installed on the headset |
| `frameplayerx-install uninstall` | Removes the app (see [Uninstall](#uninstall)) |

Add `--restart-steam` to an install or uninstall to update the Steam library
right away. The app goes into `~/frameplayerx`, and the version before is kept
as `~/frameplayerx.old`.

### By hand

Copy the release's zip to the headset, unzip it into your home folder, and add
`~/frameplayerx/frameplayerx.sh` to Steam as a non-Steam game.

### Windows PC

1. Download
   [`FramePlayerX-Setup.exe`](https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/FramePlayerX-Setup.exe)
   and run it. If Windows says that it protected your PC, press **More info**,
   then **Run anyway**.
2. Start FramePlayerX from the Start menu, and connect the headset to the PC with
   Steam Link.

The player starts SteamVR if it isn't running, and waits until the headset is
connected. [On a PC](#on-a-pc) has the rest.

### Linux PC

1. Check your [graphics driver](#graphics-drivers-on-linux).
2. Run this in a terminal. It installs FramePlayerX in your home folder, under
   `.local/opt`, and adds it to the app menu:

   ```
   curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash
   ```

3. Start FramePlayerX from the app menu, and connect the headset to the PC with
   Steam Link.

The player starts SteamVR if it isn't running, and waits until the headset is
connected. [On a PC](#on-a-pc) has the rest.

### PC without installing

Download the `-windows.zip` or `-linux.zip` file from the
[latest release](https://github.com/frankyfife/frameplayerx_ff/releases/latest)
and unzip it. Put the `frameplayerx` folder where it can stay, but not in Program
Files, where the app can't update itself, nor in `%LOCALAPPDATA%` or
`~/.local/share`, which have a `frameplayerx` folder for your library.

Then run `frameplayerx.exe` or `./frameplayerx.sh` in it. To open a video
straight away, drop it on `frameplayerx.exe`, or add its path or address after
`./frameplayerx.sh`.

## Updating

FramePlayerX looks for a new version each time it starts, but never installs
one by itself.

1. Open **Settings › Updates**. A new version is listed there with what
   changed.
2. Press **Download and install**, then **Restart now**.

The new version then shows **What's new**: everything that changed since the
version you had.

- **Check now** looks again without restarting.
- **Check for updates at start**, turned off, leaves checking to you.
- **Stable** gets finished releases only. **Beta** also gets test versions
  before they are released.

Installing again, in any of the ways above, updates the app too.

### More than one copy

You may end up with two copies, say one from Frame Control and one from the
website. They share the same sources, settings, watch history and downloads.

- Starting an older copy by mistake loses nothing. If it can't open a library
  that a newer version saved, it says so and offers the update.
- Only one copy runs at a time. If you start a second, the open one stays and
  tells you so. Close it first to use the other.

Versions before 0.25 don't do any of this.

## Uninstall

Uninstalling removes the app, its entry in the Steam library and its artwork.
You choose whether your settings, source passwords, watch history, downloads
and thumbnails go too. If you keep them, a later install picks up where you
left off. Your own videos are never touched.

### Uninstall on the headset

1. In Desktop Mode, open this page in the headset's browser and press the
   button to download the uninstaller:

   <a href="https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/Uninstall-FramePlayerX.desktop"><img src="../assets/uninstall-button.svg" alt="Uninstall in Desktop Mode" width="240" /></a>

2. Open `Uninstall-FramePlayerX.desktop` from your Downloads folder, and
   confirm that you trust it.
3. In the terminal window that opens, confirm, and choose whether to delete
   your settings and watch history too.

Or paste this into Konsole. With `--remove --purge` at the end instead, it
deletes your settings and watch history without asking:

```
curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash -s -- --remove
```

### Uninstall from a PC

With the headset still paired and Developer Mode on:

```
frameplayerx-install uninstall                  # keeps your settings and watch history
frameplayerx-install uninstall --purge          # deletes them too
```

If you installed with Frame Control, remove the app there instead, under
**Sideloaded titles**. The other ways don't find that copy.

### Uninstall by hand

Delete the `frameplayerx` and `frameplayerx.old` folders in your home folder,
and remove FramePlayerX from the Steam library.

### Uninstall the PC version

- **On Windows:** remove FramePlayerX under **Settings › Apps › Installed apps**.
- **On Linux:** run
  `curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash -s -- --remove`.
- **Without having installed it:** delete the `frameplayerx` and
  `frameplayerx.old` folders where you put them.

The first two ask whether to delete your settings, watch history and downloads
too.

### Delete your settings and history

If you kept them, or removed the app by hand, they are in these folders:

| Folder | What's in it |
|---|---|
| `~/.config/frameplayerx` | Settings, your sources and their passwords |
| `~/.local/share/frameplayerx` | Watch history, ratings, adjustments, downloads, the log, and any haptic scripts you put in its `Interactive` folder |
| `~/.cache/frameplayerx` | Thumbnails, and pictures from your servers |

To delete all three, run this in Konsole on the headset:

```
rm -rf ~/.config/frameplayerx ~/.local/share/frameplayerx ~/.cache/frameplayerx
```

If you paired a PC with `frameplayerx-install pair` and nothing else uses that
pairing, you can also delete `id_rsa_frame_devkit` and
`id_rsa_frame_devkit.pub` from `~/.ssh` on the PC, and the `Host frame` entry
in `~/.ssh/config`.

## Sources

A source is where videos come from: a folder on the headset, a share or server
on your network, or a media server. Add one under **Sources › Add source**,
then open it from Home.

| Source | Videos from | Watch state kept |
|---|---|---|
| [On this device](#on-this-device) | Any folder on the headset, a microSD card or a USB drive | On the headset |
| [Libraries](#libraries) | A folder of yours, with thumbnails, filters and sorting | On the headset |
| [SMB shares](#smb-shares) | Windows shares, Samba and most NAS | On the headset |
| [NFS shares](#nfs-shares) | NFS exports on Linux servers and NAS | On the headset |
| [SFTP servers](#sftp-servers) | Any computer you can sign in to with SSH | On the headset |
| [WebDAV servers](#webdav-servers) | Nextcloud, NAS and other WebDAV servers | On the headset |
| [Web folders](#web-folders) | A web server's folder listing | On the headset |
| [OneDrive](#onedrive) | Your Microsoft OneDrive, signed in with a code on your phone or computer | On the headset |
| [iCloud Drive](#icloud-drive) | Through a PC or NAS running rclone, as a WebDAV source | On the headset |
| [DLNA servers](#dlna-servers) | Serviio, and Plex, Jellyfin or Emby with DLNA on | On the headset |
| [Jellyfin and Emby](#jellyfin-and-emby) | Jellyfin and Emby media servers | On the server |
| [Plex](#plex) | Plex Media Server | On the server |
| [DeoVR feeds and HereSphere APIs](#deovr-feeds-and-heresphere-apis) | Any server with a DeoVR feed or HereSphere API | HereSphere: on the server. DeoVR: on the headset |

**Watch state** is how far you watched, what you have watched and your
favorites. Ratings stay on the headset, except on a HereSphere API that takes
them.

### On this device

Your home folder on the headset, and each microSD card or USB drive you
insert. It's always there, with nothing to add.

You browse folders and files. Search the folder you are in, order it by name,
date or size, and see on each picture how far you watched.
[**Queue all**](#playing-a-folder) plays the folder's videos one after another.

A card or drive shows up here as soon as you insert it. To see its videos with
thumbnails, filters and sorting, make a [library](#libraries) of it.

#### Copying videos from a Windows PC or Mac

Format the card as **exFAT** on the computer (on Windows: right-click the card
› Format › exFAT), copy your videos onto it and put it in the headset.

- **Don't format the card from Steam**, even if Steam says it needs it. That
  erases the card, and Windows and macOS can't read it afterwards.
  FramePlayerX finds the videos without it.
- exFAT suits 8K files. FAT32 can't hold a file over 4 GB.
- NTFS and FAT32 cards and USB drives work too, and so does a card Steam
  formatted for games.
- Large 8K files play best from a fast card (A2/V30 or better).

SteamOS itself only opens cards formatted by Steam (ext4), and no USB drives.
FramePlayerX opens the others while it runs, under `/run/media/steamos/`.

### Libraries

A library is a folder of videos with its own place on Home. Make one for each
kind of video, say Movies in `~/Videos/Movies` and Gaming clips on the card.

- **Add it:** Sources › Add source › **Library**, then pick the folder. Your
  Videos, Downloads and Movies folders and each inserted card are offered.
  One library can't be inside another.
- **Videos** shows every video in the folder, with thumbnails, search, format
  filters and sorting (newest, title, length, rating, shuffle).
- **Folders** shows the folder as folders.

A library looks for new, moved and removed videos when FramePlayerX starts,
when its card is inserted, when you open it and when you press **Scan now**.
Thumbnails are made in the background and wait while a video plays.

The pencil next to a library, under **Sources**, renames it or moves it to
another folder. **Rebuild thumbnails** and **Retry**, for videos that couldn't
be read, are there too.

**Libraries on a card.** While the card is out, its videos stay listed with
your ratings, resume points and adjustments, and play again once it's back.
Two cards never get mixed up, even with the same name and folders.
Reformatting a card makes it a new one: edit the library and pick its folder
again.

**Libraries on your network.** An SMB, NFS or SFTP source, a WebDAV server and
a web folder can be a library too: turn on **Library** when you add or edit it.
It then opens on **Videos**, with **Folders** beside it.

- It's scanned when you open it and when you press **Scan now**, not when
  FramePlayerX starts.
- Part of every video is read for its length, format and thumbnail, which can
  take a while. Videos on the headset and its cards come first.
- While the server is off, the videos found before stay listed.
- Turning **Library** off again leaves its folders as they were, with their
  thumbnails and how far you watched.

### SMB shares

Windows shares, Samba and most NAS, browsed as folders and files like
[on this device](#on-this-device), or as a [library](#libraries) too.

- **Add it:** Sources › Add source › **SMB**. Fill in **User name** and
  **Password** if the share asks for them.

| Address | Opens |
|---|---|
| `smb://nas/` | The whole server, with every share your login may open |
| `smb://nas/videos` | One share, or a folder in it |

### NFS shares

NFS exports on Linux servers and NAS (NFSv3 over TCP), browsed as folders and
files like [on this device](#on-this-device), or as a [library](#libraries)
too.

- **Add it:** Sources › Add source › **NFS**. Files are read as the **User
  ID** and **Group ID** you set, or this device's when blank.

| Address | Opens |
|---|---|
| `nfs://nas` | The whole server, with all its exports |
| `nfs://nas/volume1/videos` or `nas:/volume1/videos` | One export, or a folder in it |
| `nfs://nas/` (with the slash) | The server's export `/`, if it has one |

**If access is refused:** many Linux servers only answer programs with system
rights, unless the export has the `insecure` option. Add it in `/etc/exports`,
for example `/srv/videos 192.168.1.0/24(ro,insecure)`. On a Synology, turn on
*Allow connections from non-privileged ports*.

### SFTP servers

Any computer you can sign in to with SSH: Linux, macOS and many NAS. You
browse folders and files like [on this device](#on-this-device), or make it a
[library](#libraries) too. Hidden files and folders, whose names start with a
dot, aren't listed.

- **Add it:** Sources › Add source › **SFTP**. Give a **User name**, and a
  **Password**, a **Key file** or both. The key is tried first.

| Address | Opens |
|---|---|
| `sftp://pc.local/` | Your home folder on the server |
| `sftp://pc.local/~/Videos` | A folder in your home folder |
| `sftp://pc.local/srv/media` | Any other folder, from the top of the server's disk |
| `sftp://pc.local:2222/` | The same, on another port than 22 |

**Key files.** Copy your private key, from OpenSSH (`id_ed25519`, `id_rsa`) or
PuTTY (`.ppk`), to `~/.ssh` or `~/Downloads` on the headset. It's then listed
under the field. If the key has a passphrase, a **Key passphrase** row
appears: enter the key's own passphrase, not your account password.

**If the server's key changed.** FramePlayerX remembers each server's identity
key, and doesn't sign in when a server answers with another one. If you
reinstalled the server or gave it new keys, press **Trust new key** on the
source's page. If you did neither, another machine may be answering in its
place. To compare the fingerprint shown, run this on the server; one of its
lines should match:

```sh
for key in /etc/ssh/ssh_host_*_key.pub; do ssh-keygen -lf "$key"; done
```

### WebDAV servers

Nextcloud, NAS and other WebDAV servers, browsed as folders and files like
[on this device](#on-this-device), or as a [library](#libraries) too.

- **Add it:** Sources › Add source › **WebDAV**, with the address of the
  folder to open, such as `https://nas.local/dav/videos/`. Fill in **User
  name** and **Password** if the server asks for them.
- **Accept self-signed certificates** is for an HTTPS server on your own
  network that made its certificate itself.

### Web folders

The page a web server shows for a folder of files, browsed like
[on this device](#on-this-device), or as a [library](#libraries) too.

- **Add it:** Sources › Add source › **HTTP**, with the folder's address, such
  as `http://192.168.1.10:8080/videos/`.

### OneDrive

Under **Sources › Add source › OneDrive**, press **Get pairing code**, then
visit [microsoft.com/devicelogin](https://microsoft.com/devicelogin) on your
phone or computer, enter the code shown in FramePlayerX and sign in to your
Microsoft account. The headset waits for that, shows who signed in, and
**Save** adds the source. Nothing you type in the headset is a password: it
only ever sees the code and the tokens Microsoft gives it, which only read
your files and renew themselves. They are kept with your other sources'
logins (readable only by you); if Microsoft stops accepting them (a changed
password, access taken back under account.microsoft.com), edit the source
and sign in again.

Folders list as they do in OneDrive. Videos stream straight from Microsoft's
servers with the same read-ahead buffer as every network source; the links
Microsoft gives for a file last about an hour, so a long video quietly gets
a new one while it plays. **Parallel downloads** often helps OneDrive.
Subtitles and haptic scripts next to a video are found as in any folder.

The sign-in goes through an app registered with Microsoft. A build made
without one asks for its **App (client) ID**. To make one, free, with any
Microsoft account:

1. Open [portal.azure.com](https://portal.azure.com) › **App registrations**
   › **New registration**. Any name; under **Supported account types**
   choose **Personal Microsoft accounts only**; no redirect URI. Register.
2. On the app's **Authentication** page, set **Allow public client flows**
   to **Yes** and save.
3. On **API permissions**, **Add a permission** › **Microsoft Graph** ›
   **Delegated permissions**: tick **Files.Read** and **offline_access**.
4. Copy the **Application (client) ID** from **Overview** into
   FramePlayerX's field (once per source), or build it in with
   `FRAMEPLAYERX_ONEDRIVE_CLIENT_ID=<id>` set when compiling, so the field
   goes away.

Work or school accounts need an app registered for them (**Accounts in any
organizational directory and personal Microsoft accounts**) and the source's
`tenant` set to `common` in `sources.json`; their admin may have to allow it.

### iCloud Drive

Apple has no way for other apps to read iCloud Drive, so the headset can't
sign in to it itself. [rclone](https://rclone.org) can, on a PC, Mac or NAS
that stays on: set up its [iCloud Drive remote](https://rclone.org/iclouddrive/)
(**Advanced Data Protection** has to be off for it), then serve it as WebDAV:

```bash
rclone serve webdav icloud: --addr :8080 --user frame --pass <a password> --vfs-cache-mode full
```

Add it under **Sources › Add source › WebDAV** as `http://<that machine>:8080/`
with that user and password. The same works for Google Drive, Dropbox and
other clouds rclone knows.

### DLNA servers

Media servers on your network that speak DLNA: Serviio, and Plex, Jellyfin or
Emby with DLNA turned on. You browse the server's folders and files like
[on this device](#on-this-device).

- **Add it:** Sources › Add source › **DLNA** › **Search the network**, then
  pick the server.

### Jellyfin and Emby

- **Add it:** Sources › Add source › **Jellyfin/Emby**, with the server's
  address, such as `http://192.168.1.10:8096`. Sign in with your user name and
  password.
- **Quick Connect** (Jellyfin only) signs in without a password: press **Get
  pairing code**, then enter the 6-digit code under Quick Connect in your
  Jellyfin app on another device.

What its pages show is under
[Browsing a media server](#browsing-a-media-server).

### Plex

- **Add it:** Sources › Add source › **Plex** › **Get pairing code**. Visit
  [plex.tv/link](https://plex.tv/link) on your phone or computer and enter the
  code. Back in the headset, choose your server, wait for its connection test
  and press **Save**.
- **Access token** is for signing in with a server address, such as
  `http://192.168.1.10:32400`, and a token you already have. It can't be
  renewed automatically.

What its pages show is under
[Browsing a media server](#browsing-a-media-server). Plex Home profiles, live
TV, music, photos, the cloud Watchlist and casting aren't supported.

If a Plex source stops signing in, link it again. That makes a new source: the
old one and its history stay apart.

#### Reaching a Plex server

**Connection** says how FramePlayerX may reach the server. You can change it
later by editing the source.

| Connection | What it uses |
|---|---|
| **Local only** (the default) | The server's addresses on your network |
| **Direct connections** | Those first, then its addresses on the internet |
| **Direct + Relay** | Those first, then Plex Relay if they fail |

- **Remote playback needs a subscription.** Playing on your own network is
  free. From elsewhere, Plex asks for **Plex Pass** (yours or the server
  owner's) or your own **Remote Watch Pass**. Plex may count another subnet or
  VLAN as remote.
- **Direct connections need HTTPS.** If Plex lists only plain HTTP for your
  server, set its **Secure connections** to Preferred or Required. The server
  also has to be reachable from outside, through port forwarding, a VPN or a
  reverse proxy.
- **Relay is slow.** It needs no open port, but is limited to 2 Mbit/s, so
  Automatic asks the server to transcode larger videos. It has to be turned on
  at the server too.
- **Some routers block Plex's `plex.direct` addresses.** FramePlayerX then
  tries the server's IP address instead, with the same security checks.

Plex explains more under
[Relay](https://support.plex.tv/articles/216766168-accessing-a-server-through-relay/),
[remote playback](https://support.plex.tv/articles/requirements-for-remote-playback-of-personal-media/)
and
[secure connections](https://support.plex.tv/articles/206225077-how-to-use-secure-server-connections/).

### Browsing a media server

Jellyfin, Emby and Plex work the same way here. The server's page has your
libraries, *Continue watching* and the latest additions, and on Jellyfin and
Emby *Next up*.

**Search** looks through the whole server by title. A *People* row has the
people whose names match: press one to see what they are in. Jellyfin and Emby
also show what carries a matching tag. Episodes are found through their show.

**Sort and filter** a library with the buttons above it:

| Filter | Jellyfin | Emby | Plex |
|---|---|---|---|
| Unwatched, in progress | Yes | Yes | Yes |
| Genre, studio, decade, age rating, resolution | Yes | Yes | Yes |
| Favorites, tags | Yes | Yes | No |
| Audio and subtitle language | Yes | Films only | Films only |
| Video type | 3D, DVD, Blu-ray, ISO | 3D, and HDR for films | HDR for films |

3D and Blu-ray together find the 3D Blu-rays on Jellyfin. An older server may
not have every filter.

**Playlists** holds the playlists made on the server. Opening a video plays the
playlist on from there. FramePlayerX doesn't change them.

**Folders** shows the server's own folders. Turn on **Browse by folder** where
you edit the source to get it.

**Shows** open by season and episode, with their extras after the episodes. An
episode is followed by [the next one](#series), and
[skip buttons](#skipping-intros-recaps-and-credits) show where the server
marks the intro and credits.

**A video's details** have its story, cast, genres and tags, and its extras:
trailers, featurettes, deleted scenes and the like. When the server keeps more
than one version, such as 4K and 1080p or a director's cut, a *Version* row
picks one until the app closes. *Automatic* takes the tallest. Each version
keeps its own format and adjustments.

**Watch state** is kept on the server, so you can carry on from another
device:

- The server hears when a video starts, pauses, jumps and stops, and how far
  it is. It marks the video watched when you stop near the end.
- Videos start at the server's resume point, also from Watch history or Home.
- ✓ *Watched* on a video's page changes the mark on the server, and on
  Jellyfin and Emby so does ♡.

A server can also [transcode](#server-transcoding) a video while you watch.

### DeoVR feeds and HereSphere APIs

Any server with a DeoVR feed or HereSphere API.

- **Add it:** Sources › Add source › **DeoVR** or **HereSphere**, with the
  address of the feed, such as `http://192.168.1.10:9999/deovr`, or of the
  API, such as `http://192.168.1.10:9999/heresphere`. Fill in your login if
  the server asks for one.

**Browsing.** The server's groups of scenes are along the top, over a grid.
Search titles, studios, performers and tags, sort by title, date, rating or
length, or shuffle. **Filters** has studio, people, tags, length, format and
rating, and *Favorites* is beside it. Point at a scene for a moment to see its
preview clip, if the server has one.

**A scene's details**, under ⋯, have its description, performers, tags and
chapters. When the server keeps more than one file, such as 8K and 4K, a
*Version* row picks one until the app closes. *Automatic* takes the tallest.

**What a HereSphere API adds:**

- It can say that a video's eyes are swapped, that it has
  [its own mask](#videos-with-their-own-mask-_alpha), or that it was filmed
  against a green or blue screen. The video then starts that way, unless you
  saved something else for it.
- It can say how far apart the camera's lenses were, so that
  [Comfort focus](#comfort-focus) gets distances right.
- If the server takes them, it keeps your resume points, play counts,
  favorites and ratings.

A DeoVR feed takes none of these, so they stay on the headset.

The server may also offer heights it [transcodes](#server-transcoding) to.

### Editing and removing a source

The pencil next to a source under **Sources** opens its details: its name,
address, user name, password and PIN.

- **If a server moves**, edit its address here instead of adding it again.
  Your history, resume points, playlists and adjustments then stay with it.
  A feed's videos may not follow, as a feed gives each video a full address of
  its own.
- **Remove source** forgets all its videos, history and downloads. Press it
  again within 4 seconds to confirm.
- **If a server refuses your password**, FramePlayerX stops trying, as servers
  lock an account after a few wrong ones. Correct it here, or open the source
  to try again.

**Parallel downloads**, on every server and network share, reads several parts
of a video at once. That keeps very detailed videos from stopping to load, as
one connection gets only part of the Wi-Fi's speed. It's on to begin with. Some
servers, such as one on the internet, can be slower with it: turn it off for a
source whose videos play worse.

### Locking a source with a PIN

To keep a source private when someone else uses the headset, press the padlock
next to it under **Sources**, or on its tile on Home, and choose a PIN of 4 to
8 digits.

While it's locked, the source is left off Home, and its videos out of the
watch history, search, Downloads and the phone remote. **Unlock** opens it
until FramePlayerX restarts, or until you press the padlock again. To change
or remove the PIN, edit the source.

- A PIN keeps guests out. It doesn't encrypt anything: the files stay as they
  are.
- It locks that one source. If another source shows the same videos, lock it
  too.

## Browsing and history

### Home

Home opens on what you were watching: a banner to resume the last video, then
*Continue watching*, *Favorites* and a row of your sources. Each source opens
under the **Sources** tab.

The title at the top is the way back: **Sources**, the source's name and each
folder or page you opened. Press any of them to go there, or Back for one step.
Each tab stays where you left it while you use another; press the tab you are
on to go to its top.

### Finding a video

- **Search, sort and filter** are above every list. **Filters** opens a drawer
  on the right, where what you pick applies at once. The button counts the
  filters that are on, and *Clear all* in the drawer takes them off.
- **Skip to a letter:** a list of more than 60 titles sorted by title (a folder
  by name) has an **A–Z** button, which shows or hides a line of letters. Press
  one to go to where it starts, or # for digits and signs. Jellyfin, Emby and
  Plex list "The Matrix" under M, other lists under T.
- **Shuffle** puts a list in random order. Press **Shuffle again** for another.
- **Grid or list:** the ☰ beside a page's count shows its videos as a list with
  whole titles, and the four squares bring the pictures back. You can also
  point at a title that is cut short to read it.
- **Press a video's picture** to play it, or **its title** for its details:
  your rating and favorite, its format, *Play next*, *Add to queue*, *Add to
  playlist*, and the story and tags its server has. In a folder, the ⋯ on a
  video's row has the same.

A library, feed or server library opens again as you left it, with its search,
filters and place, until the app closes.

### Watch history

**Watch history** lists everything you have played, from any source, with the
same search, filters and sorting.

- *Remove from history*, on a video's details, takes one video out, and *Clear
  history* all of them. Favorites and ratings stay.
- **Pause history** keeps what you play from then on out of the history, with
  no place to resume from, until you press **Resume history** or close the app.
  A server still hears about it.

A video starts where you left off, and its card shows the frame where you
stopped. Past 90% it counts as watched: it gets a ✓ and starts from the
beginning next time. To always start from the beginning, turn off **Resume
where I left off** in Settings › Playback.

### Keeping no history

Turn off **Keep watch history** in Settings › General to keep nothing you watch
on the headset. This deletes the history there is, after a warning, and where
you left each video. Videos then resume only where a server keeps your place,
and servers still hear how far you watched.

While it's off, **Server on Home**, below it, can open Home with one Jellyfin,
Emby or Plex server: its *Continue watching*, with the next episode of each
series you are watching, and its libraries.

### When a file is moved or replaced

A video keeps its history, resume point, rating, playlists and adjustments:

- **Renamed or moved:** a library on the headset or a card finds the file by
  itself. For other sources, play the file where it is now. This doesn't work
  on DLNA servers and feeds.
- **Replaced by a better copy** on Jellyfin, Emby or Plex: play the new copy
  and carry on where you were.

The old file has to be gone. Copies kept side by side each have their own
history.

### Deleting a file

**Delete file**, on a video's details and under the ⋯ on its row, deletes the
file for good. Press it again within 4 seconds, while it says *Delete for
good?*, to confirm.

It works on the headset, cards and USB drives, on SMB, NFS, SFTP and WebDAV,
and on Jellyfin, Emby, Plex and HereSphere servers that let you delete. It
isn't there for DeoVR feeds, DLNA servers and web folders.

Jellyfin deletes a video's folder too when the video has one to itself.

### Downloading a video

**Download**, on a video's details and under the ⋯ on its row, keeps a video
from a share or server on the headset, to watch with no connection. Subtitle
files and haptic scripts come with it. It isn't offered when the server has no
single file to give or doesn't let you download.

- **Where they go:** choose the headset, a card or a USB drive under
  **Settings › General › Download to**.
- **Watching one:** open the video as usual, from any page. It plays from the
  download and keeps its history and adjustments. A server that keeps your
  place hears how far you got once it can be reached again.
- **While they run:** videos download one at a time while FramePlayerX is open,
  and wait while a video plays from the network. A download that stops carries
  on where it got to.
- **Managing them:** **Downloads**, in Sources and on Home, lists them by
  source, with *Play*, *Cancel download* and *Remove download*. Removing one
  leaves the video on its server and in your history.

Downloads are in `~/.local/share/frameplayerx/downloads` on the headset, or in
a hidden `.frameplayerx-downloads` folder on a card.

### Thumbnails

Videos from media servers, DLNA servers and feeds show the server's picture.
FramePlayerX makes thumbnails for the others. **Settings › General ›
Thumbnails** has:

- **Make thumbnails**: turn it off to make no new ones.
- **Show where you left off**: turn it off to always show a video's usual
  picture.
- **Image cache**: how much room pictures from servers may take, 500 MB to
  begin with. **Clear** deletes them.

## Up next and playlists

### Up next

**Up next** is the list of videos that play in turn. The button beside Browse
on the control bar shows it over the video.

- **Play all**, at the top of a library, a server's grid, a season, a playlist
  or a scene grid, puts that page's videos in Up next and plays the first. On a
  server's grid it takes the first 300.
- *Play next* and *Add to queue*, on a video's details, add one video, right
  after the one playing or at the end.
- **⏮** and **⏭** beside the play button, or X and Y on the right controller,
  go back and forward through it.

On the Up next page you can pick a video to play, move videos up or down, take
them out, *Clear* the list or press **Save as playlist**.

### Autoplay, loop and shuffle

| Button | Where | What it does |
|---|---|---|
| **Autoplay** | Control bar | Plays the next video when one ends |
| **Loop** | Up next page | Starts the list again after the last video |
| **Loop this video** | Control bar | Repeats the video playing |
| **Shuffle** | Up next page | Puts the rest of the list in a new random order |

The first three stay on until you turn them off. To repeat part of a video, see
[Chapters and bookmarks](#chapters-and-bookmarks).

### Playing a folder

- **Queue all**, at the top of a folder and on at first, puts the folder's
  videos in Up next when you open one, starting from that video. Turned off, a
  video plays alone.
- **Include subfolders**, beside it, adds the videos in every folder below too.
- **Play all** does the same in a folder that holds only folders.

At most 300 videos are taken from subfolders. To take them all, edit the source
and turn off **Limit videos from subfolders**. **On this device** always takes
300.

### Series

An episode opened from Jellyfin, Emby or Plex is followed by the series' next
episode, and a season's last one by the next season's first. ⏭ and Autoplay
carry on through the series.

### Playlists

**Playlists**, a tab beside Watch history, holds your own playlists, with
videos from any source. Make one there, or with *Add to playlist* on a video's
details. A playlist's page plays it from the top or from the video you pick,
and moves videos, takes them out, and renames or deletes the playlist.

Videos of a source locked with a PIN are left out until you unlock it.

## Controls

The right hand runs playback and the left hand the picture. Play/pause and
seeking are under either thumb.

| Control | Right hand | Left hand |
|---|---|---|
| Trigger | Click; on empty space, show or hide the controls | The same |
| Thumbstick left / right | Seek back / forward 10 seconds; hold to move [along the seek bar](#seeking) | The same |
| Thumbstick up / down | Volume | Tilt the picture |
| Thumbstick press | Mute | Reset the picture |
| A / D-pad down | Play / pause | Play / pause |
| B / D-pad right | Back: closes the open panel, then shows the library | [Your room](#passthrough-videos) on or off |
| X / D-pad left | Previous video | [Adjust panel](#adjusting-a-video) |
| Y / D-pad up | Next video | Show or hide the controls |
| Menu / View | Browse | [Recenter](#recentering) |
| Bumper | Forward 1 minute | Back 1 minute |

While you point at a list, the thumbstick turns its pages and scrolls it. While
you point at a slider, it moves the slider in fine steps.

**With the grip held**, the same buttons do more. Those not listed do what they
do without it:

| Grip and | Right hand | Left hand |
|---|---|---|
| Thumbstick left / right | One [frame](#one-frame-at-a-time) back or forward | Turn the picture |
| Thumbstick up / down | Raise or lower you, or a flat screen | Zoom out / in |
| Thumbstick press | Subtitles on or off | |
| X / D-pad left | Previous [chapter or bookmark](#chapters-and-bookmarks) | Next [preset](#presets) |
| Y / D-pad up | Next chapter or bookmark | |
| A | Bookmark where you are | |
| Moving your hand | [Moves the panel or screen you point at](#moving-the-screen-and-panels) | The same |
| Trigger, moving your hand | Swings it round you; a 180° or 360° picture turns | The same |

Both grips together recenter.

### The control bar

From left to right:

| Button | What it does |
|---|---|
| Browse (four squares) | Shows the library over the video |
| Up next | Shows [what plays in turn](#up-next-and-playlists) |
| Loop this video | Starts it again each time it ends |
| Autoplay | Goes on to the next video in Up next when one ends |
| Speed (**1×**) | Plays faster with each press, up to 2×, then from 0.5× again |
| Speaker | Mutes; point at it for the volume, up to 150% |
| ⏮ and ⏭ | Previous and next video in Up next |
| Back and forward, either side of Play | Skip 10 seconds |
| Adjust (sliders) | Opens the [adjust panel](#adjusting-a-video) |
| Bookmark | [Marks where you are](#chapters-and-bookmarks) |
| Screen follows you (bed) | [Keeps a flat video in front of you](#watching-lying-down) |
| Room (armchair) | Shows [your room](#passthrough-videos) |
| Hide (crossed-out eye) | Hides the controls |
| Close (×) | Closes the video |

Pills on the bar show the video's format, its audio and subtitles, and which
decoder plays it. Press the first two to change them.

Above the bar are the time, when the video will end, and the headset's battery.
**24-hour clock** is in Settings › General.

The controls hide 4 seconds after you last moved the pointer. **Hide controls
after** in Settings › Playback changes that, and **Thumbstick seek** there sets
how far a skip goes.

### Seeking

Point along the seek bar to see the time there and a picture of that moment.
The picture comes from the server when it has made some, else from the video.
A video the server transcodes may have none. **Seek bar previews** in Settings
› Playback turns the pictures off.

Or hold the thumbstick left or right: you move along the bar, faster the
further you push, and the video jumps there when you let go.

Press the video's length, after the bar, to see how much is left instead.

### Taking the headset off

The video pauses about a second after you take the headset off, and stays
paused when you put it back on. You can still play it from
[your phone](#remote-control).

### Moving the screen and panels

Point at a panel or a flat screen, hold the grip, move your hand, and let go
where you want it. Either hand works.

| To do this | Do this |
|---|---|
| Move it sideways, up or down | Hold the grip and move your hand |
| Swing it round you, tilted to face you | Hold the grip and the trigger, and move your hand |
| Push it away or bring it closer | While you hold it, push that hand's thumbstick forward or back |
| Make a flat screen bigger or smaller | Point at one of its corners until a bracket shows there, hold the grip and move your hand |
| Put everything back where it started | Press **Put back** on the adjust panel's **Position** tab, or in Settings › Video position |

To move or resize a flat screen, show the controls first: pull the trigger on
empty space. With the controls hidden, only the grip and trigger together move
it.

Some things move together:

| What you hold | What moves |
|---|---|
| A flat screen | The screen, and the control bar and adjust panel with it, except when it goes straight up or down |
| A 180° or 360° video | The picture turns round you, with the grip and trigger only |
| A [cinema](#cinema) | The whole cinema turns round you, with the grip and trigger only |
| The control bar | The bar and the adjust panel |
| The adjust panel, the browse panel or the performance overlay | Only that panel |
| The keyboard | The keyboard and the panel you are typing in |

Hand tracking can't move things: use a controller, or a
[mouse](#bluetooth-and-usb-devices).

### Recentering

Recentering brings the video and the panels to where you are looking. Do any
of these:

- Hold the Steam button, as in any game.
- Squeeze both grips together.
- Press Menu / View on the left controller.

A flat screen and the browse panel come back straight in front of you. The
control bar and adjust panel keep the place you gave them beside the screen,
and a 180° or 360° picture keeps its turn. When you lie back, the picture comes
up to where you look.

### What stays where you put it

| What you moved | How long it stays |
|---|---|
| A panel | For every video, until you move it again or press **Put back**. Recentering also brings back the browse panel |
| A flat screen's size, height and distance | Until the video closes, or for good if you press **Save for this video** on the adjust panel |
| A 180° or 360° picture's turn, tilt and zoom | The same |
| Which way a flat screen is turned or tilted | Until you recenter or the video closes |

Other videos start as set in Settings › Video position. To undo what you did to
the picture and leave the panels alone, press the left thumbstick.

### Watching lying down

- **Recenter lying back:** look where you want the picture and hold the Steam
  button.
- **Screen follows you**, the bed button on the control bar, keeps a flat video
  and the menus in front of you as you turn, lie back or roll onto your side.
  180° and 360° videos don't follow, since you look around those.
- [**Comfort focus**](#comfort-focus) keeps close things from doubling in 3D
  180° and fisheye videos.

### Chapters and bookmarks

The adjust panel's **Chapters** tab lists the video's chapters and your
bookmarks, each with a button to go there. Add a bookmark with **Bookmark** on
the control bar, or grip + A on the right controller. Grip + X and grip + Y
step through them all.

**To repeat part of a video**, press **Start here** and **End here**, under
**Loop a part** on that tab, as those moments play. A line under the seek bar
shows the part. Press ✕ to stop; it's forgotten when the video closes.

### One frame at a time

Hold the right grip and push the thumbstick left or right: the video pauses and
goes one frame back or forward, and keeps stepping while you hold it. **Frame
by frame** on the **Chapters** tab has buttons for it, and a keyboard has
`Ctrl + ←` and `Ctrl + →`.

### Skipping intros, recaps and credits

Where the server marks them, **Skip intro**, **Skip recap** or **Skip credits**
shows above the control bar's right end while they play.

- Jellyfin (10.10 or later) needs a plugin that finds them, such as Intro
  Skipper. Plex needs Plex Pass. Only Jellyfin marks recaps.
- **Skip intros automatically**, in Settings › Playback, skips each intro
  without a press. Go back into it to watch it.
- In an episode's last credits, a card offers the next episode, with **Play
  now** and **Hide**. With Autoplay on, it starts after 10 seconds.

### Changing the controls

In Settings › Controller, point at a button, pull the trigger and pick what it
does. **Grip + press** above the controllers sets what it does with the grip
held. **Reset to defaults** puts everything back.

For example, to zoom with the right thumbstick, set its **↑↓ Up / down** to
Zoom. To click with a bumper, set it to **Click**.

Two actions have no button at first: **Next audio track**, and **Add a star**,
which rates the video one star higher with each press.

A few can't be changed: the trigger, moving things with the grip, both grips to
recenter, and the thumbstick on menus and sliders.

### Bluetooth and USB devices

Pair a Bluetooth keyboard, mouse, trackpad, media remote or
[gamepad](#gamepads) in **Steam Settings › Bluetooth**, or plug one in by USB.
FramePlayerX picks it up right away.

**Settings › Bluetooth and USB** has the mouse's **Pointer speed**, what its
wheel does over a video (**Volume** to begin with) and **Natural scrolling**.
To change a shortcut, press **Add** beside an action, then the key, mouse
button or gamepad button. A chip's **×** removes it, and **Reset to defaults**
puts them all back.

To use the menus with a keyboard or gamepad and no mouse, turn on **Point with
your head** there. The dot follows your head, and `Enter` or a gamepad's trigger
presses what it is on. If you move a mouse, the dot goes to the mouse. Press any
key or gamepad button to bring it back to your head.

| Shortcut | What it does |
|---|---|
| `Space`, `K` or Media Play | Play / pause |
| `←` / `→`, or `J` / `L` | Seek back / forward |
| `Shift + ←` / `Shift + →`, or `,` / `.` | Back / forward 1 minute |
| `Ctrl + ←` / `Ctrl + →` | One frame back / forward |
| `<` / `>` (`Shift + ,` / `Shift + .`) | Slower / faster |
| `P` / `N`, or Media Previous / Next | Previous / next video |
| `[` / `]`, or `PgUp` / `PgDn` | Previous / next chapter or bookmark |
| `B` | Bookmark where you are |
| `G` | Add a star |
| `↑` / `↓` | Volume up / down |
| `M` | Mute |
| `C` | Subtitles on / off |
| `Shift + C` | Next audio track |
| `T` | Audio and subtitles panel |
| `Esc`, `Backspace`, right click or Mouse back | Back |
| `Tab` or `Home` | Browse |
| `H` or middle click | Show or hide the controls |
| `E` | Adjust panel |
| `X` | Show your room |
| `F` | Screen follows you |
| `R` | Recenter |
| `Z` or `0` | Reset the picture |
| `Q` | Next preset |
| `W` / `S` and `A` / `D` | Tilt and turn the picture |
| `=` / `-` | Zoom in / out |
| `Shift + ↑` / `Shift + ↓` | Raise or lower yourself, or a flat screen |
| `Enter` or left click | Click; on empty space, show or hide the controls |
| Left drag on empty space | Move a flat screen, or turn a 180° or 360° picture |
| `Alt` + left drag | Move a panel; on empty space, swing a flat screen round you |

Move a controller to go back to its ray, and nudge the mouse to bring its dot
back.

### Gamepads

Xbox and PlayStation gamepads, and most others, work as the headset's own
controllers do:

| Xbox | PlayStation | What it does |
|---|---|---|
| `A` | Cross | Play / pause |
| `B` | Circle | Back |
| `X` / `Y` | Square / Triangle | Previous / next video |
| `LB` / `RB` | `L1` / `R1` | Back / forward 1 minute |
| `LT` or `RT` | `L2` or `R2` | Click; on empty space, show or hide the controls |
| Right stick | Right stick | Left / right seeks, up / down changes the volume, pressing it mutes |
| Left stick | Left stick | Left / right seeks, up / down tilts the picture, pressing it resets the picture |
| D-pad up / down | D-pad up / down | Show or hide the controls / play or pause |
| D-pad left / right | D-pad left / right | Adjust panel / show your room |
| Menu | Options | Browse |
| View | Share or Create | Recenter |

To use the menus with only a gamepad, turn on **Point with your head** in
**Settings › Bluetooth and USB**: point your head at a button and pull a trigger
to press it. On a menu, either stick scrolls and turns pages.

Chapters, bookmarks, subtitles, zoom and the rest have no gamepad button at
first. Give them one in **Settings › Bluetooth and USB**, which shows the
gamepad's buttons while it is connected. If FramePlayerX doesn't know your
gamepad, its buttons show there as **Button 1**, **Button 2** and so on once you
have given them something to do.

### Typing

A text field brings up a keyboard below the panel. **#+=** switches it to
symbols and **abc** back. Hold a letter for its accents. The eye in a password
field shows what you typed.

**Paste** types what you copied last, in FramePlayerX or in another app on the
headset, such as Steam's browser. Keep the other app open until you have
pasted.

**Settings › General › Keyboard** picks its language, which otherwise follows
the app's. In German, French, Chinese and Japanese, **EN** switches to English
and back.

- **Simplified Chinese** types in Pinyin, and **Traditional Chinese** in
  Zhuyin. Press one of the suggestions over the keys, or the space bar for the
  lit one.
- **Japanese** types in Latin letters. The space bar (**変換**) turns the kana
  into words to choose from, and Enter types what shows. It remembers the words
  you choose, on the headset.

**With a Bluetooth or USB keyboard**, just type: the one in the headset stays
hidden behind **Show keyboard**. It uses the layout chosen in Desktop Mode.
`Ctrl + C`, `Ctrl + X`, `Ctrl + V` and `Ctrl + A` work as usual, and `Esc`
leaves the field.

It types Chinese and Japanese too. The space bar and the number keys pick a
suggestion (in Zhuyin, press `↓` first), `PgUp` and `PgDn` turn the page, and
`Ctrl + Space` switches to English and back.

You can also type on [your phone](#remote-control).

### Hands-free navigation

There are two ways to use FramePlayerX without a controller: point with your
head, which is built in, or use your hands with a third-party hand tracking app
for the Frame.

**With your head:** press the hands-free key (a person in a frame) in the
library's top bar and put the controllers down.

- **To press something**, point your head at it and hold still until the ring
  round the dot fills. **Hold time** in Settings › Controller sets how long
  that takes. To press the same button again, look away and back. `Enter` on a
  keyboard, or a [gamepad](#gamepads)'s trigger, presses it at once. If you
  always use one of those, turn on
  [Point with your head](#bluetooth-and-usb-devices) instead, where holding
  still presses nothing.
- **To scroll**, use the keys just outside the panel's right edge.
- **While a video plays**, look down to where the control bar was, and rest the
  dot on **Show controls**.
- **To turn it off**, press the key again. A controller works as soon as you
  move it.

**Recenter** takes the place of **Screen follows you** on the control bar, as
menus that follow your head couldn't be pointed at. It does with **Point with
your head** too.

**With your hands:** leave the hands-free key off. Point with your hand and
pinch to press. [Moving the screen and panels](#moving-the-screen-and-panels)
still needs a controller or a mouse.

## Video formats

FramePlayerX picks each video's format by itself, from the first of these that
says something:

1. Your own choice for that video.
2. The file's own 3D and VR metadata.
3. Its name.
4. Its picture: both halves show the same scene in side-by-side and top/bottom
   3D.
5. The picture's shape. 16:9, 4:3 and cinema shapes play on a flat screen.

A video nothing identifies starts as 180° side by side. **Default format** in
Settings › Playback picks another.

Names are understood when they have a tag such as `_180`, `_360`, `_LR` or
`_SBS`, `_TB` or `_OU`, `_FISHEYE190`, `_MKX200`, `_VRCA220`, `_EAC`, `_2D` or
`_3D`, for example `Beach_180_LR.mp4`.

### Changing the format

If a video looks wrong, press its format on the control bar, or **Adjust** ›
**Format**. Pick the kind of picture (flat screen, 180°, 360°, fisheye or
YouTube 360°) and its 3D layout:

| Button | What it is |
|---|---|
| 2D | One picture for both eyes |
| 3D SBS | Side by side |
| 3D TB | Top and bottom |
| 3D HSBS, 3D HTB | The same, at half size |
| 3D FS | [Frame sequential](#frame-sequential-3d) |

**Automatic** goes back to the detected format. Your choice is kept for that
video, and is also in its details in your library.

A 3D format has two switches under the list:

- **Show in 2D** gives both eyes the same picture, to watch without the depth.
- **Swap eyes** is for a video whose depth looks inside out.

### 3D Blu-rays and disc images

3D Blu-rays play in full 3D, each eye at 1080p, on the Frame's hardware
decoder. These files work:

- disc images (`.iso`)
- MKV rips, as MakeMKV makes them
- a disc folder's `.ssif` file, in `BDMV/STREAM/SSIF`. The `.m2ts` of the same
  name has only the left eye.

A disc image, 2D or 3D, plays its main title with its chapters, audio and
subtitles. Menus and extras aren't offered. The rare 3D disc that can't be
decoded this way plays in 2D.

### 3D films and spatial video (MV-HEVC)

The 3D films of streaming services, and spatial videos from an iPhone, an Apple
Vision Pro or a PICO headset, play in full 3D on the Frame's hardware decoder.
They are recognised from the video itself, whatever the file is called. The few
the hardware can't take play with
[software decoding](#hardware-decoding), which can fall behind.

### Frame sequential 3D

In these files the two eyes take turns, frame by frame. They play in full 3D at
the film's own frame rate. They are recognised by a label in the file or `FS3D`
in its name. For any other, pick **3D FS** in the format list.

### Interlaced video

TV recordings, camcorder clips and DVDs are often interlaced, which shows as
comb lines on anything moving. FramePlayerX removes them as the video plays. If
a video still has them, turn on **Interlaced** under the format list, or turn
it off for a video wrongly treated as interlaced. These videos play with
software decoding.

### Fisheye lenses

Under a fisheye format, **Fisheye lens** sets the angle of the lens the video
was filmed with. Pick a preset (180°, 190°, 200° or 220°), or set **Field of
view** to any angle from 120° to 300°. A **+** button then adds that angle to
the presets.

If straight lines bend as you look around, or the eyes don't line up towards
the edges, use these:

- **Edge stretch** and **Rim stretch** are for a lens that doesn't spread its
  view evenly. The first changes the outer part of the picture, the second
  mostly its very edge.
- **Lens centre** is for a picture that isn't centred in its half of the frame,
  which is common straight from a camera.

**Save for this video** keeps them for that file. In Settings › Playback,
**Fisheye presets** removes presets, and **Fisheye starts at** picks the one a
video starts with.

### Files, codecs and HDR

| Kind | What plays |
|---|---|
| Files | MP4, M4V, MOV, MKV, WebM, AVI, Windows Media (`.wmv`), MPEG (`.mpg`, `.mpeg`), transport streams (`.ts`, `.m2ts`, `.mts`), Blu-ray `.ssif` files and `.iso` images, FLV and OGV |
| Video | H.264, HEVC (8- and 10-bit, and MV-HEVC 3D), AV1, VP9, VP8, VC-1, WMV, MPEG-4, MPEG-2, MPEG-1 and ProRes |
| HDR | HDR10, HLG and Dolby Vision |
| Audio | AAC, AC-3 and E-AC-3, Opus, Vorbis, FLAC, MP3, DTS, TrueHD, WMA, PCM, and spatial (ambisonic) audio that follows your head |
| Subtitles | SRT, ASS and SSA (with their styles), WebVTT, Blu-ray SUP, and text or picture subtitles (Blu-ray, DVD, DVB) inside the video |

Which of these the Frame decodes in hardware is under
[Hardware decoding](#hardware-decoding).

**HDR** videos are fitted to the headset's screen scene by scene. Midtones keep
their brightness, highlights keep their detail, and colours the screen can't
show are toned down smoothly. **Dolby Vision** videos show in their right
colours too, including those without an HDR10 picture inside, which many
players show green and purple.

## Adjusting a video

**Adjust** (the sliders button on the control bar, or X on the left controller)
opens the adjust panel for the video playing. It has these tabs:

| Tab | What's on it |
|---|---|
| Format | [The video's format](#changing-the-format) |
| Position | Where the picture is, its zoom, and the [background](#background) |
| VR | [Comfort focus](#comfort-focus), depth and eye alignment, for 3D 180°, 360° and fisheye videos |
| Picture | [Brightness and colours](#picture) |
| Sound | [Dialogue, loud scenes, surround and bass](#sound) |
| Passthrough | [Your room behind the picture](#passthrough-videos) |
| Chapters | [Chapters, bookmarks and repeating a part](#chapters-and-bookmarks) |
| Haptics | [Haptic devices](#haptics), when they are on |

- **Save for this video** keeps your changes with the video. Without it, they
  last until the video closes.
- **Reset** puts everything back to where Settings starts every video.
- **To set every video's start**, use the Video position, Picture, and Sound
  and subtitles pages in Settings.

Drag a slider by its knob. For fine steps, point at it and push the thumbstick
left or right.

On the VR tab, lower **Depth** if the picture is hard to fuse. **Vertical
align** and **Rotation align** are for a video whose two pictures don't line
up.

### The flat screen

**Height**, **Distance**, **Width** and **Curvature** on the Position tab place
a flat screen. You can also [move it by hand](#moving-the-screen-and-panels).

**Crop black bars**, in Settings › Video position, gives a film with black bars
a screen of the picture's own shape. If the picture later reaches into the
bars, as in some IMAX films, the screen opens out to fit it. It's off to begin
with.

### Background

**Background**, in Settings › Video position for every video or on the Position
tab for one, is what you see around a flat screen and the menus:

- **Aurora**: northern lights in a starry sky, over a platform at your floor's
  height.
- **Colour**: black, grey, navy or any other colour. It's also around 180° and
  360° videos, whichever background you pick.
- A [cinema](#cinema).

**Screen glow**, under the colour, lights the background round the screen with
the colours at the picture's edges, like an LED strip behind a television.
**Brightness** and **Spread** set how strong it is and how far it reaches. It
doesn't show in a cinema or over your room.

**Dimming**, in Settings › Video position, sets how much of the aurora's or the
cinema's light stays on while a video plays, and how long the lights take to go
down. They come up again when you pause.

### Cinema

A flat video can play in a cinema instead of on a floating screen. Pick one
under [Background](#background):

| Cinema | What it is | Where you sit |
|---|---|---|
| **Classic** | A stadium hall with red velvet seats | **Row** picks your row; 1 is the front |
| **Luxe** | An open room with neon lights and leather recliners | **Row**, as in the Classic |
| **Den** | A flat high over Manhattan at night | On the sofa; **Screen size** makes the screen small, medium or large |
| **Park** | An open-air cinema under the stars | On a blanket; **Distance** moves it, from 16 to 45 metres |

**Curvature** curves the screen of the Classic and the Luxe round you.

- Zooming with the controller moves you a row or a few steps, or changes the
  Den's screen size.
- Dragging the picture, recentering and **Put back** turn the whole cinema.
- **Use global** makes a video follow Settings again.
- The cinema doesn't show while your room does, or for a video whose
  [background is removed](#green-and-blue-screens-chroma-key).

### Picture

- **Exposure** gives more or less light, as on a camera, and keeps the detail
  in bright parts. Use it for a video that is too dark or too bright. An HDR
  film with very dark scenes may need 4 or 5.
- **Brightness** lifts or lowers everything by the same amount, black too.
- **Contrast** spreads dark and bright further apart.
- **Saturation** makes colours stronger or weaker, down to black and white.
- **Warmth** goes from bluer to more orange, and **Tint** from greener to
  pinker. They correct a video whose white isn't white.
- **Gamma** makes the middle tones darker or lighter. **TV 2.4** beside it sets
  a TV's gamma, with darker shadows; it isn't for HDR videos.
- **Sharpen** makes edges stand out more.

### Sound

- **Clearer dialogue** makes voices stand out from music and effects. Try
  **Low** first.
- **Softer loud scenes** turns loud scenes down while voices stay as loud, for
  watching at night.
- **Virtual surround** plays 5.1 and 7.1 sound from speakers around you that
  stay in place as you turn your head. Turned off, it's mixed to stereo.
- **Cinema speakers** puts those speakers behind the screen and along the walls
  of a cinema, so each row sounds different. The Park has none.
- **Bass** sets how loud the bass channel of 5.1 and 7.1 sound plays.

The last three are only for surround sound.

### Comfort focus

In 3D, tilting your head or lying down makes close things look double: the two
pictures stay side by side, but your eyes no longer are. **Comfort focus**, on
the VR tab for 3D 180° and fisheye videos, corrects this for the thing you are
looking at.

- It measures how far away that thing is and lines up the two pictures for your
  eyes at that distance. Things much nearer or farther may still look a little
  doubled.
- When the thing is closer than about 85 cm, it also softens the depth, so your
  eyes don't have to cross as far. It then looks bigger.
- It follows your eyes, or the middle of your view when the headset doesn't
  track them. Something that only passes in front changes nothing.

Settings › Picture › **VR** turns it on for every video.

### Presets

A preset keeps a set of adjustments to use on any video: the format if you
picked one, and the Position, VR, Picture, Sound and Passthrough tabs. Presets
are at the top of the adjust panel.

- **New preset** saves what the playing video has. You can keep up to 8.
- Press a preset to use it, then **Save for this video** to keep it with the
  video.
- **Edit** renames or deletes presets.
- The left grip and D-pad left go to the next preset while you watch.

### Keyframes

Keyframes change adjustments along a video. At one moment, set the sliders and
press **Keyframe** (the timer beside Reset). Do the same at another moment, and
the picture moves smoothly from one to the other. The button beside it clears
them.

## Audio and subtitles

While a video plays, press the pill beside its format on the control bar. It
lists the audio tracks and the subtitles side by side, with subtitles in your
language first. Pick one and it plays at once.

A **Video** list comes first when the file has more than one picture, such as
another camera angle.

What you pick is kept with the video. A video you never changed follows
Settings.

### Languages

In Settings › Sound and subtitles:

- **Audio language**: a video with a track in this language starts with it.
  Commentary and audio description are passed over. Other videos start with the
  track their file marks as the default.
- **Your language**: the language of your subtitles. **Automatic** follows
  [the app's](#language).
- **Subtitles** says what a video starts with:

| Subtitles | What a video starts with |
|---|---|
| **Automatic** (the default) | Subtitles in your language when the audio is in another, forced subtitles for the parts in another language, and a file named exactly like the video |
| **Always** | Subtitles in your language whenever the video has them |
| **Off** | None |

### Subtitle files

Subtitles come from inside the video, from your server, or from files beside
the video that are named after it: `Movie.srt`, `Movie.en.srt`,
`Movie.de.forced.ass`, or `Movie.en.sup` for Blu-ray pictures.

You can also [find them on OpenSubtitles](#find-subtitles-on-opensubtitles).

### Timing

If the sound or the subtitles are out of step with the picture, press
**Timing** over their list, then **Earlier** or **Later**. **Reset** puts the
track back. Each track keeps its own timing with the video, up to 10 seconds
either way. Subtitles inside the video can go at most 3.5 seconds earlier.

If Bluetooth headphones lag behind every video, use **Audio timing** in
Settings › Sound and subtitles instead.

### Style

Press **Style** over the subtitle list to set **Subtitle size**, **Subtitle
height**, **Subtitle depth** and **Colour**. **Save for this video** on the
adjust panel keeps them with the video. Settings › Sound and subtitles sets
them for every video.

**ASS and SSA subtitles**, common on anime, keep their own fonts, colours and
places on a flat video and in the cinema. Only their size and height can be
changed. On 180° and 360° videos they show as plain text.

**If subtitles show nothing or boxes**, the headset has no font for their
script. Copy one into `~/.local/share/fonts` and restart FramePlayerX. The Noto
fonts cover every language.

### Find subtitles on OpenSubtitles

1. Press **Find subtitles** in the audio and subtitles panel. It looks for this
   video in your subtitle language.
2. If the right one isn't there, change the title or language and press
   **Search**. **Refine search** has the year, the episode, and filters for
   forced subtitles, SDH and machine translations.
3. Pick a result and press **Download & use**. **File match** means the
   subtitles were made for this very file.

Subtitles you download stay on the headset with the video, also offline.
**Remove download**, under **Find subtitles**, deletes the ones in use.

You don't need an account. To use your own account's download allowance, press
**Sign in** at the top of **Find subtitles**. FramePlayerX contacts
OpenSubtitles only when you use **Find subtitles** or sign in.

### Audio device

**Audio device** in Settings › Sound and subtitles picks what the headset plays
sound through. **Automatic** uses the device SteamOS is using. Any other you
pick is used whenever it's connected.

## Passthrough videos

Passthrough shows your room behind part of a video, or around its screen.

- **Around a flat video:** press **Room** (the armchair) on the control bar.
  **Dim your room**, in Settings › Passthrough or on the adjust panel's
  Passthrough tab, makes the room darker while the video plays.
- **Around the people in a video:** use the video's own mask, or remove its
  green or blue screen, as below.

### Videos with their own mask (`_alpha`)

Many passthrough videos have a see-through mask inside the picture, and names
that end in `_alpha`, such as `Scene_4096p_FISHEYE190_alpha.mp4`. FramePlayerX
uses the mask by itself, and only the people stay.

If a video with a mask isn't recognised, say because it was renamed, press
**Room** on the control bar. This is remembered for that video. Only
side-by-side videos can have a mask.

On the adjust panel's **Passthrough** tab:

- **Edge trim** takes off a thin line of the old background round the people.
  Use as little as you need: more thins fingers and hair.
- **Show the mask's second layer**, turned off, hides the part of the body that
  a few videos keep in a layer of its own.

### Green and blue screens (chroma key)

For a video filmed against a green or blue screen, turn on **Remove the
background** on the adjust panel's **Passthrough** tab.

The colour is found in the video itself, a second or two after it starts. To
use another, pick green screen, blue screen or magenta, or set one with the
sliders. Then fine-tune the cut:

- **Similarity**: how close to that colour something must be to disappear.
- **Edge softness**: how soft the edge of the cut is.
- **Spill removal**: takes the screen's tint off hair and edges.
- **Edge trim**: takes off a thin line that is left.

Settings › **Passthrough** has the same for every video. A video you change
gets its own settings; turn off **Own settings for this video** to make it
follow Settings again.

## Display

**Settings › General › Display** sets how the headset draws the picture.
Changes apply at once.

| Setting | Choices | To begin with |
|---|---|---|
| **Refresh rate** | 72, 90, 120 Hz | 120 Hz |
| **Render resolution** | 2160, 3072, 3744 pixels across each eye | 3744 |
| **Foveated rendering** | Off, Low, High | Low |
| **Anti-shimmer** | Off, On | Off |

These play even 8K 10-bit video at its full frame rate. With foveated rendering
off, such video needs a lower resolution or refresh rate.

- **Refresh rate**: 120 Hz shows 24, 30 and 60 fps videos evenly. A lower rate
  saves battery.
- **Render resolution**: higher is sharper, and fine detail shimmers less. The
  resolution in Steam's own settings for the app isn't used.
- **Foveated rendering**: full detail where you look, and less where your eyes
  don't see it. High gives up more than Low.
- **Anti-shimmer**: small text and fine detail on a flat screen sparkle less as
  you move your head. The picture gets a little softer, and the headset works
  harder.

While nothing in the picture changes, such as when a video is paused and you
hold still, the headset doesn't draw it again. That keeps it cooler and saves
battery.

**Interface size**, near the top of Settings › General, makes the text and
buttons on every panel smaller or bigger.

## Hardware decoding

The Frame has a hardware decoder that plays most videos smoothly up to 8K.
Everything else is decoded by the processor, in software, which can fall behind
at VR sizes.

| Video | Decoded in |
|---|---|
| H.264, 8-bit | Hardware |
| HEVC (H.265), 8- and 10-bit, MV-HEVC 3D included | Hardware |
| AV1, 8- and 10-bit | Hardware on SteamOS 0.5.10 and later, else software |
| VP9 | Software: fine up to 4K |
| 4:2:2 or 4:4:4 colour, 10-bit H.264, interlaced video | Software |
| Other codecs, such as MPEG-2, VC-1 and ProRes | Software |
| Anything larger than 8192×4320, such as 6144×6144 or 8192×8192 | Software |

The pill next to the format on the control bar says **HW** or, in amber,
**SW**. Point at it to see why.

VP9 plays in software because the Frame's video driver can freeze playback or
the whole headset with it
([reported to Valve](https://github.com/ValveSoftware/SteamOS/issues/2865)).

Leave **Hardware video decoding** in Settings › General on. It's there only to
rule the decoder out when a video plays wrong.

### When a video isn't decoded in hardware

| The pill says | What it means | What to do |
|---|---|---|
| No hardware decoding for … | The Frame can't decode this kind of video in hardware | [Convert it](#converting-a-video), or let your server [transcode](#server-transcoding) it |
| Too big for hardware | The picture is larger than the decoder takes | Convert it to a smaller size |
| Decoder busy | Something else is using the decoder | [Free the decoder](#freeing-the-decoder) |
| Decoder refused it | The decoder tried the file and turned it down | See `frameplayerx.log` for why |
| Decoder didn't start | The decoder failed, as it can for a while after a crash | Press the pill to try again |

### Freeing the decoder

All apps share the decoder, and each one using it leaves less room. The largest
videos, such as 10-bit 8192×4096, need it to themselves.

- **Steam's game recording** uses it all the time an app runs. Choose
  **Recording Off** in Steam Settings › Game Recording, then open the video
  again.
- **Steam's browser** can use it after Steam starts, or while a video sits
  paused in Steam's menus. Press **Free decoder** when it shows on the control
  bar: Steam redraws its window, and the video carries on in hardware. **Free
  decoder automatically**, in Settings › General, does this without a press.
- **Anything else:** restart the headset.

How large a video still fits, 8192 pixels wide:

| Others using the decoder | Tallest video |
|---|---|
| None | 4320 |
| 1 | 4064 |
| 2 | 2720 |
| 3 | 2016 |

### Damaged files

If part of a file is damaged or missing, playback carries on from the next part
that can be read. A *Damaged video* pill then stays on the control bar: point
at it to see how much was skipped.

### Converting a video

Convert a video once to HEVC on a PC, and it plays in hardware from then on.

With an NVIDIA graphics card (fast):

```
ffmpeg -hwaccel cuda -i video.mp4 -map 0:v:0 -map 0:a? -c:v hevc_nvenc -preset p5 -profile:v main -pix_fmt yuv420p -rc vbr -cq 20 -b:v 0 -tag:v hvc1 -c:a copy -movflags +faststart video_8bit.mp4
```

On any PC (slower; a lower `-crf` looks better and makes a bigger file):

```
ffmpeg -i video.mp4 -map 0:v:0 -map 0:a? -c:v libx265 -preset fast -crf 20 -profile:v main -pix_fmt yuv420p -tag:v hvc1 -c:a copy -movflags +faststart video_8bit.mp4
```

For a 10-bit or HDR video, use `-profile:v main10` with `-pix_fmt p010le`
(NVIDIA) or `-pix_fmt yuv420p10le` (any PC).

In HandBrake, choose the **H.265** encoder for your graphics card (the 10-bit
one for 10-bit or HDR), Constant Quality about 20, framerate Same as source,
audio Passthru and **Dimensions › Cropping: None**.

Keep tags such as `_180_LR` in the new file's name, as converting drops the
file's VR metadata. Otherwise you may have to
[set its format](#changing-the-format) once.

To see what a file is, look at *Format*, *Bit depth* and *Chroma subsampling*
in MediaInfo, or run this. `yuv422p` means 4:2:2, and a name ending in `10le`
means 10-bit:

```
ffprobe -v error -select_streams v:0 -show_entries stream=codec_name,profile,pix_fmt video.mp4
```

## Server transcoding

Jellyfin, Emby and Plex can transcode a video while it plays: the server sends
a smaller picture, or a format the headset can decode. DeoVR feeds and
HereSphere APIs may offer this too.

For these videos the audio and subtitles pill on the control bar starts with
the **Quality**. Press it to choose:

| Quality | What plays |
|---|---|
| **Automatic** (the default) | The file as it is. If the headset can't play it, the server transcodes it |
| **Original** | The file as it is, whatever happens |
| **2160p**, **1440p** and so on | The server transcodes to at most that height, at the data rate listed |

A higher data rate looks better, and a lower one suits a slower network.
Automatic never changes the quality while a video plays.

While a server transcodes:

- **Skipping, or picking another track,** takes a few seconds, as the server
  starts again from there. A feed's height marked "can't skip" plays only from
  the start.
- **Surround sound** stays surround. Plex and Jellyfin 10.10 or later send 7.1,
  and Emby 5.1.
- **Plex** draws its subtitles into the picture, and remembers the tracks you
  pick for its other apps too.
- **Feeds** choose the audio track themselves, and leave out subtitles inside
  the file.

**The server does the work.** One without a graphics card may not keep up with
an 8K file. Servers send H.264, or HEVC, which looks better and keeps HDR, when
they are set up for it:

- **Jellyfin and Emby**: turn on HEVC under Dashboard › Playback ›
  Transcoding.
- **Plex**: turn on HEVC in the Transcoder settings. It takes Plex Media Server
  1.41.3 or later, Plex Pass and a graphics chip that encodes HEVC.

**To set a maximum height for a source**, close FramePlayerX and add
`"max_height": 2160`, or another height, to the source's entry in
`~/.config/frameplayerx/sources.json`. It also limits the version Automatic
picks.

## On a PC

The PC version runs on a PC with Windows or Linux and streams to the headset
through Steam Link. The PC does the work, so it suits videos too demanding for
the headset, videos on the PC itself, and sound through a receiver or speakers.

How to install it is under [Windows PC](#windows-pc) and [Linux PC](#linux-pc),
and how to remove it under [Uninstall the PC version](#uninstall-the-pc-version).

### Two graphics chips

With two graphics chips, as many laptops have, the player first asks which one
to use. Pick it from the list and press **Start**. Your last pick is there
next time, and the graphics card before you ever picked. The chip in the
processor is slower: 8K videos may not play smoothly on it. SteamVR runs on the
same chip when the player starts it, and on the graphics card otherwise. While
SteamVR is open you aren't asked, so close it to pick another.

### Graphics drivers on Linux

The graphics card decodes H.264, HEVC and AV1 when its driver can:

- **NVIDIA**: install NVIDIA's own driver. Nouveau won't do.
- **AMD**: RX 7000 series, Radeon 700M or newer, with Mesa 25.3 or later. Fedora
  leaves H.264 and HEVC out of its Mesa. Turn on
  [RPM Fusion](https://rpmfusion.org/Configuration), then run
  `sudo dnf swap mesa-vulkan-drivers mesa-vulkan-drivers-freeworld`.

The processor decodes everything else, VP9 included. It keeps up with 4K, but 8K
may be too much for it. The
[performance overlay](#a-video-stutters) says which one decodes a video.

### The window on the PC

While the player runs, a small window is open on the PC. Close it to quit.

While that window is in front and you wear the headset, the PC's keyboard and
mouse control the player, with the same [shortcuts](#bluetooth-and-usb-devices).
Press `Alt + Tab` or take the headset off to use them for something else. On
Linux, click in the window first, so that it gets the mouse.

A gamepad works whichever window is in front. On Windows only Xbox ones do. For
another make, add `frameplayerx.exe` to your Steam library as a non-Steam game
and start it from there, so that Steam passes the gamepad on.

### What's different on a PC

- **On this device** has your home folder and the PC's drives.
- **Hardware decoding** is your graphics card's. On Windows recent ones take
  H.264, HEVC, AV1 and VP9, and many also MPEG-2 and VC-1.
- **Sound** plays through the device your PC uses, or the one you pick under
  **Audio device**. On Windows a receiver or speakers set up for 5.1 or 7.1 get
  the video's own channels, with nothing mixed down.
- **Refresh rate** isn't among the display settings: set it in SteamVR on the PC,
  under **Settings › Video**. SteamVR's default is 90 Hz, and 120 Hz shows 24, 30
  and 60 fps videos evenly.
- **Remote control** and **Casting**: the first time you turn one on, Windows
  asks whether FramePlayerX may use your network. Allow it, or phones can't reach
  the player. Your phone needs the PC's network, not the headset's.
- **Typing** Chinese and Japanese with the on-screen keyboard isn't possible on
  Windows yet. On Linux it needs `ibus-pinyin` or `ibus-anthy`.
- **Chinese, Japanese and Korean text** on Linux needs the Noto Sans CJK fonts.
  Fedora's own show thin letters. For normal ones run
  `sudo dnf install google-noto-sans-cjk-fonts`.

On Windows, settings and sources are in `%APPDATA%\frameplayerx`, and watch
history, downloads, thumbnails and the log in `%LOCALAPPDATA%\frameplayerx`. On
Linux they are in the same folders as on the headset. The headset's own copy of
the app has its own.

## Haptics

Haptics are off until you turn on **Settings › General › Haptic devices**. Add
your device in **Settings › Haptics**: Intiface Central, a TCode device
(OSR2/SR6 over USB serial, TCP or UDP), or The Handy (with its connection key).

Scripts (`.funscript`, several axes too) are found next to the video, in
`~/.local/share/frameplayerx/Interactive`, or on your server. The seek bar
shows the script's intensity.

- **Timing offset** moves the strokes up to half a second earlier or later.
- **Speed limit** keeps them from going faster than you want.
- **Strokes as vibration** is for devices that only vibrate.

The adjust panel's **Haptics** tab has the timing too, with how far the strokes
go and a switch that turns them round. All of these hold for every video.

## Remote control

Your phone's browser can control the player: play, pause, seek, change the
volume, tracks and speed, see Up next, and type into the headset.

1. Turn on **Settings › Remote control › Phone and browser remote**.
2. Open the address it shows, such as `192.168.1.20:8790`, in your phone's
   browser.
3. Enter the 6-digit code shown under it. The phone stays paired.

Each code pairs one phone. If pairing stops after wrong codes, press **New
pairing code**. **Unpair all phones** makes every phone pair again.

The **DeoVR remote API** (port 23554) is for apps made for DeoVR's remote, and
needs no pairing. Both only answer devices on your local network.

## Casting

Phone and computer apps that cast to DLNA devices can play a video in the
headset, as they would on a TV.

1. Turn on **Settings › Remote control › Casting to this headset** (**Casting to
   this PC** in the PC version).
2. Further down the page, press **Make discoverable**. Apps can then find the
   headset for 2 minutes.
3. In your app, cast a video and choose **FramePlayerX** from the list of
   devices. FramePlayerX has to be open, on the same network as your device.
4. The first time, the headset asks about your device. Press **Allow**, and the
   video plays.

Your app can then play, pause, seek and change the volume, and the headset's
own controls work too.

If a video doesn't start, the headset says why. When it gets no answer from
your phone or computer, check that a firewall there or on your router isn't in
the way.

- An app that has found the headset can usually cast again without **Make
  discoverable**. Press it again if FramePlayerX goes missing from the app's
  list: to save power, the headset's Wi-Fi misses most searches otherwise.
- An allowed device casts without another question. **Forget all**, on the same
  page, makes the headset ask again.
- After **Don't allow**, the headset ignores that device until you restart
  FramePlayerX.
- Cast videos don't show in your watch history, and FramePlayerX doesn't
  remember where you stopped.
- HLS streams (`.m3u8` addresses) play too, live ones included, always in the
  best quality they offer. Their subtitles don't show.
- Some videos can't skip, such as live ones and those your app sends as it
  goes. The skip buttons are dimmed then.
- Music and photos can't be cast.

## Language

FramePlayerX comes in English, German, Spanish, French, Polish, Japanese, and
Simplified and Traditional Chinese. It follows the language Steam is set to.
**Settings › General › Language** picks another.

The translations started as machine drafts, so some wording may be wrong or
awkward. You can help:

- **Correct it** on
  [Codeberg Translate](https://translate.codeberg.org/projects/frameplayerx/):
  sign in with a Codeberg account, pick a language and edit its messages. A
  note beside each one says where it shows. "Short" marks a button, chip or
  tab, which should stay about as long as the English.
- **Report it** as a
  [translation problem](https://github.com/remotesojourner/frameplayerx/issues/new?template=translation.yml),
  with the language, where it shows and the wording you'd expect.

## Troubleshooting

### Getting help

Ask on [Discord](https://discord.gg/tDZRuZDY7d), or
[report a problem on GitHub](https://github.com/frankyfife/frameplayerx_ff/issues).
**Settings › About** has links to both. You can also email us from
[the website](https://frameplayerx.org.uk/#help).

**Send diagnostics first:** press **Send diagnostics** in **Settings › About**
and write what went wrong. You get a reference, such as D-142, to give when you
ask. If FramePlayerX froze, send them before you restart it.

**After a crash**, the next start asks whether to send a crash report.

Both go to FramePlayerX's developers, as a private issue on GitHub. They hold
the versions, the log and, for diagnostics, your settings. The names of your
videos, files and folders, your servers' addresses and any passwords are
replaced by placeholders. **Show the report** shows exactly what would be sent,
and nothing is sent unless you choose to.

### A video stutters

Turn on **Performance overlay** in Settings › General. It starts to your left,
and you can move it with the grip. Amber marks trouble.

| Row | What it shows | If it's amber or low |
|---|---|---|
| Display | Frames drawn against the display's rate | The headset can't draw fast enough: lower the [display settings](#display) |
| Video | Frames shown against the video's own rate, dropped frames and stalls | See the decoder and the buffer |
| Decoder | Hardware or software, and the format | The video plays [in software](#when-a-video-isnt-decoded-in-hardware) |
| Buffer | Seconds of video read ahead | The source or your network isn't keeping up |
| Network | How fast data arrives, and failed requests | With a full buffer, a low number is normal |
| Last skip | How long the last skip took to show a picture | The source is slow to answer |
| CPU, GPU | How busy and how hot they are | The headset is slowing down to cool off |
| Memory | How much is in use | |

### Messages

- **"Is SteamVR running?"** Start FramePlayerX from the Steam library, not from
  a desktop terminal.
- **"Waiting for your headset"**, in the window on a PC: open Steam Link on the
  headset and connect it to that PC.
- **"Check that SteamVR is installed…"**, on a PC: SteamVR didn't start, or
  another program is set to run VR apps in its place. Start SteamVR by itself to
  see whether it works, and make it the current OpenXR runtime in its settings.
- **"… has signed this headset out"** Jellyfin ended your Quick Connect
  sign-in, as when your password changes. Edit the source with the pencil under
  **Sources**, press *Clear* next to Quick Connect, then *Get pairing code*.

### Where files are kept

On Windows [they are elsewhere](#whats-different-on-a-pc).

| File | What it is |
|---|---|
| `~/.local/share/frameplayerx/frameplayerx.log` | The log of this run. `frameplayerx.log.old` is the run before, the one to look at after a crash |
| `~/.config/frameplayerx/settings.json` | Your settings. Delete it to start afresh |
| `~/.config/frameplayerx/sources.json` | Your sources and their passwords, readable only by you |
