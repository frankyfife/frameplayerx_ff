//! The application: owns the services, the open video and the panels, and
//! turns controller input into UI events and playback commands each frame.

mod actions;
mod cast;
mod diagnostics;
mod downloads;
mod frame;
mod input;
mod onedrive;
mod plex;
mod remote;
mod seek_preview;
mod sources;
mod subtitle_search;
mod tasks;
mod typing;

use frame::{escape, key};
use tasks::Job;

use crate::hands_free;
use crate::jobs::Jobs;
use crate::playback::{self, OpenRequest, Opened, Playback};
use crate::services::Services;
use crate::settings::{
    ADJUST_BESIDE_DEG, BAR_DOWN_DEG, PERF_DISTANCE, SCREEN_HEIGHT_MAX, SCREEN_WIDTH, Settings,
    UI_SCALES, straight_down,
};
use crate::ui::{
    self, Action, Browse, QuickConnect, Screen, SourcePage, SourceView, UiState, UpdateStatus, View,
};
use crate::world::{
    Panel, Pointer, above_floor, anchor_facing, anchor_from_head, corner_scale, flat_screen_pose,
    follow, near_corner, on_screen, place, place_around, place_below, player_frame,
    screen_lift_deg, screen_point, turned_with_picture,
};
use fp_core::PlaybackStatus;
use fp_core::format::Projection;
use fp_core::view::BackgroundEnvironment;
use fp_library::{Library, PlaylistId};
use fp_media::{PlayerState, VideoFrame};
use fp_render::{QuadDraw, Renderer, VideoParams};
use fp_xr::Hand;
use glam::{Mat4, Quat, Vec2, Vec3};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

/// Per-frame input from the XR session (or the preview simulator).
#[derive(Clone, Copy, Debug, Default)]
pub struct FrameInput {
    /// Seconds since start.
    pub time: f64,
    pub dt: f32,
    pub head: Option<(Vec3, Quat)>,
    /// The head pose while it is tracked and the session has input focus:
    /// what hands-free navigation points with.
    pub head_aim: Option<(Vec3, Quat)>,
    pub hands: [Hand; 2],
    pub passthrough_available: bool,
    /// The compositor can draw panels and rays as quad layers (OpenXR);
    /// otherwise (the desktop preview) everything is drawn into the eyes.
    pub layers: bool,
    /// Render-thread time of the previous frame, ms, and the display's
    /// refresh rate (OpenXR), for the performance overlay.
    pub frame_ms: Option<f32>,
    pub display_hz: Option<f32>,
    /// The system recentered (the Steam button held) since the last frame.
    pub recentred: bool,
    /// True while the OpenXR session does not have focus (e.g. SteamVR
    /// dashboard open); physical keyboard and mouse events are ignored.
    pub unfocused: bool,
    /// The headset was taken off and is still off.
    pub headset_off: bool,
    /// The floor's height in the play space, metres, where the runtime
    /// knows it.
    pub floor: Option<f32>,
}

/// A panel or pointer ray for the compositor to draw as its own quad layer,
/// so it stays put as the head moves.
#[derive(Clone, Copy, Debug)]
pub enum LayerDraw {
    Panel {
        /// Stable per panel: the layer's swapchain is kept under it.
        key: u64,
        panel: fp_render::PanelId,
        px: [u32; 2],
        pose: Mat4,
        size: Vec2,
    },
    Ray {
        /// The active hand's ray is the brighter one.
        active: bool,
        pose: (Vec3, Quat),
        size: Vec2,
    },
    /// The pointer's dot, facing out of the panel it is on.
    Dot { pose: (Vec3, Quat), size: Vec2 },
}

/// What to draw and do this frame.
pub struct FrameOutput {
    pub frame: Option<Arc<VideoFrame>>,
    pub video: VideoParams,
    pub quads: Vec<QuadDraw>,
    /// Drawn on top of the eyes' pictures, in order (see [`LayerDraw`]).
    pub layers: Vec<LayerDraw>,
    pub passthrough: bool,
    /// (hand, amplitude, milliseconds)
    pub buzz: Vec<(usize, f32, i64)>,
    pub quit: bool,
    /// With `quit`: start again.
    pub restart: bool,
}

const MAIN: usize = 0;
const BAR: usize = 1;
const ADJUST: usize = 2;
const KEYBOARD: usize = 3;
/// The audio and subtitles picker, above the control bar.
const TRACKS: usize = 4;
/// Show controls, below the picture while the control bar is hidden: with
/// hands-free navigation there is no trigger to bring the bar back.
const WAKE: usize = 5;
/// How far down it is: about where the bar starts, and clear of what you
/// watch, as a default screen's bottom edge is about 23° down and a cinema's
/// screen may stand well above you.
const WAKE_DOWN_DEG: f32 = 36.0;
/// Metres away.
const WAKE_DISTANCE: f32 = 1.05;
/// Show controls shows only while the head points this close to it, so it is
/// out of sight while you watch.
const WAKE_REVEAL_DEG: f32 = 10.0;
/// Its panel, mostly clear, reaches as far as that at the smallest interface
/// size too: wherever the key shows, so does the dot to bring onto it.
const WAKE_PX: [u32; 2] = [560, 560];
/// A toast over the video, above where the control bar sits. Nothing to point
/// at, so the rays pass through it and don't show for it.
const TOAST: usize = 6;
/// The time of day and when the video ends, above the control bar's left end
/// and shown with it. Nothing to point at, like the toast.
const CLOCK: usize = 7;
/// The clock pill's widest, in points.
const CLOCK_PTS: f32 = 440.0;
/// Skip intro, Skip credits or Up next, above the control bar's right end
/// while the server's markers offer one, with the bar shown or not.
const SKIP: usize = 8;
/// How long a toast stays over the video.
const VIDEO_TOAST_SECS: f32 = 3.0;
/// The control bar's body in pixels.
const BAR_PX: [u32; 2] = [1400, 268];
/// Metres per pixel of the control bar and of the picker on it.
const BAR_M_PER_PX: f32 = 1.2 / 1400.0;
/// The audio and subtitles picker's body in pixels: as wide as what the
/// control bar holds (inside its margins, of points 1.25 pixels each), so
/// that the picker can reach from end to end of it.
const PICKER_PX: [u32; 2] = [BAR_PX[0] - 2 * ui::player::BAR_MARGIN as u32 * 5 / 4, 560];
/// The performance overlay's quad layer (the panels' are their indices).
const PERF_LAYER: u64 = 9;
/// The panels with a strip of keys beside them that scroll their lists
/// hands-free, and the strips' first quad layer.
const SCROLLED: [usize; 3] = [MAIN, ADJUST, TRACKS];

/// How often the battery is read: it changes by a percent in minutes.
const BATTERY_EVERY: Duration = Duration::from_secs(30);
const SCROLL_LAYER: u64 = PERF_LAYER + 1;
/// How much nearer (metres) a panel drawn under another must get before it
/// is drawn over it instead (see `App::compose`).
const LAYER_ORDER_SLACK: f32 = 0.1;
/// A scroll strip's width in points: two keys and the room round them (see
/// `ui::widgets::scroll_strip`).
const SCROLL_STRIP_PTS: f32 = 120.0;
/// The performance overlay's place when routing input: after the panels that
/// take it, which the toast doesn't.
const PERF: usize = TOAST;
const PERF_WIDTH_M: f32 = 0.47;
/// How far below where you face the browse panel sits, degrees: what is in
/// front of you is a little below eye level (the panel's top bar, Quit
/// among it, is then about level with your eyes). It stands upright there,
/// like a flat screen, rather than tilting back towards your eyes.
const BELOW_DEG: f32 = 7.0;

/// How long a video may take to open before the app gives up on it. A
/// server that never sends a frame (a live transcode it can't keep up with)
/// would otherwise leave "Opening …" up for good.
const OPEN_TIMEOUT: Duration = Duration::from_secs(45);
/// How long a video opens with the controls hidden before a toast says so;
/// a quicker one shows nothing.
const SLOW_OPEN: Duration = Duration::from_millis(500);

/// How long Free decoder automatically waits to do so again. Steam's browser
/// stops using the GPU once its GPU process has ended three times, and
/// forgets one every five minutes (Chromium's `gpu_process_host.cc`).
const FREE_DECODER_REST: Duration = Duration::from_secs(6 * 60);

/// How often settings that couldn't be saved are tried again.
const SETTINGS_RETRY: Duration = Duration::from_secs(10);

struct FolderPlayAll {
    source: String,
    location: Option<String>,
    /// The video opened from the folder, already playing, that what's found
    /// becomes Up next around; without it, what's found plays from the top.
    from: Option<String>,
    state: FolderPlayAllState,
    /// Locations of videos deleted since it started, left out of what it
    /// found.
    deleted: Vec<String>,
}

enum FolderPlayAllState {
    Scanning(Arc<AtomicBool>),
    /// Done, past a subfolder that couldn't be read.
    Partial {
        requests: Vec<OpenRequest>,
        /// The video limit, when the walk also reached it.
        limit: Option<usize>,
    },
}

impl FolderPlayAllState {
    fn matches_scan(&self, cancel: &Arc<AtomicBool>) -> bool {
        matches!(self, Self::Scanning(active) if Arc::ptr_eq(active, cancel))
    }

    fn status(&self) -> Option<ui::folders::PlayAllStatus> {
        match self {
            Self::Scanning(cancel) if !cancel.load(std::sync::atomic::Ordering::Relaxed) => {
                Some(ui::folders::PlayAllStatus::Scanning)
            }
            Self::Scanning(_) => None,
            Self::Partial { requests, .. } => Some(ui::folders::PlayAllStatus::Partial {
                count: requests.len(),
            }),
        }
    }
}

pub struct App {
    pub settings: Settings,
    /// The settings last applied.
    saved: Settings,
    /// When saving the settings last failed; it is tried again.
    unsaved_since: Option<Instant>,
    /// The latest Quick Connect pairing code request.
    quick_connect_request: u64,
    services: Services,
    pub ui: UiState,
    thumbs: ui::thumbs::Thumbs,
    /// A toast said what the metadata worker is doing (see `poll_worker`).
    worker_told: bool,
    /// The Up next card's pictures: a panel draws only textures loaded into
    /// its own context.
    skip_thumbs: ui::thumbs::Thumbs,
    panels: [Panel; 9],
    seek_preview: Option<seek_preview::SeekPreview>,
    subs: Panel,
    /// Beside each of [`SCROLLED`], in that order.
    scroll_strips: [Panel; 3],
    /// The performance overlay, its sampler and readings while it shows, and
    /// what it last showed.
    perf: Panel,
    perf_monitor: Option<crate::perf::Monitor>,
    perf_readings: Option<crate::perf::Readings>,
    perf_shown: ui::perf::Overlay,
    /// The panels' quad layers last frame, back to front.
    layer_order: Vec<u64>,
    sub_key: String,
    sub_textures: Vec<egui::TextureHandle>,
    /// The subtitle panel holds a 3D video's pictures, an eye's on each half.
    subs_split: bool,
    /// Sets subtitle text in any script, once its fonts have loaded.
    sub_shaper: Option<ui::subtitle_text::SubtitleText>,
    sub_fonts: Jobs<ui::subtitle_text::SubtitleText>,
    /// ASS or SSA subtitles drawn onto a flat picture.
    styled: Option<crate::styled_subtitles::StyledSubtitles>,
    /// The opened video and the track `styled` draws.
    styled_for: Option<(u64, Arc<str>)>,
    /// They are on the picture.
    styled_shown: bool,
    pointer: Pointer,
    aim_steady: crate::stabilize::AimStabilizer,
    /// The headset's battery, beside the clocks, and when to read it next.
    pub battery: Option<crate::battery::Battery>,
    pub battery_due: Instant,
    head_pointer: hands_free::HeadPointer,
    evdev: Option<crate::evdev::EvdevReader>,
    injected_km: Vec<crate::evdev::KmEvent>,
    /// Composes Chinese or Japanese typed on the on-screen keyboard.
    ime: Option<crate::ime::Ime>,
    /// One that couldn't start: its keyboard is the English one from then on.
    ime_failed: Option<crate::ime::Method>,
    clipboard: crate::clipboard::Clipboard,
    /// The panel and the text field the last paste goes into.
    pasting: Option<(usize, egui::Id)>,
    mouse: crate::mouse::MousePointer,
    km_controls: crate::mouse::KmControls,
    km_click: crate::mouse::Click,
    /// The head can point, as the panels last heard: with hands-free
    /// navigation, or Point with your head and something to click with.
    head_ui: bool,
    pub playback: Option<Playback>,
    open_seq: u64,
    reopen_tracks: bool,
    /// `open_seq` of an open to try the hardware decoder again, which says
    /// so once it plays in hardware.
    hardware_retry_open: Option<u64>,
    /// `open_seq` of a reopen after Free decoder: says how it went once
    /// opened, and doesn't offer Free decoder again if it still fell back.
    freed_decoder_open: Option<u64>,
    /// When Steam's browser helpers were last ended.
    decoder_freed_at: Option<Instant>,
    subtitle_search: subtitle_search::Service,
    /// When the video being opened was asked for.
    open_started: Instant,
    /// The video being opened replaces one watched with the controls
    /// hidden, so they stay hidden.
    open_hidden: bool,
    cast: cast::Cast,
    /// The headset was off last frame ([`FrameInput::headset_off`]).
    headset_off: bool,
    jobs: Jobs<Job>,
    /// What tells the scan of each share being scanned to give up.
    share_scans: HashMap<String, Arc<AtomicBool>>,
    folder_play_all: Option<FolderPlayAll>,
    anchor: Option<Mat4>,
    cinema: frame::Cinema,
    reanchor: bool,
    ui_visible: bool,
    /// The held thumbstick is moving along the seek bar.
    stick_scrub: Option<StickScrub>,
    show_browser: bool,
    last_activity: Instant,
    /// Each hand's ray direction when it last counted as moving.
    activity_aim: [Option<Vec3>; 2],
    controls: crate::controls::Controls,
    /// Yaw/pitch when a dome drag began.
    drag_start: Option<(f32, f32)>,
    /// A flat screen's yaw and height when a move began.
    move_start: Option<(f32, f32)>,
    /// A flat screen's corner held by a grip, resizing it.
    screen_resize: Option<ScreenResize>,
    /// The bracket to show at a flat screen's corner: its pose, shape,
    /// corner and whether it is held (see `corner_bracket`).
    corner_cue: Option<(Mat4, Vec3, Vec2, bool)>,
    /// The corner the laser was near last frame, to tick as it comes onto one.
    corner_hover: Option<Vec2>,
    /// The aurora's floor round a flat screen, which it stays above.
    floor_shown: Option<f32>,
    /// Where the aurora's floor is centred and which way its tiles run:
    /// where you stood and faced at the last recenter, level.
    surroundings: Option<(Vec3, Quat)>,
    /// The house lights of the aurora or your room round the open video (see
    /// `lights_at`).
    background_lights: f32,
    /// The flat screen as last drawn (see [`Renderer::screen_shape`]).
    screen_shape: Option<Vec3>,
    panel_drag: Option<PanelDrag>,
    /// Where the adjust panel was placed from when the trigger went down on
    /// it (see `place_panels`).
    adjust_hold: Option<Mat4>,
    /// Where the panels that move sit now (saved when let go).
    offsets: crate::settings::PanelOffsets,
    /// The list the open video came from, for next/previous.
    /// Up next.
    queue: crate::queue::Queue,
    last_status: Option<PlaybackStatus>,
    /// When the web remote's details were last built.
    remote_details_at: Instant,
    /// The open video's picture for the web remote, by its location.
    remote_picture: Option<(String, Option<std::path::PathBuf>)>,
    update: Option<fp_updater::Update>,
    /// Counts update checks, so a check for a channel the user has since
    /// left is dropped.
    update_check: u64,
    /// The check made at start, which says when it finds a newer version,
    /// and what it says, waiting for the library panel to show.
    start_check: Option<u64>,
    update_notice: Option<String>,
    /// Another copy was started and quit again, as this one is open: to be
    /// said once it can be read, not behind SteamVR's dashboard.
    already_open: bool,
    /// Removable drives seen at the last check, and when that was.
    mounts: Vec<fp_core::volume::Volume>,
    mounts_checked: Instant,
    /// Drives FramePlayerX has tried to mount since they were inserted.
    mount_tried: Vec<String>,
    /// Feed scenes (source, URL) waiting for their details, and how many
    /// are being fetched.
    feed_queue: std::collections::VecDeque<(String, String)>,
    feed_busy: usize,
    feed_ratings: Arc<sources::FeedRatings>,
    /// The downloads' generation last shown.
    downloads_seen: u64,
    quit: bool,
    restart: bool,
}

/// A held thumbstick moving along the seek bar.
struct StickScrub {
    /// The video's `open_seq`.
    open: u64,
    /// Whether the controls, and the library over them, showed before.
    controls: bool,
    browser: bool,
}

/// A panel held by a grip: which panel and hand, and where the hand pointed
/// and the panel was (turn, tilt and height) when this way of moving it
/// began.
#[derive(Clone, Copy)]
struct PanelDrag {
    panel: usize,
    hand: usize,
    /// Tilting it to face you as it goes (grip and trigger) rather than
    /// moving it straight (the grip alone).
    tilts: bool,
    start: (f32, f32),
    from: [f32; 2],
    raised: f32,
    steady: crate::controls::Steady,
}

/// A flat screen's corner held by a grip: which hand and corner (x and y
/// each 1 or -1), where the hand pointed when it took hold, and the width
/// the screen had then.
#[derive(Clone, Copy)]
struct ScreenResize {
    hand: usize,
    corner: Vec2,
    start: (f32, f32),
    from: f32,
    steady: crate::controls::Steady,
}

fn panel(px: [u32; 2], width_m: f32, ppp: f32) -> Panel {
    let size = Vec2::new(width_m, width_m * px[1] as f32 / px[0] as f32);
    Panel::new(px, size, ppp)
}

/// A panel whose body is `px` pixels and `width_m` wide, floating with
/// room round it for its shadow (ui::widgets::SHADOW_ROOM) at the same
/// scale.
/// A [`floating_panel`] with a fixed layout (the control bar, the
/// keyboard), which grows with Settings › Interface size: its texture is
/// fine enough for the largest size from the start.
fn growing_panel(px: [u32; 2], width_m: f32, ppp: f32) -> Panel {
    let s = *UI_SCALES.end();
    let px = px.map(|n| (n as f32 * s).round() as u32);
    floating_panel(px, width_m, ppp * s).growing()
}

/// The clock's panel, growing with the control bar at its scale: room round
/// the pill for its shadow, but below, where the bar is.
fn clock_panel() -> Panel {
    let room = ui::widgets::SHADOW_ROOM;
    let pts = [
        CLOCK_PTS + (room.left + room.right) as f32,
        room.top as f32 + ui::player::CLOCK_HEIGHT + ui::player::CLOCK_GAP,
    ];
    let ppp = 1.25 * *UI_SCALES.end();
    let px = pts.map(|n| (n * ppp).round() as u32);
    panel(px, pts[0] * 1.25 * BAR_M_PER_PX, ppp).growing()
}

/// Fine enough for the largest interface size, like the control bar.
fn perf_panel() -> Panel {
    let finest = *UI_SCALES.end();
    let px = ui::perf::PANEL_PTS.map(|n| (n as f32 * finest).round() as u32);
    let mut perf = panel(px, PERF_WIDTH_M, finest).growing();
    perf.display_only = true;
    perf
}

/// The strip of scroll keys beside `owner`: as tall as it, with points the
/// same size, so each key sits level with its list. Wide enough for the
/// largest interface size, unless the owner grows instead.
fn scroll_strip_panel(owner: &Panel) -> Panel {
    let most = if owner.grows() { 1.0 } else { *UI_SCALES.end() };
    let width = (SCROLL_STRIP_PTS * owner.ppp * most).round() as u32;
    let metres_per_px = owner.base_size().x / owner.px[0] as f32;
    let strip = Panel::new(
        [width, owner.px[1]],
        Vec2::new(width as f32 * metres_per_px, owner.base_size().y),
        owner.ppp,
    );
    if owner.grows() {
        strip.growing()
    } else {
        strip
    }
}

fn floating_panel(px: [u32; 2], width_m: f32, ppp: f32) -> Panel {
    let room = ui::widgets::SHADOW_ROOM;
    let extra = [
        ((room.left + room.right) as f32 * ppp).round() as u32,
        ((room.top + room.bottom) as f32 * ppp).round() as u32,
    ];
    let full = [px[0] + extra[0], px[1] + extra[1]];
    panel(full, width_m * full[0] as f32 / px[0] as f32, ppp)
}

impl App {
    pub fn new(settings: Settings, library: Library) -> App {
        App::build(settings, library, false)
    }

    /// Only the page asking to update FramePlayerX, for a library this
    /// version can't use ([`fp_library::Error::TooNew`]).
    pub fn outdated(settings: Settings) -> fp_library::Result<App> {
        Ok(App::build(settings, Library::open_in_memory()?, true))
    }

    fn build(settings: Settings, library: Library, outdated: bool) -> App {
        crate::i18n::set_language(&settings.interface_language());
        crate::clock::set_24_hour(settings.clock_24_hour);
        let services = Services::new(&settings, library, outdated);
        let thumbs = ui::thumbs::Thumbs::new(services.opener.clone(), services.images.clone(), 3);
        let skip_thumbs =
            ui::thumbs::Thumbs::new(services.opener.clone(), services.images.clone(), 1);
        let mut panels = [
            floating_panel([1600, 1000], 1.8, 1.25),
            growing_panel(BAR_PX, BAR_PX[0] as f32 * BAR_M_PER_PX, 1.25),
            floating_panel([900, 1020], 0.75, 1.25),
            growing_panel([1200, 540], 1.0, 1.25),
            // As fine as the bar it sits on, and growing with it.
            growing_panel(PICKER_PX, PICKER_PX[0] as f32 * BAR_M_PER_PX, 1.25),
            // As fine as the bar it stands in for.
            growing_panel(WAKE_PX, WAKE_PX[0] as f32 * BAR_M_PER_PX, 1.25),
            growing_panel([1100, 90], 1100.0 * BAR_M_PER_PX, 1.25),
            clock_panel(),
            growing_panel([760, 240], 760.0 * BAR_M_PER_PX, 1.25),
        ];
        panels[BAR].refresh = Some(Duration::from_millis(250));
        panels[ADJUST].refresh = Some(Duration::from_millis(1000));
        panels[TRACKS].refresh = Some(Duration::from_millis(1000));
        panels[TOAST].refresh = Some(Duration::from_millis(100));
        panels[CLOCK].refresh = Some(Duration::from_millis(1000));
        panels[MAIN].refresh = Some(Duration::from_millis(1000));
        let subs = panel([1600, 320], 1.6, 1.0);
        let perf = perf_panel();
        let scroll_strips = SCROLLED.map(|owner| scroll_strip_panel(&panels[owner]));
        subs.ctx
            .style_mut(|s| s.visuals.panel_fill = egui::Color32::TRANSPARENT);
        let sub_fonts = Jobs::new();
        sub_fonts.spawn("fp-fonts", ui::subtitle_text::SubtitleText::load);
        let subtitle_search = subtitle_search::Service::new();
        let mut app = App {
            saved: settings.clone(),
            unsaved_since: None,
            quick_connect_request: 0,
            settings,
            services,
            ui: UiState {
                outdated,
                ..UiState::default()
            },
            thumbs,
            worker_told: false,
            skip_thumbs,
            panels,
            seek_preview: None,
            subs,
            scroll_strips,
            perf,
            perf_monitor: None,
            perf_readings: None,
            perf_shown: Default::default(),
            layer_order: Vec::new(),
            sub_key: String::new(),
            sub_textures: Vec::new(),
            subs_split: false,
            sub_shaper: None,
            sub_fonts,
            styled: None,
            styled_for: None,
            styled_shown: false,
            pointer: Pointer::default(),
            aim_steady: Default::default(),
            battery: crate::battery::read(),
            battery_due: Instant::now() + BATTERY_EVERY,
            head_pointer: hands_free::HeadPointer::default(),
            evdev: None,
            injected_km: Vec::new(),
            ime: None,
            ime_failed: None,
            clipboard: Default::default(),
            pasting: None,
            mouse: crate::mouse::MousePointer::default(),
            km_controls: crate::mouse::KmControls::default(),
            km_click: Default::default(),
            head_ui: false,
            playback: None,
            open_seq: 0,
            reopen_tracks: false,
            hardware_retry_open: None,
            freed_decoder_open: None,
            decoder_freed_at: None,
            subtitle_search,
            open_started: Instant::now(),
            open_hidden: false,
            cast: cast::Cast::default(),
            headset_off: false,
            jobs: Jobs::new(),
            share_scans: HashMap::new(),
            folder_play_all: None,
            anchor: None,
            cinema: frame::Cinema::default(),
            reanchor: true,
            ui_visible: true,
            stick_scrub: None,
            show_browser: true,
            last_activity: Instant::now(),
            activity_aim: [None; 2],
            controls: Default::default(),
            drag_start: None,
            move_start: None,
            screen_resize: None,
            corner_cue: None,
            corner_hover: None,
            floor_shown: None,
            surroundings: None,
            background_lights: 1.0,
            screen_shape: None,
            panel_drag: None,
            adjust_hold: None,
            offsets: Default::default(),
            queue: Default::default(),
            last_status: None,
            remote_details_at: Instant::now(),
            remote_picture: None,
            update: None,
            update_check: 0,
            start_check: None,
            update_notice: None,
            already_open: false,
            mounts: crate::drives::removable_mounts(),
            // In the past, so the first check (and mount) runs at once.
            mounts_checked: Instant::now()
                .checked_sub(Duration::from_secs(60))
                .unwrap_or_else(Instant::now),
            mount_tried: Vec::new(),
            feed_queue: Default::default(),
            downloads_seen: 0,
            feed_busy: 0,
            feed_ratings: Arc::default(),
            quit: false,
            restart: false,
        };
        app.offsets = app.settings.panel_offsets;
        app.apply_ui_scale();
        if outdated {
            app.check_updates();
            return app;
        }
        app.refresh_subtitle_account();
        app.maintain_subtitle_downloads();
        app.clear_old_updates();
        app.check_last_run();
        app.scan_libraries(|_| true, false, false);
        app.connect_devices();
        if app.settings.check_updates && fp_updater::RELEASE_PUBLIC_KEY.is_some() {
            app.check_updates();
            app.start_check = Some(app.update_check);
        }
        app
    }

    /// Starts reading keyboards, mice and gamepads from `/dev/input/event*`
    /// (called in `run_xr`, left off in unit tests and `--preview` so host
    /// typing never leaks into scripted runs).
    pub fn enable_evdev(&mut self) {
        let reader = crate::evdev::EvdevReader::new();
        self.ui.km_status = reader.status();
        self.evdev = Some(reader);
    }

    /// Queues a synthetic keyboard, mouse or gamepad event (for `--preview`
    /// and tests).
    pub fn push_km(&mut self, event: crate::evdev::KmEvent) {
        self.injected_km.push(event);
    }

    /// Settings › Interface size, on every panel.
    fn apply_ui_scale(&mut self) {
        let scale = self
            .settings
            .ui_scale
            .clamp(*UI_SCALES.start(), *UI_SCALES.end());
        for p in self.panels.iter_mut().chain(&mut self.scroll_strips) {
            p.set_scale(scale);
        }
        self.perf.set_scale(scale);
        if let Some(preview) = self.seek_preview.as_mut() {
            preview.panel.set_scale(scale);
        }
    }

    pub fn set_about(&mut self, about: Vec<(String, String)>) {
        self.ui.about = about;
    }

    /// Opens a location (path or URL) as if picked in the UI.
    pub fn open(&mut self, req: OpenRequest) {
        self.apply(Action::Open(req));
    }

    /// One line about the open video and the UI, for the preview harness.
    pub fn status_line(&self) -> String {
        let ui = format!(
            "ui_visible={} browser={} adjust={} tracks={}",
            self.ui_visible, self.show_browser, self.ui.adjust_open, self.ui.tracks_open
        );
        match &self.playback {
            Some(p) => format!(
                "{} playing={} state={:?} pos={:.1}/{:.1} vol={:.2} zoom={:.2} yaw={:.1} pitch={:.1} \
                 queue={}/{} paused={} {ui}",
                p.title,
                p.transcoding.as_ref().map_or("file", |t| t.label.as_str()),
                p.player.state(),
                p.player.position(),
                p.player.duration(),
                p.player.volume(),
                p.settings.zoom,
                p.settings.yaw,
                p.settings.pitch,
                self.queue.pos + 1,
                self.queue.items.len(),
                p.player.is_paused()
            ),
            None => format!("no video, screen={:?} {ui}", self.ui.screen),
        }
    }

    /// World position of a fractional point on a visible panel (tests).
    fn panel_index(name: &str) -> Option<usize> {
        Some(match name {
            "main" => MAIN,
            "bar" => BAR,
            "adjust" => ADJUST,
            "keyboard" => KEYBOARD,
            "tracks" => TRACKS,
            "wake" => WAKE,
            "toast" => TOAST,
            "clock" => CLOCK,
            "skip" => SKIP,
            _ => return None,
        })
    }

    /// Repaints every panel next frame (the preview changed the UI state).
    pub fn repaint_all(&mut self) {
        for p in self.panels.iter_mut().chain(&mut self.scroll_strips) {
            p.request_repaint();
        }
    }

    /// The renderer's image of a visible panel, for preview screenshots.
    pub fn panel_id(&self, name: &str) -> Option<fp_render::PanelId> {
        let p = match name {
            "subs" => &self.subs,
            "perf" => &self.perf,
            "scroll" => &self.scroll_strips[0],
            "seek-preview" => &self.seek_preview.as_ref()?.panel,
            _ => &self.panels[Self::panel_index(name)?],
        };
        p.visible.then_some(p.id).flatten()
    }

    pub fn panel_point(&self, name: &str, x: f32, y: f32) -> Option<Vec3> {
        let p = match name {
            "perf" => &self.perf,
            "scroll" => &self.scroll_strips[0],
            _ => &self.panels[Self::panel_index(name)?],
        };
        if !p.visible {
            return None;
        }
        let pts = p.points();
        Some(p.world_point(egui::pos2(x * pts.x, y * pts.y)))
    }

    /// Saves and applies settings edited through the UI.
    fn sync_settings(&mut self) {
        if self.settings == self.saved {
            if self
                .unsaved_since
                .is_some_and(|t| t.elapsed() > SETTINGS_RETRY)
            {
                self.save_settings();
            }
            return;
        }
        if self.settings.remote != self.saved.remote {
            self.services.apply_remote(&self.settings);
        }
        if self.settings.haptics_enabled != self.saved.haptics_enabled
            || self.settings.haptics != self.saved.haptics
        {
            self.services.set_haptics(&self.settings);
            if self.settings.haptics_enabled && !self.saved.haptics_enabled {
                self.connect_devices();
            }
        }
        if self.settings.ui_scale != self.saved.ui_scale {
            self.apply_ui_scale();
        }
        if self.settings.clock_24_hour != self.saved.clock_24_hour {
            crate::clock::set_24_hour(self.settings.clock_24_hour);
        }
        if self.settings.language != self.saved.language {
            crate::i18n::set_language(&self.settings.interface_language());
            self.services.set_remote_language();
            // Chinese or Japanese forms of the characters they share.
            for p in self.panels.iter_mut() {
                ui::theme::set_fonts(&p.ctx);
            }
        }
        if self.settings.keyboard != self.saved.keyboard {
            self.ui.keyboard.english = false;
            self.ime_failed = None;
        }
        if self.settings.audio_delay_ms != self.saved.audio_delay_ms
            && let Some(p) = &mut self.playback
        {
            p.audio_delay_ms = self.settings.audio_delay_ms;
            p.apply_timing();
        }
        if self.settings.image_cache_mb != self.saved.image_cache_mb {
            self.services.images.set_limit(self.settings.image_cache_mb);
        }
        if (self.settings.make_thumbnails, self.settings.resume_frames)
            != (self.saved.make_thumbnails, self.saved.resume_frames)
        {
            self.services.set_worker_options(&self.settings);
        }
        if self.settings.default_view.comfort_focus != self.saved.default_view.comfort_focus {
            self.panels[ADJUST].request_repaint();
        }
        self.saved = self.settings.clone();
        self.save_settings();
    }

    /// Writes the settings. A failure is shown once and tried again every
    /// [`SETTINGS_RETRY`] until it works.
    fn save_settings(&mut self) {
        match self.settings.save(&Settings::path()) {
            Ok(()) => self.unsaved_since = None,
            Err(e) => {
                if self.unsaved_since.is_none() {
                    log::warn!("saving settings: {e}");
                    self.ui
                        .toast(tr!("error-save-settings", error = e.to_string()));
                }
                self.unsaved_since = Some(Instant::now());
            }
        }
    }

    fn remote_events(&mut self) {
        for ev in self.services.remote_events() {
            match ev {
                fp_remote::RemoteEvent::Command(c) => self.player_command(c),
                fp_remote::RemoteEvent::Cast(c) => self.cast_event(c),
                fp_remote::RemoteEvent::Text(t) => {
                    // Typed on the phone: into whichever panel has a focused field.
                    if let Some(p) = self
                        .panels
                        .iter_mut()
                        .find(|p| p.visible && p.wants_keyboard())
                    {
                        p.push(egui::Event::Text(t));
                    } else if self.settings.watch_history {
                        // A search of what was watched.
                        self.ui.history.search = t;
                        self.ui.screen = Screen::History;
                        self.ui.close_details_on(Screen::History);
                        self.ui.invalidate();
                        self.show_browser = true;
                        self.ui_visible = true;
                    }
                }
            }
        }
    }

    /// What a remote asks of whatever plays.
    fn player_command(&mut self, c: fp_core::PlayerCommand) {
        use fp_core::PlayerCommand as C;
        let a = match c {
            C::Open { location } => Action::Open(OpenRequest {
                location,
                ..Default::default()
            }),
            C::Play => {
                if let Some(p) = &self.playback {
                    p.player.play();
                }
                return;
            }
            C::Pause => {
                if let Some(p) = &self.playback {
                    p.player.pause();
                }
                return;
            }
            C::TogglePause => Action::TogglePause,
            C::Seek { position } => Action::Seek(position),
            C::SeekRelative { delta } => Action::SeekRelative(delta),
            C::SetSpeed { speed } => Action::SetSpeed(speed),
            C::Stop => Action::ClosePlayback,
            C::Recenter => Action::Recenter,
            C::SetVolume { volume } => {
                self.ui.unmute_volume = None;
                Action::SetVolume(volume as f32)
            }
            C::ToggleMute => {
                self.toggle_mute();
                return;
            }
            C::Previous => Action::StepQueue(-1),
            C::Next => Action::StepQueue(1),
            C::SelectAudio { stream } => Action::SelectAudio(stream),
            C::SelectSubtitles { track } => {
                use crate::subtitles::Pick;
                Action::SelectSubtitles(match track {
                    None => Pick::Off,
                    Some(fp_core::SubtitleTrack::Stream(i)) => Pick::Stream(i),
                    Some(fp_core::SubtitleTrack::File(i)) => Pick::File(i),
                })
            }
            C::PlayQueued { index } => Action::QueueJump(index),
            // Set, not flipped: a tap the phone sends twice
            // doesn't undo itself.
            C::SetLoopVideo { on } => {
                self.settings.loop_video = on;
                return;
            }
            C::SetAutoplay { on } => {
                self.settings.autoplay = on;
                return;
            }
            C::SetLoopPlaylist { on } => {
                self.settings.loop_playlist = on;
                return;
            }
        };
        self.apply(a);
    }

    /// Publishes playback status to remotes and the haptics engine.
    fn publish_status(&mut self) {
        let Some(p) = &self.playback else {
            // Once, so remotes and haptics stop following the closed video.
            if self.last_status.take().is_some() {
                let idle = PlaybackStatus {
                    sampled_at_ms: fp_core::playback::now_ms(),
                    ..Default::default()
                };
                if let Some(h) = self.services.haptics() {
                    h.set_status(idle.clone());
                }
                if let Some(r) = &self.services.remote {
                    r.publish(&idle);
                }
            }
            return;
        };
        let s = p.status();
        let changed = match &self.last_status {
            Some(prev) => {
                fp_remote::significant_change(prev, &s, s.sampled_at_ms)
                    || s.sampled_at_ms.saturating_sub(prev.sampled_at_ms) > 1000
            }
            None => true,
        };
        if changed {
            if let Some(h) = self.services.haptics() {
                h.set_status(s.clone());
            }
            if let Some(r) = &self.services.remote {
                r.publish(&s);
            }
            self.last_status = Some(s);
        }
    }

    /// Another copy was started, and quit as this one is open.
    pub fn another_copy_started(&mut self) {
        self.already_open = true;
    }

    pub fn shutdown(mut self) {
        self.cancel_folder_play_all();
        self.close_subtitle_search();
        // Cut short the thumbnail being made, so stopping the worker below
        // does not wait for it.
        self.services.set_worker_busy(true);
        if let Some(p) = self.playback.take() {
            p.close(&self.services.library);
        }
        self.services.watch.flush(Duration::from_secs(3));
        self.sync_settings();
        if let Some(r) = self.services.remote.take() {
            r.stop();
        }
        if let Some(w) = self.services.worker.take() {
            w.stop();
        }
    }
}
