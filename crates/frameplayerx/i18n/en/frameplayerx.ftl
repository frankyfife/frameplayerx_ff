# FramePlayerX, in English: the messages every other language translates.
# A comment says where a message shows; "short" means a button, chip or tab,
# so keep it about as long as the English.

## Words on buttons across the app

# Short.
common-change = Change
# Short.
common-done = Done
# Short.
common-clear = Clear

## Sizes

size-mb = { $n } MB
size-gb = { $n } GB

## The bar at the top of the browse panel

# Short: a tab.
nav-home = Home
# Short: a tab.
nav-history = Watch history
# Short: a tab.
nav-playlists = Playlists
# Short: a tab.
nav-sources = Sources
# Short: a tab.
nav-settings = Settings

## Settings: the tabs on the left

# Short: a tab.
settings-general = General
# Short: a tab.
settings-playback = Playback
# Short: a tab.
settings-video-position = Video position
settings-picture = Picture
# Short: a tab.
settings-sound = Sound and subtitles
# Short: a tab.
settings-passthrough = Passthrough
# Short: a tab.
settings-controller = Controller
# Short: a tab.
settings-haptics = Haptics
# Short: a tab.
settings-remote = Remote control
# Short: a tab.
settings-updates = Updates
# Short: a tab.
settings-about = About

## Settings › General

settings-language = Language
# Under Language when it follows Steam: $language is that language, named in itself.
settings-language-automatic = Automatic: { $language }
# Short: a chip, the choice that follows Steam's language.
settings-language-automatic-chip = Automatic
settings-language-desc = Automatic follows the language Steam is set to.
# Under Language: the on-screen keyboard's language, picked like the interface's.
settings-keyboard = Keyboard
settings-keyboard-desc = Automatic follows the language above. Hold a letter for its accents.
settings-interface-size = Interface size
settings-interface-size-desc = Text and buttons on every panel.
settings-clock-24-hour = 24-hour clock
settings-clock-24-hour-desc = The time as 22:05 instead of 10:05 PM.
settings-follow = Screen follows you
settings-follow-desc = Flat videos and the menus stay in front of you as you turn, lie back or roll onto your side.
# In place of the line above while the switch can't be used.
settings-follow-head = Off while you point with your head, as the menus have to stay still.
settings-haptic-devices = Haptic devices
settings-haptic-devices-desc = Sync connected haptic devices with videos that have scripts.
settings-display = Display
settings-refresh-rate = Refresh rate
settings-refresh-rate-desc = 120 Hz shows 24, 30 and 60 fps video evenly. A lower rate gives each frame more time and saves battery.
settings-render-resolution = Render resolution
settings-render-resolution-desc = Pixels across each eye's picture. Higher is sharper and shimmers less, and works the GPU harder.
settings-foveation = Foveated rendering
settings-foveation-desc = Less detail where you aren't looking, following your eyes, so high resolutions keep up. High gives up more.
# Short: a chip.
foveation-off = Off
# Short: a chip.
foveation-low = Low
# Short: a chip.
foveation-high = High
settings-anti-shimmer = Anti-shimmer
settings-anti-shimmer-desc = Fine detail and small text on a flat screen sparkle less as you move your head. A little softer, with more GPU work.
settings-thumbnails = Thumbnails
settings-make-thumbnails = Make thumbnails
settings-make-thumbnails-desc = For videos whose server has no picture: a frame of the video, made on the headset while nothing plays.
# In place of the line above on a PC.
settings-make-thumbnails-desc-pc = For videos whose server has no picture: a frame of the video, made on your PC while nothing plays.
settings-resume-frames = Show where you left off
settings-resume-frames-desc = A video you stopped part way shows the frame where you stopped.
settings-image-cache = Image cache
settings-image-cache-desc = Pictures from your servers are kept on the headset up to this size.
# In place of the line above on a PC.
settings-image-cache-desc-pc = Pictures from your servers are kept on your PC up to this size.
settings-diagnostics = Diagnostics
settings-hardware-decoding = Hardware video decoding
settings-hardware-decoding-desc = Recommended: smooth 8K. Turn off only to rule out a decoder problem.
# A switch: does what the button Free decoder (decoder-pill-free) does.
settings-free-decoder = Free decoder automatically
settings-free-decoder-desc = When Steam's browser keeps a video from playing in hardware, restart that helper without a press. Steam redraws its window.
settings-perf-overlay = Performance overlay
settings-perf-panel-desc = Why a video might stutter: frames drawn and shown, the decoder, the buffer and network, CPU, GPU and memory. Squeeze a grip on it to move it.

## Settings: the other tabs

# Short: the controller's trigger.
settings-trigger = Trigger
settings-trigger-desc = Click; on empty space, show or hide the controls
settings-grip-trigger = Hold grip + trigger
settings-grip-trigger-desc = Swing the picture, or a panel you hold, round you, tilting it to face you
settings-grip-panel = Grip on a panel or flat screen
settings-grip-panel-desc = Move it round you and straight up or down (a screen while the controls show)
settings-grip-corner = Grip on a flat screen's corner
settings-grip-corner-desc = Make the screen bigger or smaller (while the controls show)
settings-holding-stick = Thumbstick while holding
settings-holding-stick-desc = Forward / back pushes the panel or picture away or brings it closer
settings-both-grips = Both grips
# What holding both grips does.
settings-both-grips-desc = Recenter
settings-pointing-menu = Pointing at a menu
settings-pointing-menu-desc = Thumbstick left / right pages it, up / down scrolls it
settings-pointing-slider = Pointing at a slider
settings-pointing-slider-desc = Thumbstick left / right moves it one step
settings-reset-controls = Reset to defaults
settings-resume = Resume where I left off
settings-resume-desc = Videos start again from the last position.
settings-seek-step = Thumbstick seek
settings-seek-step-hold-desc = How far one push of the thumbstick jumps. Holding it moves along the seek bar instead.
settings-auto-hide = Hide controls after
settings-auto-hide-desc = While playing, without moving the pointer.
settings-seek-previews = Seek bar previews
settings-seek-previews-live-desc = Pointing along the seek bar shows a picture of that moment: the server's own where Jellyfin, Emby, Plex or a DeoVR feed has made them, else one FramePlayerX takes from the video.
settings-skip-intros = Skip intros automatically
settings-skip-intros-desc = Where Jellyfin, Emby or Plex marks a video's intro. Go back into it to watch it.
settings-default-format = Default format
settings-default-format-desc = For videos whose file, name and shape say nothing about their format. 16:9, 4:3 and scope movies start flat on their own.
settings-fisheye-presets = Fisheye presets
settings-fisheye-presets-desc = The angles offered under Fisheye lens. Add one from a fisheye video's Fisheye lens settings; press one here to remove it.
# Before the fisheye presets: the angle a video gets when Fisheye is picked for it.
settings-fisheye-start = Fisheye starts at
settings-video-position-desc = Where videos start. A video you adjust in the player keeps its own.
# Settings › Video position, beside Put back: "this panel" is the browse panel it is on.
settings-placement-desc = Where a flat screen, the control bar, the adjust panel, this panel and the performance overlay start.
settings-picture-desc = How videos look until you adjust them. A video you adjust in the player keeps its own.
adjust-preset-rename = Rename
adjust-preset-delete = Delete
adjust-preset-delete-confirm = Delete it?
settings-flat-videos = Flat videos
settings-screen-distance = Screen distance
settings-screen-width = Screen width
settings-screen-width-desc = Its longer side: a portrait video's height.
settings-screen-height = Screen height
settings-screen-curvature = Screen curvature
settings-crop-bars = Crop black bars
settings-crop-bars-desc = A video with black bars gets a screen of its own shape. If the picture or subtitles reach into the bars, the screen opens out to fit them.
settings-vr-videos = 180° and 360° videos
settings-all-videos = All videos
settings-height = Height
settings-height-desc = Raise or lower yourself in videos without their own.
settings-background = Background
settings-background-desc = Around flat videos and the menus. Your room replaces it while it shows.
settings-background-menus-desc = Around the menus and videos that aren't flat. Your room replaces it while it shows.
settings-screen-glow = Screen glow
settings-screen-glow-desc = Lights the background round a flat video with the colours at the picture's edges, as they change.
settings-glow-brightness = Brightness
settings-glow-spread = Spread
# Short: a chip. The video follows Settings › Video position.
background-use-global = Use global
# Short: a chip.
background-colour = Colour
# Short: a chip. A traditional cinema room: walnut panels, red seats.
background-classic = Classic
# Short: a chip. A modern cinema room with neon lights and leather recliners.
background-luxe = Luxe
background-den = Den
background-park = Park
# Short: a chip. A night sky with northern lights over a dark floor.
background-aurora = Aurora
background-aurora-desc = A tiled platform at your real floor's height, floating in a starry night sky with northern lights all round the horizon, round flat videos and the menus. A screen stays just above the floor. Your room replaces it while it shows.
settings-background-others-desc = The colour round 180° and 360° videos.
background-room-desc = Around flat videos as they play. Your room replaces it while it shows.
settings-dimming = Dimming
settings-dimming-both-desc = For every video that plays with the aurora or in a cinema. If you dim your room, that takes the same time.
settings-lights-playing = Lights while playing
settings-lights-playing-desc = How much of the aurora's or the cinema's light stays on while a video plays. At 0% even the stars and the exit signs go out, and only the screen shows.
settings-dimming-time = Dimming time
settings-dimming-time-desc = How long the lights take to go down when a video starts. They still come up quickly when you pause.
# Short: a chip.
background-black = Black
# Short: a chip.
background-dark-grey = Dark grey
# Short: a chip.
background-grey = Grey
# Short: a chip.
background-navy = Navy
settings-sound-heading = Sound
settings-volume = Volume
settings-clearer-dialogue = Clearer dialogue
settings-clearer-dialogue-desc = Voices stand out more. High changes the mix more.
# Short: one of Clearer dialogue's three keys.
dialogue-off = Off
# Short: one of Clearer dialogue's three keys.
dialogue-low = Low
# Short: one of Clearer dialogue's three keys.
dialogue-high = High
settings-softer-loud = Softer loud scenes
settings-softer-loud-desc = Loud scenes play quieter while voices stay as loud.
settings-virtual-surround = Virtual surround
settings-virtual-surround-desc = 5.1 and 7.1 sound comes from speakers that stay in place as you turn your head.
settings-cinema-speakers = Cinema speakers
settings-cinema-speakers-desc = In a cinema, they stand behind the screen and along the walls, so each row sounds different.
settings-bass = Bass
settings-bass-desc = How loud the bass channel of 5.1 and 7.1 sound plays.
settings-audio-language = Audio language
# Short: a chip, the audio track the video starts with by itself.
settings-audio-language-own = Video's default
settings-audio-language-desc = The audio a video starts with, when it has a track in this language. Commentary and audio description are skipped.
# Under the languages to pick for audio and for subtitles.
settings-track-language-automatic-desc = Automatic follows the app's language, or Steam's when the app's is automatic too.
settings-audio-device = Audio device
settings-audio-device-desc = Automatic plays through the device SteamOS is using. Any other you pick is used whenever it's connected.
# In place of the line above on a PC.
settings-audio-device-desc-pc = Automatic plays through the device your PC is using. Any other you pick is used whenever it's connected.
# Under the audio devices while the one picked is not there. $device is its name.
settings-audio-device-away = { $device } isn't connected, so the sound plays through the device SteamOS is using.
# In place of the line above on a PC.
settings-audio-device-away-pc = { $device } isn't connected, so the sound plays through the device your PC is using.
# A slider: how much earlier or later the sound of every video plays.
settings-audio-timing = Audio timing
settings-audio-timing-desc = Move every video's sound earlier (−) or later (+). Bluetooth headphones that lag need it earlier.
settings-subtitles = Subtitles
settings-subtitles-off-desc = Videos start without subtitles.
settings-subtitles-automatic-desc = Subtitles in your language when a video's audio is in another one, forced subtitles for the parts in another language, and a subtitle file named like the video.
settings-subtitles-always-desc = Subtitles in your language whenever a video has them.
settings-subtitle-depth = Subtitle depth
settings-subtitle-depth-desc = How far away subtitles float.
settings-subtitle-size = Subtitle size
settings-subtitle-size-desc = How big subtitles look, at any depth.
settings-subtitle-height = Subtitle height
settings-subtitle-height-desc = How far above or below the middle of the picture subtitles sit.
settings-subtitle-colour = Subtitle colour
# Under the subtitle colour: what it applies to.
subtitle-colour-desc = For text subtitles: styled and picture subtitles keep their own colours.
# Colours offered for subtitles.
colour-white = White
colour-yellow = Yellow
colour-green = Green
colour-cyan = Cyan
settings-your-room = Your room
settings-show-room = Show your room
settings-show-room-desc = Around flat videos and the menus.
settings-dim-room = Dim your room
settings-dim-room-desc = How much darker it gets round a flat video while it plays. It comes back when you pause.
settings-show-room-unavailable = This headset's runtime doesn't offer passthrough to apps.
settings-passthrough-videos = Passthrough videos
settings-passthrough-videos-desc = Global settings. Each video can be individually adjusted and will save its adjustments.
settings-devices = Devices
settings-device-not-connected = Not connected
settings-device-connecting = Connecting…
# Short: a tooltip.
settings-device-remove = Remove
settings-add-device = Add device
settings-reconnect-all = Reconnect all
settings-timing-range = Timing and range
settings-timing-offset = Timing offset
settings-timing-offset-desc = Move strokes earlier (−) or later (+).
settings-speed-limit = Speed limit
settings-vibration = Strokes as vibration
settings-vibration-desc = For devices that only vibrate.
settings-remotes = Remotes
settings-web-remote = Phone and browser remote
settings-web-remote-desc = Control playback, find videos and type from your phone.
# Settings › Remote control: a switch. Other devices send videos to the headset.
settings-cast = Casting to this headset
# In place of the line above on a PC.
settings-cast-pc = Casting to this PC
settings-cast-desc = Play videos from phone and computer apps that cast to DLNA devices.
settings-deovr-remote = DeoVR remote API
settings-deovr-remote-desc = Port 23554, for DeoVR-compatible apps.
settings-remotes-local = They only answer devices on your local network.
# Heading over the devices that may cast to the headset.
settings-cast-heading = Casting
settings-cast-find = Let apps find this headset
# In place of the line above on a PC.
settings-cast-find-pc = Let apps find this PC
settings-cast-find-desc = Makes it discoverable for 2 minutes. Apps that have already found it usually don't need this.
settings-cast-discover = Make discoverable
# While it is discoverable. $time is a countdown, such as 1:42.
settings-cast-discoverable = Discoverable for another { $time }. Look for FramePlayerX in your app.
settings-cast-discover-stop = Stop
settings-cast-devices = { $count ->
    [0] No devices allowed yet
    [one] { $count } device allowed
   *[other] { $count } devices allowed
}
# FramePlayerX is the name to look for in the app that casts.
settings-cast-devices-desc = In your app's list of devices, choose FramePlayerX. The headset asks about each new device.
# In place of the line above on a PC.
settings-cast-devices-desc-pc = In your app's list of devices, choose FramePlayerX. You're asked in the headset about each new device.
# Short: a button. Devices allowed before are asked about again.
settings-cast-forget = Forget all
settings-pair = Pair a phone
# Short: a button, shown once pairing stopped: a new code to pair with.
settings-pair-new-code = New pairing code
# Settings › Remote control › Pair a phone, above the web remote's address.
settings-pair-open = On your phone, open
# Between the address and the pairing code.
settings-pair-enter = and enter
# Shown instead of the code once five wrong ones were entered on a phone.
settings-pair-stopped = Pairing stopped after five wrong codes.
# Phone remote pages open now.
settings-pair-phones = { $count ->
    [one] { $count } phone connected
   *[other] { $count } phones connected
}
# Short: a button. Phones paired before have to pair again.
settings-unpair-all = Unpair all phones
settings-no-network = Not connected to a network.
settings-check-updates = Check for updates at start
settings-channel-beta-desc = Gets test versions too, before they are released.
settings-channel-stable-desc = Only finished releases.
settings-channel-stable-on-beta-desc = Only finished releases: this test version stays until a newer one is out.
settings-channel = Channel
# Short: a chip, the release channel.
settings-channel-beta = Beta
# Short: a chip, the release channel.
settings-channel-stable = Stable
settings-dev-build-frame-control = This is a development build: in-app updates are off. Install new versions with Frame Control.
# In place of the line above on a PC.
settings-dev-build-frame-control-pc = This is a development build: in-app updates are off.
settings-update-unknown = Not checked yet
settings-update-checking = Checking…
settings-update-latest = You have the latest version
settings-update-install = Download and install
settings-update-restart-desc = Restart FramePlayerX to use it.
settings-update-restart = Restart now
settings-update-failed = The update failed
# $time is when GitHub takes requests again, as the headset's clock shows it.
settings-update-rate-limited = GitHub is limiting update checks from your network. Try again after { $time }.
settings-update-rate-limited-later = GitHub is limiting update checks from your network. Try again later.
# $folder is where the app was unpacked.
settings-update-in-library = This copy is in { $folder }, the folder that also holds your library, so an update could take the library with it. Install FramePlayerX somewhere else.
settings-update-check = Check now

## Settings: more

# A heading over the controls that can't be changed.
settings-controls-fixed = Always
# A heading in Settings › Controller, and the tooltip of its key in the
# library's top bar.
settings-hands-free = Hands-free navigation
# Under the heading in Settings › Controller.
settings-hands-free-note = Turn it on or off with its key in the top bar, beside Room. Point with your head and rest the dot on a button until its ring fills. The screen and menus stay where they are, and a controller works as soon as you move or press it.
settings-hands-free-hold = Hold time
settings-hands-free-hold-desc = How long the dot rests on a button before it is pressed.
# A tooltip: scrolls the list a page, with hands-free navigation.
hands-free-scroll-up = Scroll up
# A tooltip: scrolls the list a page, with hands-free navigation.
hands-free-scroll-down = Scroll down
# A tooltip: scrolls the row a page, with hands-free navigation.
hands-free-scroll-left = Scroll left
# A tooltip: scrolls the row a page, with hands-free navigation.
hands-free-scroll-right = Scroll right
# Short: a chip, subtitles at the start of a video.
settings-subtitles-off = Off
# Short: a chip, subtitles at the start of a video.
settings-subtitles-automatic = Automatic
# Short: a chip, subtitles at the start of a video.
settings-subtitles-always = Always
settings-your-language = Your language
settings-language-not-set = Not set
# The address field's hint for a serial or network device.
settings-device-hint-tcode = /dev/ttyACM0 or tcp://192.168.1.30:8000
# The address field's hint for The Handy.
settings-device-hint-handy = connection key
# $axes lists the device's axes, as it names them.
settings-device-connected = Connected · axes { $axes }
settings-scripts-found = Scripts are found next to their videos, and in { $folder }
settings-deovr-api-clients = { $count ->
    [one] DeoVR API on port { $port } · { $count } client
   *[other] DeoVR API on port { $port } · { $count } clients
}
settings-update-available = Version { $version } is available
settings-update-installed = Version { $version } is installed

## Settings › About

settings-about-tagline = FramePlayerX { $version } · a native VR video player for the Steam Frame
# In place of the line above on a PC.
settings-about-tagline-pc = FramePlayerX { $version } · a VR video player for your PC and the Steam Frame
settings-about-headset = This headset
# In place of the line above on a PC.
settings-about-headset-pc = This PC
settings-about-settings-file = Settings file
settings-about-log = Log
settings-about-links = Help and support
settings-about-website = FramePlayerX website
settings-about-guide = User guide
settings-about-discord = FramePlayerX on Discord
settings-about-github = FramePlayerX on GitHub
settings-about-issue = Report a problem
settings-about-sponsor = Sponsor FramePlayerX
# Short: a button, under the links.
settings-about-diagnostics = Send diagnostics
# Under Send diagnostics.
settings-about-report-note = To report a problem, send diagnostics first, then choose Bug report on GitHub's form and give the reference you get.
settings-about-licences = Video decoding uses FFmpeg (LGPL 2.1+) and dav1d (BSD), shipped as separate libraries in lib/. Text is set in Inter (OFL) with Phosphor icons (MIT). Licences and the source offer are in the licenses/ folder.
# In place of the line above on a PC.
settings-about-licences-pc = Video decoding uses FFmpeg (LGPL 2.1+) and dav1d (BSD), shipped as separate libraries beside the app. Text is set in Inter (OFL) with Phosphor icons (MIT). Licences and the source offer are in the licenses/ folder.

## Language names, as subtitles and audio tracks name them

language-sq = Albanian
language-ar = Arabic
language-hy = Armenian
language-eu = Basque
language-bn = Bengali
language-bs = Bosnian
language-bg = Bulgarian
language-my = Burmese
language-ca = Catalan
language-zh = Chinese
language-hr = Croatian
language-cs = Czech
language-da = Danish
language-nl = Dutch
language-en = English
language-et = Estonian
language-tl = Filipino
language-fi = Finnish
language-fr = French
language-gl = Galician
language-ka = Georgian
language-de = German
language-el = Greek
language-gu = Gujarati
language-he = Hebrew
language-hi = Hindi
language-hu = Hungarian
language-is = Icelandic
language-id = Indonesian
language-ga = Irish
language-it = Italian
language-ja = Japanese
language-kn = Kannada
language-kk = Kazakh
language-km = Khmer
language-ko = Korean
language-lo = Lao
language-lv = Latvian
language-lt = Lithuanian
language-mk = Macedonian
language-ms = Malay
language-ml = Malayalam
language-mr = Marathi
language-mn = Mongolian
language-ne = Nepali
language-no = Norwegian
language-fa = Persian
language-pl = Polish
language-pt = Portuguese
language-pa = Punjabi
language-ro = Romanian
language-ru = Russian
language-sr = Serbian
language-si = Sinhala
language-sk = Slovak
language-sl = Slovenian
language-es = Spanish
language-sw = Swahili
language-sv = Swedish
language-ta = Tamil
language-te = Telugu
language-th = Thai
language-tr = Turkish
language-uk = Ukrainian
language-ur = Urdu
language-uz = Uzbek
language-vi = Vietnamese
language-cy = Welsh

## The player: control bar, adjust panel, audio and subtitles

# A row of the format list: videos on a flat screen.
format-group-flat = Flat screen
# A row of the format list: fisheye videos.
format-group-fisheye = Fisheye
# A tooltip.
player-change-format = Change the format
# A tooltip.
player-tracks = Audio and subtitles
# A tooltip.
player-browse = Browse
# A tooltip.
player-up-next = Up next
# A button over the video while the intro its server marks plays: jumps past it.
player-skip-intro = Skip intro
# The same while the recap of earlier episodes plays.
player-skip-recap = Skip recap
# The same while the credits play.
player-skip-credits = Skip credits
# After "Up next ·" in the last credits: the next video starts after this many seconds.
player-up-next-in = Plays in { $seconds } s
# A button on the Up next card: starts the next video now.
player-play-now = Play now
# A tooltip on a key that turns on and off: the video playing starts again when it ends.
player-loop-video = Loop this video
# A tooltip on a key that turns on and off: when a video ends, the next in the list plays.
player-autoplay = Autoplay the next video
# A tooltip.
player-speed = Speed
# The time of day ($now) and when the video playing ends at its speed ($end), above the control bar: 22:05  ·  Ends at 23:23.
player-clock-end = { $now }  ·  Ends at { $end }
# Over the battery icon beside the clock: how full the headset's battery is ($percent, 0 to 100).
battery-level = Battery { $percent }%
battery-charging = Battery { $percent }%, charging
# A tooltip on the video's length after the seek bar, which pressing swaps for how much is left: $time is that, as 1:18:45.
player-remaining-tip = Remaining { $time }
# A tooltip on how much of the video is left after the seek bar, which pressing swaps for its length: $time is that, as 1:42:10.
player-duration-tip = Duration { $time }
# A tooltip.
player-unmute = Unmute
# A tooltip.
player-mute = Mute
# A tooltip: skips back.
player-rewind = Rewind
# A tooltip.
player-play = Play
# A tooltip.
player-pause = Pause
# A tooltip: skips ahead.
player-forward = Forward
# On a live stream, or one only sent as it plays: a tooltip, and a toast.
player-no-skipping = This stream can't skip
player-no-other-videos = No other videos in this list
player-first-video = First video in this list
player-last-video = Last video in this list
# A tooltip: closes the video.
player-close = Close
# A tooltip: hides the controls.
player-hide = Hide
# A key below the picture, shown when you look down to it, that brings
# back the hidden controls with hands-free navigation.
player-show-controls = Show controls
# A tooltip: shows your room round the video.
player-room = Room
# A tooltip.
player-room-mask = Room, through the video's mask
# A tooltip: marks where you are.
player-bookmark = Bookmark
# The adjust panel's title, and its button's tooltip.
player-adjust = Adjust
# Short: a tab, and a heading in it.
adjust-format = Format
adjust-passthrough-desc = This video's settings, saved with its adjustments.
adjust-fisheye-lens = Fisheye lens
adjust-field-of-view = Field of view
adjust-field-of-view-hint = A preset sets this. For any other angle, slide it, then + adds that angle to the presets.
# Short: before buttons that set a fisheye lens's field of view.
adjust-lens-presets = Presets
adjust-lens-add-preset = Add to the presets
adjust-presets = Presets
adjust-preset-new = New preset
adjust-preset-new-tip = Saves this video's adjustments, and its format if you picked one, as a preset for any video
adjust-preset-edit = Edit
preset-name = Preset { $n }
adjust-edge-stretch = Edge stretch
adjust-edge-stretch-desc = For a lens that doesn't spread its view evenly: straight lines bend as you look around.
adjust-rim-stretch = Rim stretch
adjust-rim-stretch-desc = Like Edge stretch, but mostly at the very edge of the circle.
adjust-lens-centre = Lens centre
adjust-lens-centre-desc = Where each image circle's centre is, if not in the middle. Point at a slider and push the thumbstick left or right for fine steps.
adjust-screen = Screen
# Short: a slider's name. Which row of the cinema you sit in.
adjust-row = Row
adjust-row-desc = Row 1 is the front row, { $rows } the back row.
adjust-cinema-curvature-desc = 0 is flat. At 1 the screen's edges come 0.8 m towards you.
adjust-distance = Distance
adjust-width = Width
adjust-screen-size = Screen size
adjust-screen-size-desc = How big the screen on the wall is.
adjust-seat-distance-desc = How far you sit from the screen.
screen-size-small = Small
screen-size-medium = Medium
screen-size-large = Large
adjust-curvature = Curvature
adjust-decoder = Decoder
adjust-resolution = Resolution
adjust-placement = Screen and panels
adjust-placement-start-desc = Where a flat screen, the control bar, this panel, the browse panel and the performance overlay start.
adjust-put-back = Put back
# Turning left or right.
adjust-yaw = Yaw
# Tilting up or down.
adjust-pitch = Pitch
# Leaning sideways.
adjust-roll = Roll
adjust-zoom = Zoom
adjust-height-desc = Raise or lower yourself in the scene.
adjust-screen-height-desc = Raise or lower the screen.
adjust-position-hint = Or hold a grip and the trigger and drag the picture; press the thumbstick to undo. Right grip and thumbstick up / down changes your height.
adjust-position-hint-flat = Or grip the picture and move your hand to move the screen round you and straight up or down, or pull the trigger too to swing it; grip a corner to make it bigger or smaller. While you hold it, the thumbstick pushes it away or brings it closer. Press the thumbstick to undo.
adjust-comfort-focus = Comfort focus
adjust-comfort-focus-desc = Keeps what you look at in one piece when you tilt your head or lie down, and softens its depth when it's close.
adjust-depth = Depth
adjust-depth-desc = Eye separation; lower if it's hard to fuse.
adjust-vertical-align = Vertical align
adjust-rotation-align = Rotation align
adjust-in-2d = Show in 2D
adjust-in-2d-desc = Both eyes see the same picture.
adjust-swap-eyes = Swap eyes
adjust-swap-eyes-desc = For left/right swapped files.
adjust-interlaced = Interlaced
adjust-interlaced-desc = For video with comb lines.
adjust-format-3d-blu-ray = A 3D Blu-ray's two eyes are decoded together, so it plays in the format the disc gives.
adjust-exposure = Exposure
adjust-brightness = Brightness
adjust-contrast = Contrast
adjust-saturation = Saturation
# Short: a slider's name. How blue or orange the picture is.
adjust-warmth = Warmth
# Short: a slider's name. How green or pink the picture is.
adjust-tint = Tint
adjust-gamma = Gamma
# Short: a button beside Gamma that sets it as on a TV (a gamma of 2.4), with its tooltip below.
adjust-gamma-tv = TV 2.4
adjust-gamma-tv-tip = TV gamma (BT.1886, 2.4): darker shadows, as on a TV
adjust-sharpen = Sharpen
adjust-save = Save for this video
adjust-keep = Keep for this session
adjust-reset = Reset
# A tooltip: keeps this view at this moment of the video.
adjust-keyframe = Keyframe
adjust-mask-needs-sbs = Only side-by-side videos can carry a mask: set the format to a side-by-side one.
adjust-mask-desc = For videos with a built-in see-through mask. On by itself for _alpha files.
adjust-mask = Use the video's mask
# A few passthrough videos keep a part of the body in a second layer of their mask, so it can be hidden.
adjust-mask-second = Show the mask's second layer
adjust-mask-second-desc = A few videos keep a part of the body in a layer of its own. Off hides that part.
adjust-own-key = Own settings for this video
adjust-own-key-on = Saved with this video. Turn off to use the global settings.
adjust-own-key-off = Using the global settings. Change anything below to adjust this video.
adjust-chroma = Remove the background
adjust-chroma-desc = Makes one colour of the video see-through, so your room shows behind it.
adjust-chroma-desc-dark = Makes one colour of the video see-through. This headset doesn't share passthrough with apps, so it turns dark instead.
adjust-chroma-colour-heading = Background colour
adjust-chroma-colour = Colour
adjust-chroma-found = Found in this video.
adjust-red = Red
adjust-green = Green
adjust-blue = Blue
adjust-fine-tune = Fine-tune
adjust-similarity = Similarity
adjust-similarity-desc = How close to the colour a pixel can be and still disappear.
adjust-edge-softness = Edge softness
adjust-spill = Spill removal
adjust-spill-desc = Takes the background's tint off hair and edges.
adjust-edge-trim = Edge trim
# Cut-out: the person left when the background is made see-through.
adjust-edge-trim-desc = Pulls the edge of the cut-out inwards, to take off a thin line of background.
adjust-no-chapters = No chapters or bookmarks. Bookmark, on the control bar, marks where you are.
adjust-frames-desc = Pauses, and steps one frame back or forward.
# Part of the video repeats, between a start and an end the viewer marks.
adjust-loop-part = Loop a part
adjust-loop-part-desc = Repeats the video between a start and an end you mark.
# $start and $end are times in the video, such as 1:05 and 2:10.
adjust-loop-part-range = Repeats { $start } to { $end }
# Short: a button. The part that repeats starts at the moment playing.
adjust-loop-part-start = Start here
# Short: a button. The part that repeats ends at the moment playing.
adjust-loop-part-end = End here
adjust-loop-part-stop = Stop repeating
adjust-chapters-heading = Chapters and bookmarks
# A tooltip: plays from this chapter.
adjust-chapter-go = Go
adjust-bookmark-remove = Remove bookmark
# Short: the title of the list of the file's video tracks, when it has several.
tracks-video = Video
# A video track with no title or language.
tracks-video-track = Track { $number }
# Short: a column's title.
tracks-audio = Audio
tracks-no-audio = No audio
# After an audio track's name: it is spatial (ambisonic) sound.
tracks-spatial = {" · spatial"}
# Short: no audio or subtitles.
tracks-off = Off
# Short: a button over the audio or subtitle list that shows the playing track's timing (whether it plays earlier or later) in place of the list.
tracks-timing = Timing
# How far the playing track is moved: it plays or shows this many seconds later.
tracks-timing-later = { $seconds } s later
tracks-timing-earlier = { $seconds } s earlier
# The playing track isn't moved.
tracks-timing-none = 0 s
# On a button: moves the track this many seconds earlier. Keep the minus sign.
tracks-timing-step-earlier = −{ $seconds } s
tracks-timing-step-later = +{ $seconds } s
# Under the buttons on the left, which move the track earlier.
tracks-timing-earlier-side = Earlier
tracks-timing-later-side = Later
# A tooltip on the Timing button while no subtitles show.
tracks-timing-off = Pick subtitles to change their timing.
# A tooltip on the Timing button: the media server draws these subtitles into the video it transcodes.
tracks-timing-in-picture = The server draws these subtitles into the picture, so their timing can't change.
# On a button over the subtitle list: opens the subtitles' size, height, depth and colour in the picker.
tracks-style = Style
tracks-style-tip = Size, height, depth and colour of this video's subtitles
# Short: a column's title: whether the file plays as it is or the server transcodes it.
tracks-quality = Quality
# The file; the server transcodes it when the file can't play.
tracks-quality-automatic = Automatic
# The file as it is.
tracks-quality-original = Original
# Under Automatic: it plays the file as it is.
tracks-quality-file = The file
# Under a height: the server transcodes the file to it, live, as it plays.
tracks-quality-transcode = Transcoded live
# Under a height the server can't start transcoding at a time.
tracks-quality-no-seek = Live, can't skip
# Under a height: the data rate the server transcodes it at. $rate is like 20 or 1.5.
tracks-quality-rate = { $rate } Mbit/s
# Under Automatic: the server is transcoding the file. $quality is like 1440p.
tracks-quality-playing = Transcoding { $quality }
haptics-stroke-bottom = Stroke bottom
haptics-stroke-top = Stroke top
haptics-invert = Invert stroke
haptics-none-connected = None connected. Add one in Settings › Haptics.
haptics-connected = Connected

## The player: more

# Short: a tooltip, the previous video in the list.
player-previous = Previous
# Short: a tooltip, the next video in the list.
player-next = Next
# A tooltip: $step is Previous or Next, $title the video it goes to.
player-step-to = { $step }: { $title }
player-size-per-eye = { $width }×{ $height } per eye
# The video format pill's tooltip; keep the line breaks.
player-stream-tip =
    Decoder: { $decoder }
    Format: { $format }
    Resolution: { $size } @ { $fps } fps
player-decoder-hardware = Hardware ({ $decoder })
player-decoder-software = Software ({ $decoder }): { $why }
# Short: a tab.
adjust-position = Position
# Short: a tab of the adjust panel, and a heading in Settings › Picture. Depth and eye alignment for 3D 180°, 360° and fisheye videos, the only ones it shows for.
adjust-vr = VR
# Short: a tab.
adjust-picture = Picture
# Short: a tab, how the video sounds.
adjust-sound = Sound
# In place of what Virtual surround and Bass do, while they can't be used.
adjust-sound-surround-only = Only when surround sound, such as 5.1 or 7.1, is playing
# Short: a tab.
adjust-chapters = Chapters
# $format is a video format (180° SBS), $evidence what it was told by.
adjust-detected = Detected { $format } ({ $evidence })
# Short: a chip, the format the video says it has.
adjust-format-automatic = Automatic
# A slider: where a lens circle's centre is, across the picture.
lens-across = Across
lens-up = Up
lens-left-across = Left, across
lens-left-up = Left, up
lens-right-across = Right, across
lens-right-up = Right, up
lens-top-across = Top, across
lens-top-up = Top, up
lens-bottom-across = Bottom, across
lens-bottom-up = Bottom, up
adjust-clear-keyframes = { $count ->
    [one] Clear { $count } keyframe
   *[other] Clear { $count } keyframes
}
# Short: a chip.
key-green-screen = Green screen
# Short: a chip.
key-blue-screen = Blue screen
# Short: a chip.
key-magenta = Magenta
adjust-stats-hardware = { $decoder } (hardware)
adjust-stats = Video: { $decoder } · dropped { $dropped } of { $frames } · stalled { $stalls } · Audio: { $audio } via { $sink }
haptics-no-script = No haptic script for this video.
haptics-scripts-loaded = { $count ->
    [one] { $count } script axis loaded.
   *[other] { $count } script axes loaded.
}
# A slider: moves you towards or away from the scene.
adjust-forward = Forward
adjust-forward-desc = Move closer to or back from the scene.

## Sources: the list, adding and editing, PINs

# Short: under a card on Home.
sources-local-facts = Folders, microSD and USB
# In place of the line above on a PC.
sources-local-facts-pc = Folders and drives
sources-desc = Browse the headset and your servers. What you watch is kept in Watch history.
# In place of the line above on a PC.
sources-desc-pc = Browse your PC and your servers. What you watch is kept in Watch history.
sources-desc-no-history = Browse the headset and your servers.
# In place of the line above on a PC.
sources-desc-no-history-pc = Browse your PC and your servers.
# Short: a button.
sources-add = Add source
sources-heading = On this device and your network
# Short: a button.
sources-unlock = Unlock
# A tooltip on Remove source.
sources-remove-all = Remove (and forget all its videos)
# A tooltip.
sources-edit = Edit
# A tooltip: locks the source again.
sources-lock = Lock
# A tooltip.
sources-lock-pin = Lock with a PIN
# Short: a button.
sources-browse = Browse
sources-add-a-source = Add a source
# Under the Add a source card: keep the names.
sources-add-a-source-facts = A library, Jellyfin, DeoVR, SMB…
# Short: a button or tooltip.
common-cancel = Cancel
pin-lock-help = While it is locked, it can't be browsed, it is left off Home, and its videos are hidden from the watch history, search and the remotes. The PIN unlocks it until FramePlayerX restarts or you lock it again.
pin-enter = Enter its PIN.
pin-new = New PIN
pin-label = PIN
pin-digits = 4 to 8 digits.
pin-again = PIN again
pin-save = Save PIN
pin-wrong = Wrong PIN
pin-mismatch = The PINs don't match
# A heading: the kind of source.
source-type = Type
source-name = Name
source-name-desc-folder = Optional; the folder's name otherwise.
sources-folder = Folder
# Short: a button.
common-save = Save
# A heading in a library's settings.
source-videos = Videos
source-rebuild-thumbnails = Rebuild thumbnails
source-rebuild-thumbnails-desc = Reads every video again.
# Short: a button.
source-rebuild = Rebuild
# Short: a button at the top of a source's Edit page.
source-remove = Remove source
# Short: the button asks again before removing the source.
source-remove-confirm = Remove it?
source-retry-unreadable = Retry videos that couldn't be read
# Short: a button.
source-retry = Retry
source-dlna-search = Search the network
source-dlna-none = No servers found yet.
# Short: a button.
common-add = Add
source-name-desc-server = Optional; the server's name otherwise.
source-address = Address
source-sign-in-with = Sign in with
source-sign-in-with-desc = Jellyfin's Quick Connect pairs using a 6-digit code on another device.
source-password = Password
# On a password field's eye, which shows what was typed.
password-show = Show
password-hide = Hide
source-key-file = Key file
source-key-file-desc = A private key on the headset to sign in with, OpenSSH or PuTTY (.ppk), tried before the password. Keys in ~/.ssh and Downloads are listed below.
# In place of the line above on a PC.
source-key-file-desc-pc = A private key on your PC to sign in with, OpenSSH or PuTTY (.ppk), tried before the password. Keys in your .ssh and Downloads folders are listed below.
source-key-passphrase = Key passphrase
source-key-passphrase-desc = This key file is password-protected. Enter the passphrase it was saved with, not the account password.
source-user-name = User name
source-user-name-desc = If the server asks for one.
source-nfs-uid = User ID
source-nfs-gid = Group ID
source-nfs-ids-desc = Numbers the server checks file permissions against. Blank uses this device’s.
source-self-signed = Accept self-signed certificates
source-self-signed-desc = For HTTPS servers on your own network.
# A switch on a server's form, with the description below it.
source-parallel-downloads = Parallel downloads
# Under Parallel downloads in a server's form: the switch is for playback.
source-parallel-downloads-on-desc = While a video plays, reads several parts of it at once over separate connections, so very detailed videos stop to load less often. Turn it off if videos from this server play worse with it on.
# A switch on a media server's form, with the description below it.
source-folders-library = Browse by folder
# Folders is the name of the library it adds, as in local-folders.
source-folders-library-desc = Adds Folders to the server's libraries: everything in them as the folders on the server, a folder at a time.
# The same on a Jellyfin or Emby server's form. "Dashboard › Libraries › Display" is where Jellyfin has the setting.
source-folders-library-jellyfin-desc = Adds Folders to the server's libraries: everything in them as the folders on the server, a folder at a time. On Jellyfin, this has no effect if the server's own folder view is on (Dashboard › Libraries › Display), as Folders already shows.
# Under the Library switch (source-kind-library) on the form of an SMB, SFTP, NFS, WebDAV or HTTP source.
source-share-library-desc = Shows the videos from all its folders in one place, with thumbnails, filters and sorting; the folders stay too. It reads part of every video to do that, which can take a while.
# A switch on a folder source's form, with the number beside it and the description below.
source-play-all-limit = Limit videos from subfolders
source-play-all-limit-desc = The most videos taken from subfolders, by Play all or by Queue all with Include subfolders. Off, it takes them all, and Cancel stops it.
source-play-all-limit-invalid = Enter a whole number greater than zero for the video limit.
source-passwords-note = Passwords are stored on this device only, in a file only you can read.
quick-connect-code = Pairing code
quick-connect-code-desc = Enter this code in your Jellyfin or Emby app under Quick Connect:
quick-connect-waiting = Waiting for approval…
quick-connect-desc = Pair without typing your password.
quick-connect-get-code = Get pairing code
pin-section-locked-desc = Locked, it is left off Home and its videos are hidden until the PIN is entered.
pin-section-desc = A PIN keeps it, and its videos, hidden from anyone else using the headset.
# In place of the line above on a PC.
pin-section-desc-pc = A PIN keeps it, and its videos, hidden from anyone else using your PC.
sources-locked = Locked with a PIN
pin-none = No PIN
pin-remove = Remove PIN
pin-change = Change PIN
pin-set = Set a PIN
source-error-no-address = Enter an address
source-error-http = Address must start with http:// or https://
source-error-smb = Use smb://server/, smb://server/share or smb://server/share/folder
source-error-sftp = Use sftp://server/, sftp://server/~/folder or sftp://server/path/to/folder
source-error-sftp-user = Enter the user name to sign in as
source-error-sftp-sign-in = Enter a password or choose a key file
source-error-key-passphrase = This key file is password-protected: enter its passphrase
source-error-nfs = Use nfs://server, nfs://server/export or server:/export
source-error-port = Bad port
source-error-nfs-id = User and group IDs are numbers
source-error-approve-code = Approve the code in your Jellyfin/Emby app
# Get pairing code is the button above: use its translation.
source-error-get-code = Click 'Get pairing code' to sign in
source-error-credentials = Enter username and password
source-error-pick-server = Pick a server found on the network

## Sources: more

sources-local = On this device
sources-local-desc = Folders on the headset, its microSD card and USB drives
# In place of the line above on a PC.
sources-local-desc-pc = Folders and drives on your PC
# Short: a kind of source.
source-kind-local = Local folder
# Short: a kind of source.
source-kind-library = Library
# Short: a kind of source; keep DeoVR.
source-kind-deovr = DeoVR feed
# Short: a kind of source; keep HereSphere.
source-kind-heresphere = HereSphere API
# Short: a kind of source; keep SMB.
source-kind-smb = SMB share
# Short: a kind of source; keep SFTP.
source-kind-sftp = SFTP server
source-kind-nfs = NFS share
sources-library-not-inserted = Library · Not inserted
# In place of the line above on a PC.
sources-library-not-inserted-pc = Library · Not connected
# Short: after a source's address, it is unlocked until the app restarts.
sources-unlocked = Unlocked
pin-unlock-title = Unlock { $name }
pin-lock-title = Lock { $name } with a PIN
pin-change-title = Change the PIN of { $name }
source-kind-library-desc = A folder on this device, a microSD card or a USB drive: its videos are found, with thumbnails, filters and sorting, and it gets its own place on Home
# In place of the line above on a PC.
source-kind-library-desc-pc = A folder or drive on your PC: its videos are found, with thumbnails, filters and sorting, and it gets its own place on Home
source-kind-jellyfin-desc = Jellyfin / Emby server URL, e.g. http://192.168.1.10:8096
source-kind-deovr-desc = The URL of any server's DeoVR feed, e.g. http://192.168.1.10:9999/deovr
source-kind-heresphere-desc = The URL of any server's HereSphere API, e.g. http://192.168.1.10:9999/heresphere
source-kind-webdav-desc = WebDAV share URL (Nextcloud, NAS), e.g. https://nas.local/dav/videos/
source-kind-http-desc = Web server folder listing, e.g. http://192.168.1.10:8080/videos/
source-kind-smb-desc = Windows / Samba server or share, e.g. smb://nas.local/ or smb://nas.local/videos
source-kind-sftp-desc = A folder on any computer with SSH (Linux, macOS, many NAS), e.g. sftp://pc.local/~/Videos
# A question on an SFTP source's page: the server shows another identity key than the one trusted for it.
source-new-key = The server's key has changed
source-new-key-desc = This is normal after the server was reinstalled or given new keys. If neither happened, another machine may be answering in its place, and it would be sent your sign-in.
# $key is the new key's fingerprint, such as SHA256:mVPwvezndPv/ARoIadVY98vAC0g+P/5633yTC4d/wXE.
source-new-key-print = New key: { $key }
# Short: a button.
source-new-key-trust = Trust new key
source-kind-nfs-desc = Linux / NAS NFS export, e.g. nfs://nas.local or nfs://nas.local/volume1/videos
source-kind-dlna-desc = DLNA media server on your network (Plex, Jellyfin, Emby, Serviio)
# A name field's hint.
source-name-hint-jellyfin = Optional (e.g. Jellyfin)
source-name-hint-deovr = Optional (e.g. DeoVR feed)
source-name-hint-heresphere = Optional (e.g. HereSphere API)
source-name-hint-webdav = Optional (e.g. Nextcloud)
source-name-hint-http = Optional (e.g. Video server)
source-name-hint-smb = Optional (e.g. Home NAS)
source-name-hint-sftp = Optional (e.g. Desktop PC)
source-name-hint-library = Optional (e.g. Movies)
source-name-hint = Optional
source-edit-title = Edit { $name }
# $other is another library's name.
source-library-overlap = This folder is in { $other }, or holds it
# On the form that adds a library; Library is the switch named source-kind-library.
source-library-network = For videos on your network, pick SMB, SFTP, NFS, WebDAV or HTTP instead and turn on Library there.
quick-connect-authorized-desc = Authorized with server.
# Keep Quick Connect: it is Jellyfin's name for it.
quick-connect-authorized = Quick Connect authorized
quick-connect-error = Error: { $error }

## Counts

count-scenes = { $count ->
    [one] { $count } scene
   *[other] { $count } scenes
}
count-folders = { $count ->
    [one] { $count } folder
   *[other] { $count } folders
}
count-videos = { $count ->
    [one] { $count } video
   *[other] { $count } videos
}
count-items = { $count ->
    [one] { $count } item
   *[other] { $count } items
}
count-seasons = { $count ->
    [one] { $count } season
   *[other] { $count } seasons
}

## DeoVR feeds and HereSphere APIs

feed-reading = Reading the server's scenes…
# A filter section, and a sort.
filter-length = Length
# A filter section, and a sort.
filter-rating = Rating
# A tooltip.
feed-refresh = Refresh
# A search field's hint.
feed-search = Search titles, people, tags
# Short: a chip, scenes with a haptic script.
feed-scripted = Scripted
# Short: a chip.
filter-favorites = Favorites
# Short: a chip, every group.
filter-all = All
# Short: a sort, the order the server lists them in.
sort-feed = Feed order
# Short: a sort.
sort-title = Title
# Short: a sort.
sort-newest = Newest
# Short: a random order in the sorts, and the button that shuffles Up next.
sort-shuffle = Shuffle
feed-no-scenes = No scenes
feed-no-scenes-desc = The server lists no scenes here.
filter-nothing-matches = Nothing matches
filter-nothing-matches-desc = Try another search, or clear the filters.
# Short: a button, the scene is a favorite.
feed-favorite = Favorite
# Short: a button.
feed-add-favorite = Add to favorites
feed-performers = Performers
filter-tags = Tags
# A tooltip on a chapter.
feed-play-from-here = Play from here

## Filters and sorts, on feeds and Jellyfin

# Short: a chip.
feed-length-short = Under 10 min
feed-length-medium = 10–30 min
feed-length-long = 30–60 min
feed-length-longest = Over an hour
# Short: a chip, scenes rated three stars or more.
feed-rating-3 = 3★ and up
feed-rating-4 = 4★ and up
feed-rating-45 = 4.5★ and up
# Short: a chip, flat (not 180° or 360°) videos.
filter-flat = Flat
# Short: a chip, fisheye videos.
filter-fisheye = Fisheye
# Short: a chip showing a filter that is on.
filter-on-studio = Studio · { $studio }
filter-on-tag = Tag · { $tag }
feed-reading-details = Reading each scene's studio, people and tags · { $done } of { $of }
filter-studio = Studio
filter-find-studio = Find a studio
filter-people = People
filter-find-person = Find a person
filter-find-tag = Find a tag
# A tooltip on the button that turns the order round.
sort-z-to-a = Z to A
sort-a-to-z = A to Z
sort-newest-first = Newest first
sort-oldest-first = Oldest first
sort-highest-first = Highest first
sort-lowest-first = Lowest first
sort-longest-first = Longest first
sort-shortest-first = Shortest first
# After the page's scene count while it is being read again.
feed-updating = updating…
feed-versions = Versions: { $versions }

## Jellyfin and Emby

# A search field's hint.
jf-search-server = Search this server
jf-no-libraries = No video libraries
jf-no-libraries-desc = This account sees no film, TV or video libraries on the server.
# A search field's hint.
jf-search = Search
# A tooltip on the button showing a page's videos or playlists as a list.
view-list = Show as a list, a row per title with its whole name
# A tooltip on the button showing a page's videos or playlists as a grid of pictures.
view-grid = Show as a grid of pictures
# Short: a chip.
filter-unwatched = Unwatched
# Short: a chip.
filter-in-progress = In progress
# Short: a sort.
sort-date-added = Date added
# Short: a sort.
sort-release-date = Release date
# Short: a sort.
sort-last-watched = Last watched
# A tooltip on the button that turns the order round.
sort-largest-first = Largest first
# A tooltip on the button that turns the order round.
sort-smallest-first = Smallest first
# A tooltip on the A–Z button over a long list, which shows and hides a line of letters.
letters-tip = Skip to a letter
jf-asking = Asking the server…
filter-genres = Genres
filter-find-genre = Find a genre
# A filter section: by the decade a film came out.
filter-released = Released
filter-studios = Studios
# The kind of video file: 3D, HDR, DVD, Blu-ray, ISO.
filter-video-type = Video type
# A filter section: "PG-13", "TV-MA".
filter-age-rating = Age rating
filter-find-age-rating = Find an age rating
# A filter section: languages videos have subtitles in.
filter-subtitle-language = Subtitle language
filter-find-language = Find a language
jf-no-filters = This library has no genres, studios or tags to filter by.
# Short: a chip and a fact, the video was watched.
jf-watched = Watched
# A tooltip.
jf-details = Details
# Short: a button.
jf-start-over = Start over
# Short: a button, adds the video after the one playing.
jf-play-next = Play next
# Short: a button.
jf-add-to-queue = Add to queue
# Short: a button.
jf-add-to-playlist = Add to playlist
# Short: a chip, opens the series.
jf-series = Series
jf-cast = Cast
jf-crew = Crew
# A heading: a film's or series' bonus videos (trailers, deleted scenes...).
jf-extras = Extras
# Short: on an extra's card, what kind of bonus video it is.
jf-extra-trailer = Trailer
jf-extra-featurette = Featurette
jf-extra-behind-the-scenes = Behind the scenes
jf-extra-interview = Interview
jf-extra-deleted-scene = Deleted scene
jf-extra-scene = Scene
jf-extra-short = Short film
jf-extra-other = Extra
# A heading: which copy of the video plays (4K, 1080p, director's cut).
jf-version = Version
# A tooltip.
jf-version-automatic-tip = The best that fits the server's maximum height

## Jellyfin and Emby: more

# Short: a chip showing a filter that is on.
filter-on-genre = Genre · { $genre }
# Short: a chip showing a filter that is on, as the next two are.
filter-on-age-rating = Age rating · { $rating }
filter-on-audio = Audio · { $language }
filter-on-subtitles = Subtitles · { $language }
# Short: a chip, films from that decade ($decade is 1990, 2000...).
filter-decade = { $decade }s
# Short: a chip, $width is HD, 4K, 6K or 8K.
filter-width-and-up = { $width } and up
# A page's title: everything with this tag.
jf-tagged = Tagged { $tag }
# Where you are, at the top: a search for $text.
jf-trail-search = Search "{ $text }"
jf-unwatched = { $count } unwatched
jf-my-media = My media
jf-continue = Continue watching
jf-next-up = Next up
jf-latest-in = Latest in { $library }
jf-nothing-found = Nothing found
jf-nothing-found-desc = No film, series, collection, video or person on this server is called "{ $text }".
# A server's playlist with nothing FramePlayerX plays, such as a music one.
jf-playlist-empty = No videos in this playlist
jf-playlist-empty-desc = Songs and pictures in it don't show here: FramePlayerX plays videos.
# $episode is S1:E2 and so on.
jf-resume-episode = Resume { $episode }
jf-play-episode = Play { $episode }
# How long is left of a video, $time like 12:30.
jf-time-left = { $time } left
jf-resume-from = Resume from { $time }
# Short: a chip, the server picks the version.
jf-version-automatic = Automatic

## Home, history, video details, controller actions, toasts

# Short: a button.
library-back-to-video = Back to video
# A tooltip: closes FramePlayerX.
library-quit = Quit
# Short: a button.
library-dismiss = Dismiss
library-watch-again = Watch again
# Short: a button.
library-resume = Resume
# Short: a button.
library-details = Details
library-nothing-watched = Nothing watched yet
library-home-empty-desc = Pick a source below: the videos on this headset, its microSD card and USB drives, your Jellyfin, DLNA, SMB and WebDAV servers, or any DeoVR feed or HereSphere API. What you watch shows up here.
# In place of the line above on a PC.
library-home-empty-desc-pc = Pick a source below: the videos on your PC, your Jellyfin, DLNA, SMB and WebDAV servers, or any DeoVR feed or HereSphere API. What you watch shows up here.
# A search field's hint.
library-search = Search titles, tags, folders
# Short: the button asks again before clearing the history.
library-clear-confirm = Clear everything?
# Short: a button.
library-clear-history = Clear history
# Short: a button on Watch history: stop keeping what is played, for now.
library-pause-history = Pause history
# Short: the same button while the history is paused.
library-resume-history = Resume history
# A tooltip on Pause history.
library-pause-history-tip = Keep what you play out of the history until you resume it or close the app
# A line on Watch history while it is paused.
library-history-paused = History is paused: what you play now isn't kept here or in Continue watching until you resume it or close the app.
# Short: a sort.
sort-recently-watched = Recently watched
# Short: a sort.
sort-most-watched = Most watched
library-history-empty-desc = Videos you play from any source show up here, with where you left off.
history-keep = Keep watch history
history-keep-desc = What you play is kept in Watch history and Continue watching on Home, with where you left off. Off, videos resume only where their server keeps your place.
history-off-warning = Turning this off deletes your whole watch history from this headset, with where you left each video. Videos will then resume only where their server keeps your place.
# In place of the line above on a PC.
history-off-warning-pc = Turning this off deletes your whole watch history from your PC, with where you left each video. Videos will then resume only where their server keeps your place.
history-off-confirm = Turn off and delete
# A setting: the media server whose rows open Home.
home-server = Server on Home
home-server-desc = Home opens with this server's Continue watching and libraries, above your sources.
# Short: a choice under Server on Home.
home-server-none = None
# On Home, under the server's name.
home-server-unreachable = This server can't be reached right now.
# Short: a button.
library-browse-sources = Browse sources
# Short: a button.
common-back = Back
# A heading: the video's file.
library-file = File
# A video's format, and where it came from (your choice, from the file name…).
library-format-value = { $format } ({ $evidence })
library-remove-from-history = Remove from history
# A button: deletes the video's file from where it is kept, after asking.
delete-file = Delete file
# Short: the button asks again before deleting the file.
delete-file-confirm = Delete for good?
delete-deleting = Deleting…
# $error says why, starting in lower case.
delete-failed = Couldn't delete the file: { $error }
# Why a delete failed: the server turned it away.
delete-not-allowed = the server doesn't allow it
# $title is the video's name.
toast-deleted = Deleted { $title }
# What a controller button does: nothing.
action-nothing = Nothing
action-click = Click
action-play-pause = Play / pause
action-back = Back
action-browse = Browse
action-previous-video = Previous video
action-next-video = Next video
action-previous-chapter = Previous chapter
action-next-chapter = Next chapter
action-seek-back = Seek back
action-seek-forward = Seek forward
# A frame is one still picture of the video.
action-frame-back = Frame back
action-frame-forward = Frame forward
action-back-minute = Back 1 minute
action-forward-minute = Forward 1 minute
action-mute = Mute
action-subtitles = Subtitles on / off
action-next-audio = Next audio track
action-bookmark = Bookmark
# Gives the video one star more (1 to 5), and none after five.
action-add-star = Add a star
action-reset-picture = Reset picture
action-show-hide = Show / hide controls
action-adjust = Adjust panel
action-room = Show your room
action-recenter = Recenter
action-next-preset = Next preset
# Very short: a label beside the controller picture.
action-short-play-pause = Play/pause
# Very short: a label beside the controller picture.
action-short-previous = Previous
# Very short: a label beside the controller picture.
action-short-next = Next
# Very short: a label beside the controller picture.
action-short-previous-chapter = Prev. chapter
# Very short: a label beside the controller picture.
action-short-subtitles = Subtitles
# Very short: a label beside the controller picture.
action-short-next-audio = Next audio
# Very short: one minute back.
toast-minus-minute = −1 min
# Very short: one minute ahead.
toast-plus-minute = +1 min
# Very short: a label beside the controller picture.
action-short-reset = Reset view
# Very short: a label beside the controller picture.
action-short-show-hide = Show/hide UI
# Very short: a label beside the controller picture.
action-short-adjust = Adjust
action-short-next-preset = Next preset
# Very short: a label beside the controller picture.
action-short-room = Room
# What a thumbstick direction does.
action-seek = Seek
action-frames = Frame by frame
action-tilt = Tilt the picture
action-turn = Turn the picture
action-height = Raise or lower yourself
# Very short: a label beside the controller picture.
action-short-tilt = Tilt
# Very short: a label beside the controller picture.
action-short-turn = Turn
# Very short: a label beside the controller picture. Steps single frames.
action-short-frames = Frames
# A controller button: use Steam's word for the D-pad.
button-dpad-down = D-pad down
button-dpad-right = D-pad right
button-dpad-left = D-pad left
button-dpad-up = D-pad up
# A controller button: use Steam's word for it.
button-bumper = Bumper
button-stick-press = Thumbstick press
toast-sound-on = Sound on
toast-muted = Muted
# Another installed copy of the app was started while this one is open. That
# one has quit again.
toast-already-open = FramePlayerX is already open. To use the other copy, close this one first.
toast-no-room = This headset can't show your room
toast-room-mask = Room on: through the video's mask
toast-room-off = Room off
# Said when its key in the library's top bar turns it on.
toast-hands-free-on = Hands-free navigation on
# Said when its key in the library's top bar turns it off.
toast-hands-free-off = Hands-free navigation off
# Said when Skip intros automatically skips one.
toast-intro-skipped = Intro skipped
toast-room-on = Room on
toast-room-on-flat = Room on: shows with flat videos
toast-view-reset = View reset
toast-no-chapters = No chapters in this video
# Previous chapter went back to the start of the video.
toast-beginning = Beginning
toast-last-chapter = Last chapter
toast-no-subtitles = No subtitles in this video
toast-subtitles-off = Subtitles off
# Over the video, beside a spinner, when a jump past a part of the file that can't be read holds the picture for more than a second.
player-skipping-damaged = Skipping damaged video…

## Dates, sizes and tracks

size-kb = { $n } kB
# A short date, like 12 Oct 2026: $month is the month's number (1 to 12),
# its name picked by the selector (a language that writes the number can
# use { $month } alone).
date-short = { $day } { $month ->
     [1] Jan
     [2] Feb
     [3] Mar
     [4] Apr
     [5] May
     [6] Jun
     [7] Jul
     [8] Aug
     [9] Sep
     [10] Oct
     [11] Nov
    *[12] Dec
} { $year }
# An audio or subtitle track with no language or title.
tracks-track = Track { $number }
# A subtitle file with no language or name.
tracks-subtitles-file = Subtitles { $number }
# Subtitles for the parts in another language.
tracks-forced = Forced
# A subtitle format.
tracks-text = Text
library-opening = Opening { $title }
library-could-not-open = Could not open: { $error }
library-watched-times = watched { $count }×
library-last-watched = last { $date }
library-haptic-scripts = { $count ->
    [one] { $count } haptic script
   *[other] { $count } haptic scripts
}
library-unreadable = Could not read the file: { $error }
library-missing = The file is missing (drive unplugged?)
toast-volume = Volume { $percent }%
toast-height = Height { $metres } m
toast-row = Row { $row }
toast-screen-size = Screen size: { $size }
toast-seat-distance = { $metres } m from the screen
# Which video in the list is playing.
toast-queue-position = { $at } of { $of }
toast-subtitles = Subtitles: { $title }
# $track is the audio track's name, such as English · eac3 · 6 ch.
toast-audio = Audio: { $track }
toast-no-other-audio = This video has no other audio track

## Playlists, folders, the library page, Up next, the crash report, toasts

playlists-none = No playlists yet
playlists-none-desc = Name one above, or add videos from their details with Add to playlist. Up next can be saved as one too.
# A text field's hint.
playlists-new = New playlist
# Short: a button.
playlists-make = Make playlist
# Short: a button.
playlists-make-and-add = Make it and add
# Short: the button asks again before deleting.
playlists-delete-confirm = Delete it?
# Short: a button.
playlists-delete = Delete
# Short: a button.
playlists-rename = Rename
# Short: a button.
common-play-all = Play all
catalog-play-all-first = Plays the first { $count } videos, in this order
playlists-empty = Nothing in it yet
playlists-empty-desc = Add videos from their details with Add to playlist.
playlists-picker-title = Add to a playlist
# A heading over the list of playlists to add the videos to.
playlists-or-add-to = Or add to
# Short: a button.
local-scan-now = Scan now
# A tooltip.
local-scan-now-tip = Look for new and removed videos
# Short: a chip, the library's videos.
local-videos = Videos
# Short: a chip, the library's folders. Also the name of a media server's library of all its folders.
local-folders = Folders
local-scanning = Looking for videos
local-scanning-desc = They appear here as they are found.
local-not-inserted-title = Not inserted
# In place of the line above on a PC.
local-not-inserted-title-pc = Not connected
local-not-inserted-desc = Insert the card or drive to see its videos.
# In place of the line above on a PC.
local-not-inserted-desc-pc = Connect the drive to see its videos.
local-empty = No videos here yet
local-empty-usb-desc = Copy some into this folder from a USB drive.
# In place of the line above on a PC.
local-empty-usb-desc-pc = Copy some into this folder.
# Under local-empty, for a server's folders.
local-empty-share-desc = None were found in its folders.
local-no-drives = None inserted
# In place of the line above on a PC.
local-no-drives-pc = None connected
source-not-available = That source is not available
source-not-inserted = The microSD card or USB drive this is on is not inserted.
# In place of the line above on a PC.
source-not-inserted-pc = The drive this is on is not connected.
source-no-drives = No microSD card or USB drive is inserted.
# In place of the line above on a PC.
source-no-drives-pc = No other drive is connected.
source-not-feed = Not a DeoVR feed or HereSphere API
source-not-scene-feed = not a scene feed
# Short: a button.
sort-shuffle-again = Shuffle again
# Short: a button.
filters-clear-all = Clear all
# Short: a button and the drawer's title.
filters = Filters
# At the top of the filters drawer while no filter is on.
filters-none-on = Filters you pick show here
# Short: a button.
filters-show-fewer = Show fewer
common-loading = Loading…
# A search field's hint.
folders-search = Search this folder
# Short: a sort.
sort-name = Name
# Short: a sort.
sort-oldest = Oldest
# Short: a sort.
sort-largest = Largest
# Short: a sort.
sort-smallest = Smallest
folders-empty = No videos or folders here.
folders-no-match = Nothing here matches.
# Short: a chip beside Queue all in a folder.
folders-play-all-subfolders = Include subfolders
folders-queue-all = Queue all
folders-queue-all-tip = On: opening a video puts this folder's videos in Up next, playing from it, so ⏮ and ⏭ step through them and Autoplay plays on. Off: a video plays alone. Kept for each source.
folders-play-all-scanning = Looking for videos in subfolders…
folders-play-all-waiting = Waiting for the previous folder listing to finish
folders-play-all-unavailable = Some subfolders couldn’t be listed.
# $limit is a number of videos.
folders-play-all-limited-toast = Playing the first { $limit } videos found. Edit the source to change the limit.
# $count is the limit Play all would have stopped at.
folders-play-all-unlimited-toast = More than { $count } videos found, and still looking. This may take a while.
# A button: plays the videos found, though some subfolders couldn't be read.
folders-play-all-found =
    { $count ->
        [one] Play 1 video found
       *[other] Play { $count } videos found
    }
# A tooltip on a video's ⋯ button.
folders-more-tip = Play next, add to a queue or playlist
# A tooltip on a video's ⋯ button, where its file can be deleted.
folders-more-tip-delete = Play next, add to a queue or playlist, or delete
# Very short: with the grip held, the button does what it does alone.
controller-same = Same
# Short: a chip, what the buttons do pressed alone.
controller-press-view = Press
# Short: a chip, what the buttons do pressed with the grip held.
controller-grip-view = Grip + press
# The right controller.
controller-right = Right
# The left controller.
controller-left = Left
controller-grip-hint = With a controller's grip held, its buttons and thumbstick do this instead (Same: what the button does alone). Point at one and pull the trigger to change it.
controller-hint = Point at a glowing button and pull the trigger to change what it does.
# Short: a chip, the thumbstick pushed left or right.
controller-stick-x = ←→  Left / right
# Short: a chip, the thumbstick pushed up or down.
controller-stick-y = ↑↓  Up / down
# Short: a chip.
controller-same-as-press = Same as press
scan-starting = Scanning…
crash-sent = Crash report sent. Thank you!
quick-connect-authorized-toast = Quick Connect authorized!
# A message that goes away by itself. The count is always 2 or more.
toast-thumbnails = Preparing thumbnails for { $count } videos
# The same, with thumbnails turned off: only their length and format are read.
toast-reading-videos = Reading { $count } videos
# The whole page when an older copy of the app is started after a newer one
# changed the library. The update settings are under it.
outdated-title = Update FramePlayerX to use your library
outdated-desc = A newer version was used on this headset, and this one can't open the library it saved. Nothing is lost: update here, or start the newer copy instead.
# In place of the line above on a PC.
outdated-desc-pc = A newer version was used on this PC, and this one can't open the library it saved. Nothing is lost: update here, or start the newer copy instead.
crash-title = FramePlayerX stopped unexpectedly
crash-desc = It crashed the last time it ran. A crash report tells its developers what went wrong so that they can fix it. Sending one is up to you: nothing is sent unless you choose Send report.
crash-sending = Sending…
# Short: a button.
crash-send = Send report
# Short: a button.
crash-hide-report = Hide the report
# Short: a button.
crash-show-report = Show the report
# Short: a button.
crash-dont-send = Don't send
crash-report-heading = The report, exactly as it would be sent
# The page the first start after an update shows.
whats-new-title = What's new
# $from is the version used before, $to the one now running.
whats-new-versions = Version { $from } → { $to }
# The version now running, when the one before isn't known.
whats-new-version = Version { $version }
whats-new-features = Features
whats-new-fixes = Fixes
whats-new-performance = Performance
# Short: a button.
whats-new-close = Got it
# The page Send diagnostics opens, in Settings › About.
diagnostics-title = Send diagnostics
diagnostics-desc = Diagnostics show FramePlayerX's developers what the headset was doing, so that they can find what went wrong. Nothing is sent unless you choose Send.
# In place of the line above on a PC.
diagnostics-desc-pc = Diagnostics show FramePlayerX's developers what your PC was doing, so that they can find what went wrong. Nothing is sent unless you choose Send.
diagnostics-what = What went wrong?
diagnostics-what-hint = For example: the picture stutters a few minutes into a video
diagnostics-contains-words = What you write above.
diagnostics-contains-versions = The versions of FramePlayerX and of the headset's system software, and what About lists under This headset.
# In place of the line above on a PC.
diagnostics-contains-versions-pc = The versions of FramePlayerX and of your PC's system, and what About lists under This PC.
diagnostics-contains-video = For the video that is open: its format, size, frame rate and decoder, and how many frames were dropped.
diagnostics-contains-settings = Your settings, and which kinds of sources you have.
diagnostics-contains-logs = FramePlayerX's log of this session and the end of the one before: what it was doing, and the errors it met.
diagnostics-gathering = Gathering…
# Short: a button.
diagnostics-send = Send
diagnostics-sent = Sent. Thank you!
# $number is the report's number: D-12, say.
diagnostics-reference = Your reference is D-{ $number }. Give it when you report the problem on GitHub or Discord.
toast-adjustments-saved = Adjustments saved
toast-preset-saved = Saved as { $name }
toast-preset = Preset: { $name }
toast-no-presets = No presets yet: save one at the top of the adjust panel
toast-nothing-to-play = Nothing here to play
toast-bookmark-added = Bookmark added
toast-bookmark-exists = Already bookmarked here
# $stars is 1 to 5.
toast-rating = Rating: { $stars }/5
toast-rating-none = Rating removed
toast-rating-no-source = Only videos from your sources can have stars
toast-history-cleared = Watch history cleared
# Play next and Add to queue are buttons: use their translations.
queue-empty = Nothing queued: Play next and Add to queue are on a video's details
# Short: a button.
queue-save-as-playlist = Save as playlist

## Playlists, folders, Up next, the crash report, toasts: more

# $card is the microSD card or USB drive's name.
local-not-inserted = { $card } is not inserted
# In place of the line above on a PC.
local-not-inserted-pc = { $card } is not connected
scan-insert-card = Insert { $card } to scan { $name }
# In place of the line above on a PC.
scan-insert-card-pc = Connect { $card } to scan { $name }
scan-busy = { $name } is being scanned
source-added = Added { $name }
source-saved = Saved { $name }
source-added-unsaved = Added { $name } until you quit: the sources couldn't be saved ({ $error })
source-added-nfs-server = Added { $name } as { $address }, the server's list of exports: it has no / export
source-saved-nfs-server = Saved { $name } as { $address }, the server's list of exports: it has no / export
source-changed-unsaved = Changed { $name } until you quit: the sources couldn't be saved ({ $error })
source-removed-unsaved = Removed until you quit: the sources couldn't be saved ({ $error })
source-locked-toast = Locked { $name }
source-pin-set = { $name } is locked with a PIN
source-pin-removed = Removed the PIN of { $name }
source-is-locked = { $name } is locked
server-refused = The server did not take it: { $error }
filters-show-all = Show all { $count }
# Beside the thumbstick: what pressing it does.
controller-press = Press { $action }
controller-thumbstick = Thumbstick
# The choices' title: $hand is Right or Left, $input the button.
controller-title = { $hand } · { $input }
controller-title-grip = { $hand } · Grip + { $input }
scan-progress = { $count ->
    [one] Scanning: { $count } video
   *[other] Scanning: { $count } videos
}
scan-done = { $name }: { $added } new, { $missing } missing
scan-failed = { $name } couldn't be scanned: { $error }
dlna-search-failed = Network search failed: { $error }
drive-mount-failed = Couldn't open the drive: { $error }
drive-found = Found drive "{ $name }"
update-notice = FramePlayerX { $version } is out: install it from Settings › Updates
open-timeout = { $title }: the server sent no video in { $seconds } seconds
crash-contains = What a report contains
crash-goes = Where it goes
crash-contains-versions = The versions of FramePlayerX and of the headset's system software.
# In place of the line above on a PC.
crash-contains-versions-pc = The versions of FramePlayerX and of your PC's system.
crash-contains-log = What went wrong, and FramePlayerX's log of that session: what it was doing, such as the formats and decoders it used and the errors it met.
crash-contains-not = Not the names of your videos or files, your folders, your servers' addresses or any password: the report has placeholders such as <video 1> in their place.
crash-goes-developers = Only to FramePlayerX's developers, as a private issue on GitHub that only they can read.
crash-goes-nothing-else = No account, name or anything else that identifies you goes with it. Your network address reaches their server with the report, as with any website, but is not kept.
crash-send-failed = It couldn't be sent: { $error }. Try again, or don't send it.
error-save-name = Couldn't save the name: { $error }
error-save-change = Couldn't save the change: { $error }
error-save-favorite = Couldn't save the favorite: { $error }
error-save-rating = Couldn't save the rating: { $error }
error-save-format = Couldn't save the format: { $error }
error-save-bookmark = Couldn't save the bookmark: { $error }
error-remove-bookmark = Couldn't remove the bookmark: { $error }
error-save-adjustments = Adjustments couldn't be saved: { $error }
error-add-to-playlist = Couldn't add to the playlist: { $error }
error-clear-history = Could not clear the history: { $error }
toast-retrying = { $count ->
    [one] Retrying { $count } video
   *[other] Retrying { $count } videos
}
toast-image-cache-cleared = Image cache cleared: { $mb } MB freed
toast-plays-next = { $title } plays next
toast-added-up-next = Added { $title } to Up next
toast-playlist-made = Made { $name }
toast-playlist-added = { $count ->
    [one] Added to { $name }
   *[other] Added { $count } videos to { $name }
}
queue-plays-through = { $at } of { $of } · plays through to the end
# Up next loops: after the last video comes the first.
queue-plays-round = { $at } of { $of } · plays through, then from the first again
# X and Y are the controller buttons: keep them.
queue-steps = { $at } of { $of } · X and Y step through the list
# X and Y are the controller buttons: keep them. Up next loops: past the last comes the first.
queue-steps-round = { $at } of { $of } · X and Y step round the list
queue-now-playing = Now playing
# A button that turns on and off: Up next starts again from the first video after the last.
queue-loop = Loop

## Libraries, the performance overlay, decoders, About

library-error-no-folder = There is no such folder
library-error-choose-folder = Choose a folder on the headset or on a card
# In place of the line above on a PC.
library-error-choose-folder-pc = Choose a folder on your PC
library-error-no-id = This drive has no ID to tell it apart from other cards
# In place of the line above on a PC.
library-error-no-id-pc = This drive has no ID to tell it apart from other drives
library-error-name = The folder's name can't be read

## Libraries, the performance overlay, decoders, About: more

location-card-out = On a card that is not inserted
# In place of the line above on a PC.
location-card-out-pc = On a drive that is not connected
location-on-card-out = { $path }, on a card that is not inserted
# In place of the line above on a PC.
location-on-card-out-pc = { $path }, on a drive that is not connected
# The performance overlay: keep Hz, fps, CPU, GPU and GB. Short: these sit in one row.
perf-display = Display
# Frames drawn per second, of the display's rate.
perf-display-value = { $drawn } of { $hz } Hz
perf-video = Video
# Frames shown per second, of the film's own rate.
perf-video-value = { $fps } of { $film } fps
perf-video-paused = Paused
perf-video-buffering = Buffering
perf-video-ended = Ended
perf-stutter = { $dropped } dropped · { $stalls ->
    [one] { $stalls } stall
   *[other] { $stalls } stalls
}
perf-buffer = Buffer
# Seconds of video read ahead, of how many it's aiming for.
perf-buffer-value = { $ahead } of { $target } s
perf-network = Network
# Nothing arriving because the buffer is full.
perf-network-idle = Idle
perf-retries = { $count ->
    [one] { $count } retry
   *[other] { $count } retries
}
perf-last-skip = Last skip
perf-opened = Opened
# Follows how long a skip took: how long its first read of the file took.
perf-first-read = first read { $secs } s
perf-memory = Memory
perf-memory-value = { $used } of { $total } GB
notice-not-in-library = Adjustments apply until you close this video (it is not in the library).
# The notice's tip, once playback has jumped past parts of a file that can't be read; $time is the video they held in all, as 0:42 or 1:02:03.
notice-damaged =
    { $count ->
        [one] Part of this file can't be read, such as where a download hasn't finished: playback skipped it, { $time } of video.
       *[other] Parts of this file can't be read, such as where a download hasn't finished: playback skipped { $count } of them, { $time } of video in all.
    }
# $quality is like 1440p.
transcode-cannot-play = This file can't play here: the server is transcoding it to { $quality }
# A bookmark's name, $time where it is.
bookmark-name = Bookmark { $time }
# Why a video decodes in software. $stream is like 10-bit 4:2:2 HEVC.
decoder-why-none = no hardware decoding for { $stream }
decoder-why-off = hardware decoding is off in Settings
decoder-why-untried = hardware decoder not tried
decoder-stream-interlaced = interlaced { $stream }
decoder-notice-none = No hardware decoding for { $stream }, so it stutters. 8-bit 4:2:0 H.265 plays smoothly
decoder-notice-off = { $stream } in software stutters: turn on hardware decoding in Settings
decoder-notice-busy = Hardware decoder busy: { $stream } in software stutters
# The hardware decoder failed to start though nothing else was using it. Selecting the pill opens the video again.
decoder-notice-failed = The hardware decoder failed to start, though nothing else was using it, so { $stream } stutters in software. Select to try the hardware decoder again
# $holders is a list of programs, like Steam, Steam's browser.
decoder-notice-held = Hardware decoder held by { $holders }, so { $stream } stutters in software. If it stays that way, restart the headset and open the video again
decoder-notice-recording = Steam's recording or streaming leaves the hardware decoder too little room, so { $stream } stutters in software. Choose Recording Off in Steam Settings › Game Recording, then open the video again
# The tip on the Free decoder button when Steam's browser holds the hardware decoder.
decoder-notice-browser = Steam's browser holds the hardware decoder, so { $stream } stutters in software. Select Free decoder to restart that helper and reopen in hardware
decoder-notice-too-big = This { $stream } ({ $size }) is too big for the hardware decoder, even with nothing else open, so it stutters in software
decoder-holder-steam-browser = Steam's browser
# The warning pill on the control bar: a few words. Its tip has the notice.
decoder-pill-none = No hardware decoding
decoder-pill-off = Hardware decoding off
decoder-pill-busy = Decoder busy
# A button on the control bar when Steam's browser holds the hardware decoder. Short.
decoder-pill-free = Free decoder
# Shown on that button while the hardware decoder is being freed. Short.
decoder-pill-freeing = Freeing decoder…
# Toasts after pressing Free decoder.
toast-decoder-freed-playing = Hardware decoder freed: playing in hardware
toast-decoder-freed = Hardware decoder freed
toast-decoder-not-freed = Couldn't free the hardware decoder. Restart the headset and open the video again
decoder-pill-too-big = Too big for hardware
decoder-pill-refused = Decoder refused it
decoder-pill-failed = Decoder didn't start
# A toast once the video, opened again from that pill, plays in hardware.
toast-decoder-started = Playing in hardware again
notice-pill-transcoding = Transcoding
notice-pill-not-saved = Not saved
notice-pill-damaged = Damaged video
player-error-pill = Playback error
decoder-notice-refused = The hardware decoder can't play this { $stream } ({ $size }), so it stutters in software
open-not-inserted = This video is on a microSD card or USB drive that is not inserted.
# In place of the line above on a PC.
open-not-inserted-pc = This video is on a drive that is not connected.
error-too-large = larger than { $mb } MB
# The headset's own folders, as a source's name.
sources-this-device = This device
# Beside "This device" under On this device: the drives put in.
sources-removable = microSD and USB drives
# In place of the line above on a PC.
sources-removable-pc = Drives
remote-error-deovr = DeoVR remote API: { $error }
remote-error-web = web remote: { $error }
remote-error-cast = casting: { $error }
# Asked over the video or library, above the video's title.
cast-ask = A new device ({ $address }) wants to play
cast-ask-allow = Allow
cast-ask-refuse = Don't allow
# While a cast video opens slowly.
cast-waiting = Waiting for the casting app to send { $title }
# A video format: a fisheye lens and its field of view.
format-short-fisheye = Fisheye { $fov }°
error-save-settings = Settings couldn't be saved: { $error }
# A toast: Steam's browser didn't open a link in About.
error-open-page = Couldn't open the page: { $error }
about-runtime = OpenXR runtime
about-headset-name = Headset
about-passthrough = Passthrough for apps
about-passthrough-yes = yes (WebXR immersive-ar possible)
about-passthrough-no = no (VR only)
about-eye-resolution = Eye resolution
about-controllers = Controllers

## Errors from the sources and the media pipeline

# $error is what the system or the server said, as it said it.
error-io = I/O error: { $error }
error-http-status = HTTP { $status } from { $url }
error-http = request to { $url } failed: { $error }
error-unreachable = no answer from { $server }. That device may be off or on another network, or a firewall is in the way.
error-silent = { $server } was reached, but sent no video in { $seconds } seconds. Another video or app may work.
error-auth = authentication failed for { $server }
# It isn't tried again, as servers lock an account after a few wrong passwords.
error-sign-in-refused = { $server } refused the sign-in. FramePlayerX won't try it again by itself, as that could lock the account: correct it under Sources, or open the source to try once more.
error-signed-out = { $server } has signed this headset out: edit the source under Sources and sign in again
# In place of the line above on a PC.
error-signed-out-pc = { $server } has signed this PC out: edit the source under Sources and sign in again
error-not-found = not found: { $what }
error-not-inserted = the microSD card or USB drive it is on is not inserted
# In place of the line above on a PC.
error-not-inserted-pc = the drive it is on is not connected
error-invalid-location = invalid location { $location }: { $reason }
error-parse = cannot parse { $what }: { $error }
error-protected = the video is copy-protected and only plays in its own app or website
error-unsupported = not supported: { $what }
error-smb = SMB error: { $error }
error-smb-unavailable = SMB unavailable: { $error }
error-sftp = SFTP error: { $error }
error-sftp-unavailable = SFTP unavailable: { $error }
error-new-host-key = { $server } answered with a different identity key than the one trusted for it. If the server was reinstalled, open it in Sources and trust the new key; otherwise another machine may be answering in its place.
error-key-passphrase = { $file } is password-protected and the saved passphrase doesn't unlock it. Edit the source and enter the key's passphrase.
error-nfs = NFS error: { $error }
error-nfs-unavailable = NFS unavailable: { $error }
error-config = invalid source configuration: { $error }
# $context is what FFmpeg was doing, in English.
error-ffmpeg = { $context }: { $error }
error-no-video = no video stream
error-no-audio = no audio stream
error-no-stream = no { $kind } stream
error-disc = disc image: { $error }
error-hardware-busy = hardware decoder busy: { $error }
error-hardware-too-big = too big for the hardware decoder: { $error }
error-audio = audio output: { $error }
error-interrupted = interrupted
open-no-source = no source can open this location

## Video formats, as the format panels name them

# $projection is Flat, 180°, Fisheye 190° and so on; $stereo the layout.
format-label = { $projection } { $stereo }
format-flat = Flat
format-2d = 2D
format-3d = 3D
format-3d-sbs = 3D side by side
format-3d-half-sbs = 3D half side by side
format-3d-tb = 3D top/bottom
format-3d-half-tb = 3D half top/bottom
format-3d-frame-sequential = 3D frame sequential
# Where a video's format came from, after it in brackets.
evidence-user = your choice
evidence-metadata = from file metadata
evidence-file-name = from the file name
evidence-picture = from the picture
evidence-shape = guessed from the shape
evidence-default = default

## The phone remote's web page (it follows the headset's language)

remote-title = FramePlayerX Remote
remote-connecting = Connecting…
remote-now-playing = Now playing
remote-nothing-playing = Nothing playing
# The phone remote while no video is open.
remote-nothing-hint = Start a video in the headset to control it here.
# For screen readers: the slider for where the video is.
remote-seek = Seek position
remote-back-10 = Back 10 seconds
remote-forward-10 = Forward 10 seconds
# Short: the phone remote's Up next is empty.
remote-nothing-queued = Nothing queued
# Short: a switch on the phone remote: the video playing starts again when it ends.
remote-loop-video = Loop video
# Short: a switch on the phone remote: when a video ends, the next in the list plays.
remote-autoplay = Autoplay
# Short: a switch is on.
remote-on = On
remote-type = Type into headset
remote-type-label = Text to send to the headset
# Short: a button.
remote-send = Send
remote-unpaired-title = FramePlayerX Remote: not paired
remote-pair-heading = Pair with the headset
remote-pair-how = In FramePlayerX, open Settings › Remote control and enter the code it shows.
# The pairing code field's label and hint.
remote-pair-code = Code
# Short: a button.
remote-pair = Pair
remote-pair-wrong = That isn't the code the headset shows. Try again.
remote-pair-no-code = The headset isn't showing a code. In FramePlayerX, open Settings › Remote control.
# New pairing code is the headset's button: use its translation.
remote-pair-stopped = Too many wrong codes. In the headset, press New pairing code under Settings › Remote control.
# Under the pairing form. Unpair all phones is the headset's button: use its translation.
remote-pair-stays = This phone stays paired until Unpair all phones in the headset.
remote-connected = Connected
remote-reconnecting = Reconnecting…
remote-sent = Sent to headset
remote-unreachable = Headset unreachable
remote-command-failed = Command failed: { $error }
remote-not-sent = Not sent: { $error }
# For screen readers: where the video is, like 1:20 of 45:00.
remote-position = { $position } of { $duration }

## The keyboard

# Short: the space bar's label.
keyboard-space = space
# Short: a key that types the text copied last.
keyboard-paste = Paste
# A short message after pressing Paste with no text copied.
keyboard-nothing-to-paste = No copied text to paste
# A button under a text field, while a Bluetooth or USB keyboard is connected: brings up the on-screen keyboard.
keyboard-show = Show keyboard
# A short message when the Chinese or Japanese keyboard can't be used.
keyboard-failed = That keyboard couldn't start, so it is in English

## Plex source setup

source-kind-plex-desc = Plex Media Server
# Short: selects account linking with a code entered on a phone or computer.
plex-sign-in = Link with code
plex-link-desc = Get a code, then enter it at plex.tv/link on your phone or computer.
plex-link-waiting = On your phone or computer, visit this address and enter the code:
plex-link-expired = This code has expired. Get another code and try again.
plex-server-select = Choose a server
plex-server-owned = Your server
plex-server-shared = Shared with you
plex-no-servers = No accessible servers were found.
# Short: selects manual credentials instead of account linking; also labels the token field.
plex-token = Access token
# Short: verifies the address, credentials and server identity.
plex-connect = Test connection
plex-connection-mode = Connection
plex-local-only = Local only
plex-connection-direct = Direct connections
plex-connection-relay = Direct + Relay
plex-connection-local-desc = Use LAN addresses only. No remote addresses or Plex Relay.
plex-connection-direct-desc = Try LAN addresses first, then direct remote addresses.
plex-connection-relay-desc = Try direct connections first, then Plex Relay if needed. Relay is limited to 2 Mbit/s.
plex-connection-pass-desc = Local playback is free. Remote video needs Plex Pass for you or the server owner, or Remote Watch Pass for you.
plex-connection-subnet-desc = Plex may treat another subnet or VLAN as remote, even with a LAN address.
plex-connection-manual-local-desc = For an access token, use a LAN IP address with Local only.
plex-test-required = Connect to a server before saving.
# Plex edit form: changing credentials keeps the existing source separate.
plex-new-account-source = Linking again or replacing the token adds a separate source and keeps this one.

## OpenSubtitles search and managed downloads
subtitle-find = Find subtitles
subtitle-title = Video title
subtitle-refine = Refine search
subtitle-no-results = No matching subtitles
subtitle-search-title = Search by title
subtitle-restore-identification = Use video identification
subtitle-use = Use
subtitle-download-use = Download & use
subtitle-downloading = Downloading…
subtitle-any-language = Any language
subtitle-language-pt-br = Portuguese (Brazil)
subtitle-movie = Movie
subtitle-episode = Episode
subtitle-year = Year
subtitle-season = Season
subtitle-any = Any
subtitle-only = Only
subtitle-exclude = Exclude
subtitle-full = Full
subtitle-include-translations = Include machine and AI translations
subtitle-file-part = Part { $part } · { $name }
subtitle-match-file = File match
subtitle-match-identity = Same movie/episode
subtitle-match-title = Title match
subtitle-ai-translated = AI translated
subtitle-machine-translated = Machine translated
subtitle-account = Account
subtitle-sign-in = Sign in
subtitle-sign-out = Sign out
subtitle-signed-in = Signed in
subtitle-sign-in-note = Sign in to use your account’s download allowance. Sign-in is saved on this device.
subtitle-username = Username
subtitle-quota = Downloads left: { $count }
subtitle-quota-reset = Downloads left: { $count } · Resets in { $hours } h { $minutes } min
subtitle-quota-unknown = Allowance unknown
subtitle-error-unconfigured = OpenSubtitles is unavailable in this build.
subtitle-error-query = Enter a video title and check the episode details.
subtitle-error-language = OpenSubtitles does not list this language. Choose another language.
subtitle-error-credentials = OpenSubtitles rejected the sign-in. Check your username and password.
subtitle-error-account = Sign in to OpenSubtitles to download this file.
subtitle-error-allowance = Your OpenSubtitles download allowance is exhausted.
subtitle-error-rate = Too many requests. Try again in { $seconds } s.
subtitle-error-service = Could not reach OpenSubtitles. Try again.
subtitle-error-invalid = This file has no usable subtitles.
subtitle-error-storage = Could not save or update the subtitle download.
subtitle-remove = Remove download
subtitle-review = Check timing for this version

## Downloads

# Why a download stopped: the headset or card it goes to is too full.
download-no-space = There isn't enough room for it
# Why a download stopped, starting in lower case: the connection ended part way.
download-ended-early = the server stopped sending it before the end
# Short: a button on a video's page that downloads it to the headset or a card.
download = Download
# A tooltip on Download.
download-tip = Keep it on the headset or a card, to watch with no connection
# In place of the line above on a PC.
download-tip-pc = Keep it on your PC, to watch with no connection
# Short: a button, greyed out while the server is asked whether it may be downloaded.
download-starting = Starting…
# Short: a button and a line under a download: $percent is how much has come, 0 to 100.
download-progress = Downloading { $percent } %
# Short: a button, for a download whose size the server didn't say.
download-under-way = Downloading…
# Short: a button and a line under a download that waits its turn.
download-waiting = Waiting to download
# A line under a download: downloads wait while a video plays from a network source.
download-waits-streaming = Waits while a video streams
# A line under a download that lost its connection: $error says why.
download-retrying = Waiting to try again: { $error }
# Short: a button that stops a download and deletes what has come.
download-cancel = Cancel download
# Short: Cancel download asks again before it stops the download.
download-cancel-confirm = Cancel it?
# Short: a button that deletes the downloaded video; it stays on its server.
download-remove = Remove download
# Short: Remove download asks again before it deletes the download.
download-remove-confirm = Remove it?
# Short: a button on a video whose download stopped.
download-retry-video = Retry download
# Short: a button beside a download that stopped.
download-retry = Retry
# A line under a download that stopped: $error says why.
download-failed = Stopped: { $error }
# How much of a download has come: $done and $size are sizes, like 1.8 GB.
download-of = { $done } of { $size }
# How fast a download comes: $speed is a size, like 18 MB.
download-speed = { $speed }/s
# Why a download couldn't start, starting in lower case: the server's user may not download.
download-not-allowed = the server doesn't allow downloading it
# $error says why, starting in lower case.
download-remove-failed = Couldn't remove the download: { $error }
# $title is the video's name.
toast-download-started = Downloading { $title }
# $title is the video's name.
toast-downloaded = Downloaded { $title }
# $title is the video's name; $error says why, starting in lower case.
toast-download-failed = Couldn't download { $title }: { $error }
# A place in Sources and a tile on Home, for the videos downloaded.
downloads = Downloads
# Under Downloads in Sources, until something is downloaded.
downloads-desc = Videos from your sources kept on the headset or a card, to watch with no connection
# In place of the line above on a PC.
downloads-desc-pc = Videos from your sources kept on your PC, to watch with no connection
downloads-none = No downloads
downloads-count = { $count ->
    [one] { $count } download
   *[other] { $count } downloads
}
# Downloads that haven't finished, after the count of downloads.
downloads-unfinished = { $count ->
    [one] { $count } not finished
   *[other] { $count } not finished
}
# Under the Downloads title: where new downloads go (Settings › General › Download to).
downloads-to-headset = New downloads go to the headset
# In place of the line above on a PC.
downloads-to-headset-pc = New downloads go to this PC
# Under the Downloads title: $card is the microSD card's or USB drive's name.
downloads-to-card = New downloads go to { $card }
# After where new downloads go: $size is how much room is left there.
downloads-free = { $size } free
# After where new downloads go, starting in lower case: the card chosen is out.
downloads-card-missing = the card isn't inserted
# In place of the line above on a PC.
downloads-card-missing-pc = the drive isn't connected
# Under a download: where it is kept.
downloads-on-headset = On the headset
# In place of the line above on a PC.
downloads-on-headset-pc = On this PC
# Under a download: $card is the microSD card's or USB drive's name.
downloads-on-card = On { $card }
# Under a download kept on a card that is out.
downloads-card-out = On a card that isn't inserted
# In place of the line above on a PC.
downloads-card-out-pc = On a drive that isn't connected
# Short: a button that opens a source's downloads.
downloads-open = Open
downloads-no-sources = No network sources
downloads-no-sources-desc = Add a source under Sources to download its videos.
downloads-empty = Nothing downloaded yet
downloads-empty-desc = Download a video from its page, or from the ⋯ beside it in a folder.
# Settings › General: where new downloads go.
settings-download-to = Download to
settings-download-to-desc = Where new downloads go. Those already downloaded stay where they are.
# Short: a chip under Download to. $size is how much room is left.
settings-download-headset = Headset · { $size } free
# In place of the line above on a PC.
settings-download-headset-pc = This PC · { $size } free
# Short: a chip under Download to: $card is the card's name, $size how much room is left.
settings-download-card = { $card } · { $size } free
# Short: a chip under Download to: the card chosen before, now out.
settings-download-card-out = { $card } · not inserted
# In place of the line above on a PC.
settings-download-card-out-pc = { $card } · not connected
## Settings › Bluetooth and USB

# Short: a settings tab for keyboards, mice, trackpads, media remotes and gamepads plugged in by USB or paired over Bluetooth.
settings-bluetooth-usb = Bluetooth and USB
# Heading over the connected keyboards, mice, remotes and gamepads.
settings-km-devices = Devices
settings-km-connected = Connected · { $devices }
settings-km-none = None connected · Pair one in Steam Settings › Bluetooth, or plug it in by USB
# The devices are connected, but the system doesn't let FramePlayerX read them.
settings-km-permission = Connected · { $devices }, but FramePlayerX isn't allowed to read them
# Heading over the switch for pointing with the head.
settings-km-keys = Keyboard and gamepad
# A switch: the head moves the dot, as with hands-free navigation, but holding
# it still presses nothing.
settings-km-head = Point with your head
# "Click" is what the shortcut is called (action-click).
settings-km-head-desc = The dot follows your head, and a key or gamepad button set to Click presses what it is on. The screen and menus stay where they are.
# In place of the line above while the switch can't be used.
settings-km-head-hands-free = Hands-free navigation is on, and already points with your head.
# Heading over the mouse and trackpad settings.
settings-km-mouse = Mouse and trackpad
settings-km-pointer-speed = Pointer speed
settings-km-pointer-speed-desc = How fast the dot moves across the menus and picture.
settings-km-wheel-video = Scroll wheel over video
settings-km-wheel-video-desc = Pointing at a menu always scrolls that menu.
settings-km-natural-scroll = Natural scrolling
settings-km-natural-scroll-desc = Scroll menus the way the wheel turns, like a touchpad.
settings-km-left-click = Left click
settings-km-left-drag = Left drag on empty space
settings-km-left-drag-desc = Move a flat screen round you and up or down, or turn a 180° or 360° picture
settings-km-alt-drag = Hold Alt + left drag
settings-km-alt-drag-desc = Move a panel, or swing a flat screen round you
# Heading over the view and panel shortcuts.
settings-km-view-panels = View and panels
# Shown on a shortcut row while waiting for a key, a mouse button or a gamepad button.
settings-km-press-input = Press a key, mouse button or gamepad button…
# Shown when an action has no keys or buttons assigned.
settings-km-unbound = None
# Toast when assigning $input removes it from $action.
toast-km-rebound = Moved { $input } from { $action }

# Short: the buttons of a PlayStation gamepad, by the shape on them.
pad-cross = Cross
pad-circle = Circle
pad-square = Square
pad-triangle = Triangle
# Short: a gamepad's sticks; an arrow after it says which way one is pushed.
pad-left-stick = Left stick
pad-right-stick = Right stick
# Short: a button of a gamepad FramePlayerX has no name for, by its number.
pad-button = Button { $number }
# Toast when changing playback speed ($speed is 0.5, 1, 1.25…).
toast-speed = Speed { $speed }×

# Keyboard and mouse actions beyond the controller button actions.
action-volume-up = Volume up
action-volume-down = Volume down
action-tracks-panel = Audio and subtitles panel
action-speed-down = Slower playback
action-speed-up = Faster playback
action-tilt-up = Tilt picture up
action-tilt-down = Tilt picture down
action-turn-left = Turn picture left
action-turn-right = Turn picture right
action-zoom-in = Zoom in
action-zoom-out = Zoom out
action-raise = Raise yourself
action-lower = Lower yourself

# Short: mouse button names shown on shortcut chips.
mouse-right = Right click
mouse-middle = Middle click
mouse-back = Mouse back
mouse-forward = Mouse forward

# Short: key names on shortcut chips, as keyboards print them.
key-escape = Esc
key-tab = Tab
key-space = Space
key-enter = Enter
key-backspace = Backspace
key-delete = Del
key-insert = Ins
key-home = Home
key-end = End
key-page-up = PgUp
key-page-down = PgDn
key-numpad-enter = Num Enter
key-ctrl = Ctrl
key-alt = Alt
key-shift = Shift
# Short: media keys on keyboards and remotes.
key-media-play = Media Play
key-media-stop = Media Stop
key-media-next = Media Next
key-media-previous = Media Prev
key-media-rewind = Media Rew
key-media-fast-forward = Media FF
key-volume-up = Vol +
key-volume-down = Vol −
key-mute = Media Mute
key-browser-back = Browser Back
key-browser-forward = Browser Fwd
key-browser-home = Browser Home

## The app's window on a PC

# The big line in the window on the PC's screen, and the line under it.
window-starting = Starting SteamVR…
window-starting-desc = Put on your headset once it's ready.
window-waiting = Waiting for your headset
# Steam Link is an app of Steam's, on the headset.
window-waiting-desc = Connect it with Steam Link, and FramePlayerX opens in it.
window-running = FramePlayerX is in your headset
window-running-desc = While this window is in front, your keyboard and mouse control the player. Press Alt+Tab to use them elsewhere, or take the headset off. Close this window to quit.
# A message box on the PC's screen, with what went wrong under it.
window-failed = FramePlayerX had to close.
window-no-steamvr = Check that SteamVR is installed, that it starts, and that it is the current OpenXR runtime in its settings.
# Shown in that window first on a PC with several graphics chips (a
# processor's own, a graphics card), over a list of their names.
window-chip = Graphics chip
window-chip-desc = SteamVR and FramePlayerX run on the one you pick.
# The button under the list.
window-start = Start
# Listed under Devices on a PC (settings-km-connected).
window-devices = Keyboard and mouse, while FramePlayerX's window is in front on your PC
window-gamepad = Xbox gamepad

## OneDrive source setup

source-kind-onedrive-desc = Your Microsoft OneDrive: sign in with a code on your phone or computer, no password typed here
# Short: the Microsoft account the source signs in to.
onedrive-sign-in = Microsoft account
onedrive-sign-in-desc = Get a code, then enter it on your phone or computer at the address shown and sign in to Microsoft.
onedrive-waiting = On your phone or computer, visit this address, enter the code and sign in:
onedrive-expired = This code has expired. Get another code and try again.
onedrive-signed-in = Signed in as { $account }
# Short: the ID of the Azure app registration the headset signs in as.
onedrive-client-id = App (client) ID
onedrive-client-id-desc = This build has no OneDrive app of its own: enter the app (client) ID of your Azure app registration. The user guide says how to make one.
onedrive-sign-in-required = Sign in to your Microsoft account before saving.
