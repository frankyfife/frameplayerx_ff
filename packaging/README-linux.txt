FramePlayerX — a VR video player for PC and the Valve Steam Frame
================================================================

Needs a 64-bit PC with Linux, SteamVR from Steam, and a headset connected to
the PC: a Steam Frame through Steam Link.

1. Move this folder to where it can stay and you can write to, such as your
   home folder. Not into ~/.local/share: the player keeps its library in a
   folder of the same name there.
2. Run ./frameplayerx.sh. It starts SteamVR if it isn't running. To open a
   video straight away, run: ./frameplayerx.sh VIDEO
   On a PC with two graphics chips it first asks which one to use.
3. Connect the headset with Steam Link, if it isn't yet.

Or let the installer do it, which also adds the player to your app menu:
  curl -fsSL https://raw.githubusercontent.com/frankyfife/frameplayerx_ff/main/tools/frame-desktop-install/install.sh | bash

A small window opens on the PC. While it is in front, the PC's keyboard and
mouse control the player in the headset. Closing it closes the player.

Graphics drivers
  Your graphics card decodes the video when its driver can:
  NVIDIA      NVIDIA's own driver, not Nouveau
  AMD         Mesa 25.3 or later, RX 7000 series, Radeon 700M or newer.
              Fedora's Mesa leaves out H.264 and HEVC; RPM Fusion's
              mesa-vulkan-drivers-freeworld has them.
  Without one the processor decodes it, which 8K may be too much for.

Chinese, Japanese and Korean text
  Needs the Noto Sans CJK fonts. Fedora's own show thin letters;
  google-noto-sans-cjk-fonts has normal ones.

Files
  frameplayerx        the player
  frameplayerx.sh     launcher (sets up lib/)
  icon.png            its icon, for the app menu
  lib/                FFmpeg 7.1.1 + dav1d 1.5.3, libass 0.17.5 + FriBidi 1.0.18
                      (LGPL / BSD / ISC), see licenses/
  VERSION             installed version
  LICENSE, NOTICE     FramePlayerX itself: Apache License 2.0

Your data
  Settings:   ~/.config/frameplayerx/settings.json
  Sources:    ~/.config/frameplayerx/sources.json (passwords; owner-only)
  Library:    ~/.local/share/frameplayerx/
  Log:        ~/.local/share/frameplayerx/frameplayerx.log (last run: .log.old)

Videos on the PC are under On this device. Haptic scripts (.funscript) are
found next to a video or in ~/.local/share/frameplayerx/Interactive.

User guide: https://github.com/frankyfife/frameplayerx_ff/blob/main/docs/USER-GUIDE.md
