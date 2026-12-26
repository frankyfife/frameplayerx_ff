<div align="center">

<img src="assets/logo.svg" alt="FramePlayerX Logo" width="160" />

# FramePlayerX

[![Stars](https://img.shields.io/github/stars/frankyfife/frameplayerx_ff?style=for-the-badge&label=stars&color=D6A102)](https://github.com/frankyfife/frameplayerx_ff/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/frankyfife/frameplayerx_ff?sort=semver&style=for-the-badge&label=release&color=5DA3A6)](https://github.com/frankyfife/frameplayerx_ff/releases/latest)
[![Latest Beta](https://img.shields.io/github/v/release/frankyfife/frameplayerx_ff?include_prereleases&sort=date&style=for-the-badge&label=beta&color=8B6BB7)](https://github.com/frankyfife/frameplayerx_ff/releases)
[![Build](https://img.shields.io/github/actions/workflow/status/frankyfife/frameplayerx_ff/ci.yml?branch=main&event=push&style=for-the-badge&label=build)](https://github.com/frankyfife/frameplayerx_ff/actions/workflows/ci.yml)

[![GitHub Sponsors](https://img.shields.io/badge/sponsor-30363D?style=for-the-badge&logo=GitHub-Sponsors&logoColor=EA4AAA)](https://github.com/sponsors/remotesojourner)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-F16061?style=for-the-badge&logo=ko-fi&logoColor=white)](https://ko-fi.com/remotesojourner)

A VR video player for the Valve Steam Frame. It plays flat, 180°, 360° and fisheye videos, in 2D or 3D, from the headset, a microSD card, a USB drive or a media server. It runs standalone on the headset, where it plays 8K video smoothly with the display at 120 Hz, or on a Windows or Linux PC through SteamVR, which streams it to the headset.

<a href="https://frameplayerx.org.uk/"><img src="assets/website-button.svg" alt="Website: frameplayerx.org.uk" width="220" /></a>&nbsp;&nbsp;
<a href="https://discord.gg/tDZRuZDY7d"><img src="assets/discord-button.svg" alt="Discord: join the server" width="220" /></a>

</div>

> **This is a fork** of [remotesojourner/frameplayerx](https://github.com/remotesojourner/frameplayerx) that adds OneDrive as a source. Its releases, in-app updates and install links are this repository's own, signed with its own key; the original's are not affected. It sends no crash reports or diagnostics.

---

## Features

- **Video formats**: flat, 180°, 360° and fisheye videos in 2D or 3D, 3D Blu-rays and MV-HEVC 3D films, in MP4, MKV and most other files, with the format detected automatically
- **Hardware decoding**: HEVC, H.264 and AV1 up to 8K on the Frame's own video decoder, or on your PC's graphics card with the PC version
- **Performance**: 8K 60 fps video, including 10-bit, at full frame rate with the display at 120 Hz, eye-tracked foveated rendering and the CPU almost idle
- **HDR**: HDR10, HLG and Dolby Vision, tone mapped for the Frame's display
- **Virtual cinemas**: a classic cinema, a luxury one with recliners, a den high over Manhattan and an open-air cinema under the stars, with lights that dim when the film starts
- **Your videos**: play from the headset, a microSD card, a USB drive, a network share, OneDrive, Jellyfin, Emby, Plex, or any server with a DeoVR feed or HereSphere API, cast from phone and PC apps that support DLNA, or download videos to watch offline
- **Watch history, Up next and playlists**: resume where you left off, skip intros and credits, continue to a series' next episode, and queue videos from any source
- **Sound**: virtual surround sound for 5.1 and 7.1 videos, clearer dialogue and quieter loud scenes
- **Subtitles**: SRT, ASS, WebVTT, Blu-ray, DVD and more, built into the video, from a separate file or from OpenSubtitles, with a size, position and timing you can change
- **Adjustments**: change the position, depth, exposure and colours of each video, and watch lying down with the screen following your head
- **Passthrough**: see your room around a flat screen, around the people in passthrough videos, or in place of a green or blue screen
- **Controls**: use the controllers, a gamepad, a keyboard, a mouse, a media remote or your phone, and choose what the buttons and keys do
- **Hands-free**: point with your head, or use your hands with a third-party hand tracking app
- **Languages**: the app, on-screen keyboard and phone remote in eight languages
- **No FramePlayerX account or tracking**: it connects only to the servers and services you set up or use, and to check for updates

Every feature, in more detail, is on the website's [Features page](https://frameplayerx.org.uk/features).

---

## Requirements

| Requirement | Notes |
|---|---|
| Valve Steam Frame | Developer Mode only to install with Frame Control or a PC |
| A PC (Windows, macOS or Linux) | Optional: to install from a PC, or to run the [PC version](docs/USER-GUIDE.md#on-a-pc) with Windows or Linux and SteamVR |
| Media server | Optional: Jellyfin, Emby or Plex, a DeoVR feed or HereSphere API, a NAS share, an SFTP server, OneDrive, WebDAV or DLNA |

---

## Quick Start

<p align="center">
  <a href="https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/Install-FramePlayerX.desktop"><img src="assets/install-button.svg" alt="Install in Desktop Mode" width="240" /></a>
</p>

1. **Install FramePlayerX** with one of the buttons above, or from a terminal:

   - **Desktop Mode, on the headset**: open this page in the headset's browser, press **Desktop Mode** to download the installer, then open `Install-FramePlayerX.desktop` from your Downloads folder and confirm that you trust it. Or open Konsole and paste this instead:

     ```bash
     curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash
     ```

   - **Frame Control, from a PC**: turn on Developer Mode (Steam Settings › System › Developer Mode), pair the headset once with [Frame Control](https://github.com/saphid/frame-control), then paste the `frame-control://` link from the [user guide](docs/USER-GUIDE.md#with-frame-control) into your PC's browser.

   - **`frameplayerx-install`, from a PC's terminal**: turn on Developer Mode, and download `frameplayerx-install` for your PC from the [latest release](https://github.com/frankyfife/frameplayerx_ff/releases/latest). Open Steam Settings › Developer › Pair new host on the headset, keep it showing, and run:

     ```bash
     frameplayerx-install pair 192.168.0.68    # once, with the headset's IP address
     frameplayerx-install                      # installs the latest release
     ```

   - **The PC version, on a PC with SteamVR**: on Windows, download and run [`FramePlayerX-Setup.exe`](https://github.com/frankyfife/frameplayerx_ff/releases/latest/download/FramePlayerX-Setup.exe). On Linux, run the `curl` command above in a terminal. See [Windows PC](docs/USER-GUIDE.md#windows-pc) and [Linux PC](docs/USER-GUIDE.md#linux-pc).

2. **Start it** from the Steam library on the headset, or from the Start or app menu on a PC. The videos on the headset or PC are under **On this device**; add a folder, a network share or a media server under **Sources › Add source**.

To update later, open **Settings › Updates**. To remove it again, see [Uninstall](docs/USER-GUIDE.md#uninstall) in the user guide.

---

## Documentation

| Guide | What's in it |
|---|---|
| [User guide](docs/USER-GUIDE.md) ([on the website](https://frameplayerx.org.uk/guide)) | Installing, adding your videos, watching and adjusting them, and what to do when something goes wrong |
| [Developer guide](docs/DEVELOPMENT.md) ([on the website](https://frameplayerx.org.uk/developers)) | Building and testing, running without a headset, how the code fits together, and releasing |
| [Contributing](CONTRIBUTING.md) | What to do before opening a pull request |

---

## Help translate

FramePlayerX comes in English, German, Spanish, French, Polish, Japanese, and Simplified and Traditional Chinese. All but English started as machine drafts, so some wording is likely to be wrong or awkward, and corrections are welcome.

- **Correct or translate** on [Codeberg Translate](https://translate.codeberg.org/projects/frameplayerx/), with no Git needed: sign in with a Codeberg account, pick a language and edit its messages. A note beside each message says where it shows; "Short" marks a button, chip or tab, which should stay about as long as the English.
- **Report a mistake** without translating: open a [Translation problem](https://github.com/remotesojourner/frameplayerx/issues/new?template=translation.yml) issue.
- **Add a language**: start it on Codeberg Translate, or ask in an issue. The interface can't show right-to-left languages (Arabic, Hebrew) or scripts that need shaping (Thai, Hindi and other Indic scripts) yet.

---

## Technology Stack

| Component | Technology |
|---|---|
| Language | Rust |
| VR | OpenXR, talking to the runtime directly |
| Graphics | Vulkan through [ash](https://github.com/ash-rs/ash), drawing videos straight from the decoder's buffers, with foveated rendering guided by eye tracking |
| Interface | [egui](https://github.com/emilk/egui), with the [Inter](https://rsms.me/inter/) font and [Phosphor](https://phosphoricons.com/) icons |
| Subtitles | [cosmic-text](https://github.com/pop-os/cosmic-text), and [libass](https://github.com/libass/libass) for ASS |
| Video | [FFmpeg](https://ffmpeg.org/) 7.1, the Frame's V4L2 hardware decoder, Vulkan Video and Direct3D 11 on PCs, and [dav1d](https://code.videolan.org/videolan/dav1d) for AV1 in software |
| Audio | ALSA or PulseAudio's client library, into PipeWire, and WASAPI on Windows |
| Storage | SQLite (videos, watch history, adjustments), JSON settings |
| Builds | `cargo zigbuild` for Linux, on ARM64 and x86-64, against glibc 2.28, and Microsoft's compiler and [Inno Setup](https://jrsoftware.org/isinfo.php) for Windows |

---

## License

FramePlayerX is licensed under the [Apache License, Version 2.0](LICENSE). It's a modified version of FramePlayer by yellkell; see [NOTICE](NOTICE). Bundled third-party libraries and fonts keep their own licences, and the controller pictures are renders of Valve's Steam Frame controller models; see [packaging/licenses](packaging/licenses/THIRD-PARTY.txt).

FramePlayerX is an independent project, not affiliated with or endorsed by Valve. Steam and Steam Frame are trademarks of Valve Corporation.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in FramePlayerX by you shall be licensed under the Apache License, Version 2.0, without any additional terms or conditions.

---

## Credits

FramePlayerX began as a fork of [FramePlayer](https://github.com/yellkell/frameplayer) by [yellkell](https://github.com/yellkell), who created the original player and released it as open source. Thank you, yellkell, for the work this project is built on.

### Acknowledgements

- [FFmpeg](https://ffmpeg.org) and [dav1d](https://code.videolan.org/videolan/dav1d) decode the video, and the libraries and fonts in [Technology Stack](#technology-stack) do much of the rest. FramePlayerX uses code of FFmpeg licensed under the LGPL 2.1 or later; where to download its source, and every bundled component with its licence, is in [packaging/licenses](packaging/licenses/THIRD-PARTY.txt)
- How virtual surround reaches each ear comes from the [SADIE II database](https://www.york.ac.uk/sadie-project/database.html) (University of York, Apache 2.0)
- HDR tone mapping is modelled on [mpv](https://mpv.io)'s: the BT.2390 curve, fitted to each scene's measured peak
- [Frame Control](https://github.com/saphid/frame-control) by saphid installs FramePlayerX from a PC, and FramePlayerX's install links follow its format
- The den's sofa is [Couch Sofa](https://sketchfab.com/3d-models/couch-sofa-4c21287f43c24e91a79f983dab90f771) by [Pixion](https://sketchfab.com/pixion), its coat is [Wool Coat](https://sketchfab.com/3d-models/wool-coat-216b5f7332b5475099c930c29acf9f37) by [3DECraft](https://sketchfab.com/3DECraft) and its hat and scarf are from [Hanger with hat and scarf](https://sketchfab.com/3d-models/hanger-with-hat-and-scarf-fed658f0bdca4f6c9aca90d42522fa11) by [Farkhad](https://sketchfab.com/farik2311), all licensed under [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/); the city through its window is [Carol M. Highsmith](https://www.loc.gov/pictures/item/2011636102/)'s photograph of Midtown Manhattan at night (Library of Congress, public domain); the photographs on its wall are Alfred Stieglitz's *The Flatiron* and *The Street, Fifth Avenue* ([Art Institute of Chicago](https://www.artic.edu/), CC0); and the rest of its furniture, its plants and the dawn in its print are from [Poly Haven](https://polyhaven.com/) and its floor, walls, rug and marble from [ambientCG](https://ambientcg.com/), all CC0
- The park's picnic things and the photograph its far trees are cut out of are from [Poly Haven](https://polyhaven.com/) and its grass from [ambientCG](https://ambientcg.com/), all CC0; its food van is lettered in [Limelight](https://fonts.google.com/specimen/Limelight) and [Amatic SC](https://fonts.google.com/specimen/Amatic+SC) (OFL)
- Reading hardware-decoded frames straight from the decoder's buffers, without copying them, follows [VideoFrameVR](https://github.com/seaweeduk/VideoFrameVR)'s approach ([#122](https://github.com/remotesojourner/frameplayerx/pull/122))
- The Luxe cinema's recliners are [Recliner Brown_Leather](https://sketchfab.com/3d-models/recliner-brown-leather-4e3e06cf74fe48c8b7472a3549f6b5d2) by [Puneet Sharma](https://sketchfab.com/Eshi_Nito), licensed under [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/)
- The videos in the screenshots are [a ride through the Alps](https://www.youtube.com/watch?v=57bicze2rFU) by ImRidingNow ([CC BY](https://creativecommons.org/licenses/by/3.0/), cut and turned); [Sintel](https://durian.blender.org/), [Big Buck Bunny](https://peach.blender.org/) and [Tears of Steel](https://mango.blender.org/) (CC BY 3.0), [Spring](https://studio.blender.org/films/spring/) and [Cosmos Laundromat](https://studio.blender.org/films/cosmos-laundromat/) (CC BY 4.0), © Blender Foundation; and panoramas from [Poly Haven](https://polyhaven.com/) (CC0)
- The passthrough mask format, the DeoVR remote API, the DeoVR feed and the HereSphere API come from those players; FramePlayerX implements them so the videos, servers and phone apps made for them work with it

---

## Screenshots

| Home | Player |
| :---: | :---: |
| ![Home screen](assets/screenshots/home-watched.png) | ![The control bar over a 360° video](assets/screenshots/player.jpg) |
| **Cinema: the Luxe** | **Cinema: the Classic** |
| ![Leather recliners under neon lights](assets/screenshots/cinema-luxe.jpg) | ![Red velvet seats and wall lamps](assets/screenshots/cinema-classic.jpg) |
| **Cinema: the Den** | **Cinema: the Park** |
| ![A living room high over Manhattan at night](assets/screenshots/cinema-den.jpg) | ![A picnic blanket before an open-air screen under the stars](assets/screenshots/cinema-park.jpg) |
| **Video library** | **Jellyfin server** |
| ![Video library](assets/screenshots/library.png) | ![Jellyfin server](assets/screenshots/jellyfin.png) |
| **Up next queue** | **Controller settings** |
| ![Up next queue](assets/screenshots/up-next.png) | ![Controller settings](assets/screenshots/settings-controller.png) |

| On the headset, or from your PC |
| :---: |
| ![A PC screen and a VR headset showing the same ride through the Alps, with light running from the PC to the headset](assets/screenshots/pc.jpg) |

---

## A Note on AI

This project was built with extensive help from [Claude Code](https://claude.com/claude-code).
