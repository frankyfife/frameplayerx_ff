FramePlayerX — a VR video player for PC and the Valve Steam Frame
================================================================

Needs Windows 10 or 11, SteamVR, and a headset connected to the PC: a
Steam Frame through Steam Link.

1. If you unzipped it, move this folder to where it can stay, such as
   C:\Users\<you>\AppData\Local\Programs. In-app updates need a folder you
   can write to, which Program Files isn't.
2. Run frameplayerx.exe. It starts SteamVR if it isn't running. To open a
   video straight away, drop it on frameplayerx.exe, or run:
   frameplayerx.exe VIDEO
   On a PC with two graphics chips it first asks which one to use.
3. Connect the headset with Steam Link, if it isn't yet.

A small window opens on the PC. While it is in front, the PC's keyboard and
mouse control the player in the headset. Closing it closes the player.

Files
  frameplayerx.exe    the player
  *.dll               FFmpeg 7.1.1 + dav1d 1.5.3, libass 0.17.5 + FriBidi
                      1.0.18 (LGPL / BSD / ISC), see licenses\
  VERSION             installed version
  LICENSE, NOTICE     FramePlayerX itself: Apache License 2.0

Your data
  Settings:   %APPDATA%\frameplayerx\settings.json
  Sources:    %APPDATA%\frameplayerx\sources.json (passwords)
  Library:    %LOCALAPPDATA%\frameplayerx
  Log:        %LOCALAPPDATA%\frameplayerx\frameplayerx.log (last run: .log.old)

Videos on the PC are under On this device. Haptic scripts (.funscript) are
found next to a video or in %LOCALAPPDATA%\frameplayerx\Interactive.

User guide: https://github.com/frankyfife/frameplayerx_ff/blob/main/docs/USER-GUIDE.md
