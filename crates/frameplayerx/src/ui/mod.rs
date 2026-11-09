//! The in-headset interface. Each panel's UI is a function of the app
//! state; anything that changes more than view-local state is returned as
//! an [`Action`] for the app to apply.

pub mod catalog;
pub mod controller_map;
pub mod crash;
pub mod depth;
pub mod diagnostics;
pub mod downloads;
pub mod errors;
pub mod feeds;
pub mod folders;
pub mod icons;
pub mod keyboard;
pub mod keyboard_layouts;
pub mod km_settings;
pub mod library;
pub mod local;
pub mod onedrive;
pub mod page;
pub mod perf;
pub mod player;
pub mod playlists;
pub mod plex;
pub mod premium;
pub mod queue;
pub mod settings;
pub mod sources;
pub mod subtitle_search;
pub mod subtitle_text;
pub mod theme;
pub mod thumbs;
pub mod whats_new;
pub mod widgets;

use crate::playback::OpenRequest;
use crate::settings::HapticDeviceConfig;
use fp_core::format::VideoFormat;
use fp_core::source::Entry;
use fp_library::{MediaId, PlaylistId, Query};
use fp_sources::SourceConfig;

/// `h:mm:ss` or `m:ss`.
pub fn fmt_time(t: f64) -> String {
    let t = if t.is_finite() { t.max(0.0) as u64 } else { 0 };
    let (h, m, s) = (t / 3600, (t / 60) % 60, t % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

pub fn fmt_size(bytes: u64) -> String {
    let b = bytes as f64;
    if b >= 1e9 {
        tr!("size-gb", n = format!("{:.1}", b / 1e9))
    } else if b >= 1e6 {
        tr!("size-mb", n = format!("{:.0}", b / 1e6))
    } else {
        tr!("size-kb", n = format!("{:.0}", b / 1e3))
    }
}

/// A video format, as the format panels name it ("180° side by side").
pub fn format_label(f: &VideoFormat) -> String {
    use fp_core::format::Projection;
    let projection = match f.projection {
        Projection::Flat => tr!("format-flat").to_string(),
        Projection::Equirect { h_fov, .. } => format!("{}°", h_fov.round()),
        Projection::Fisheye { fov } => {
            let fov = format!("{}", fov.round());
            tr!("format-short-fisheye", fov = fov)
        }
        Projection::Eac { h_fov } if h_fov >= 360.0 => "YouTube 360°".to_string(),
        Projection::Eac { h_fov } => format!("EAC {}°", h_fov.round()),
    };
    let stereo = layout_name(f.stereo);
    tr!("format-label", projection = projection, stereo = stereo)
}

/// A stereo layout's full name ("3D side by side").
pub fn layout_name(stereo: fp_core::format::StereoLayout) -> &'static str {
    use fp_core::format::StereoLayout;
    match stereo {
        StereoLayout::Mono => tr!("format-2d"),
        StereoLayout::SideBySide => tr!("format-3d-sbs"),
        StereoLayout::HalfSideBySide => tr!("format-3d-half-sbs"),
        StereoLayout::TopBottom => tr!("format-3d-tb"),
        StereoLayout::HalfTopBottom => tr!("format-3d-half-tb"),
        StereoLayout::FrameSequential => tr!("format-3d-frame-sequential"),
    }
}

/// Where a video's format came from.
pub fn evidence_label(e: fp_core::format::Evidence) -> &'static str {
    use fp_core::format::Evidence;
    match e {
        Evidence::User => tr!("evidence-user"),
        Evidence::Metadata => tr!("evidence-metadata"),
        Evidence::FileName => tr!("evidence-file-name"),
        Evidence::Picture => tr!("evidence-picture"),
        Evidence::AspectRatio => tr!("evidence-shape"),
        Evidence::Default => tr!("evidence-default"),
    }
}

/// A language's name in the interface's language, by its code (see
/// [`fp_core::language::LANGUAGES`]).
pub fn language_name(code: &str) -> Option<String> {
    Some(
        match code {
            "sq" => tr!("language-sq"),
            "ar" => tr!("language-ar"),
            "hy" => tr!("language-hy"),
            "eu" => tr!("language-eu"),
            "bn" => tr!("language-bn"),
            "bs" => tr!("language-bs"),
            "bg" => tr!("language-bg"),
            "my" => tr!("language-my"),
            "ca" => tr!("language-ca"),
            "zh" => tr!("language-zh"),
            "hr" => tr!("language-hr"),
            "cs" => tr!("language-cs"),
            "da" => tr!("language-da"),
            "nl" => tr!("language-nl"),
            "en" => tr!("language-en"),
            "et" => tr!("language-et"),
            "tl" => tr!("language-tl"),
            "fi" => tr!("language-fi"),
            "fr" => tr!("language-fr"),
            "gl" => tr!("language-gl"),
            "ka" => tr!("language-ka"),
            "de" => tr!("language-de"),
            "el" => tr!("language-el"),
            "gu" => tr!("language-gu"),
            "he" => tr!("language-he"),
            "hi" => tr!("language-hi"),
            "hu" => tr!("language-hu"),
            "is" => tr!("language-is"),
            "id" => tr!("language-id"),
            "ga" => tr!("language-ga"),
            "it" => tr!("language-it"),
            "ja" => tr!("language-ja"),
            "kn" => tr!("language-kn"),
            "kk" => tr!("language-kk"),
            "km" => tr!("language-km"),
            "ko" => tr!("language-ko"),
            "lo" => tr!("language-lo"),
            "lv" => tr!("language-lv"),
            "lt" => tr!("language-lt"),
            "mk" => tr!("language-mk"),
            "ms" => tr!("language-ms"),
            "ml" => tr!("language-ml"),
            "mr" => tr!("language-mr"),
            "mn" => tr!("language-mn"),
            "ne" => tr!("language-ne"),
            "no" => tr!("language-no"),
            "fa" => tr!("language-fa"),
            "pl" => tr!("language-pl"),
            "pt" => tr!("language-pt"),
            "pa" => tr!("language-pa"),
            "ro" => tr!("language-ro"),
            "ru" => tr!("language-ru"),
            "sr" => tr!("language-sr"),
            "si" => tr!("language-si"),
            "sk" => tr!("language-sk"),
            "sl" => tr!("language-sl"),
            "es" => tr!("language-es"),
            "sw" => tr!("language-sw"),
            "sv" => tr!("language-sv"),
            "ta" => tr!("language-ta"),
            "te" => tr!("language-te"),
            "th" => tr!("language-th"),
            "tr" => tr!("language-tr"),
            "uk" => tr!("language-uk"),
            "ur" => tr!("language-ur"),
            "uz" => tr!("language-uz"),
            "vi" => tr!("language-vi"),
            "cy" => tr!("language-cy"),
            _ => return None,
        }
        .to_string(),
    )
}

/// A Unix time as a short date ("12 Oct 2026").
pub fn fmt_date(unix: i64) -> String {
    let (y, m, d) = fp_sources::timeutil::civil_from_days(unix.div_euclid(86_400));
    tr!("date-short", day = d, month = m, year = y)
}

/// An HTTPS browser address. Debug omits query/fragment authorization data.
#[derive(Clone)]
pub struct WebAddress(String);

impl WebAddress {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl From<String> for WebAddress {
    fn from(value: String) -> Self {
        Self(if value.starts_with("https://") {
            value
        } else {
            format!("https://{value}")
        })
    }
}

impl From<&str> for WebAddress {
    fn from(value: &str) -> Self {
        value.to_string().into()
    }
}

impl std::fmt::Debug for WebAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WebAddress(..)")
    }
}

/// Something the UI asks the app to do.
#[derive(Clone, Debug)]
pub enum Action {
    /// Plays this video alone.
    Open(OpenRequest),
    /// Makes the list Up next and plays it from `.1` (Play all, a playlist).
    PlayAll(Vec<OpenRequest>, usize),
    /// Lists the current folder and its subfolders before starting playback;
    /// with `from`, plays that video at once and makes what's found Up next
    /// around it.
    FolderPlayAll {
        source: String,
        location: Option<String>,
        sort: fp_sources::EntrySort,
        filter: String,
        from: Option<OpenRequest>,
    },
    CancelFolderPlayAll,
    PlayFoundFolderVideos,
    /// A server grid's Play all when its first videos aren't all loaded:
    /// fetches them by `query`, then plays them as Play all does, from the
    /// one at `from` among them.
    CatalogPlayAll {
        source: String,
        query: fp_sources::CatalogQuery,
        from: usize,
    },
    /// Queues a video right after the one playing (`next`) or at the end.
    Queue {
        req: OpenRequest,
        next: bool,
    },
    /// Plays the one at this place in Up next.
    QueueJump(usize),
    /// Plays the previous (-1) or next (1) video in Up next.
    StepQueue(i32),
    QueueRemove(usize),
    QueueMove(usize, usize),
    /// Shuffles Up next, keeping the current video first.
    QueueShuffle,
    /// Keeps only the video playing in Up next.
    QueueClear,
    /// Shows Up next in the browse panel over the video.
    ShowUpNext,
    /// Adds videos to a playlist, or to a new one named `name`.
    AddToPlaylist {
        playlist: Option<PlaylistId>,
        name: String,
        reqs: Vec<OpenRequest>,
    },
    RenamePlaylist(PlaylistId, String),
    DeletePlaylist(PlaylistId),
    /// Takes out the entry at this position.
    PlaylistRemove(PlaylistId, usize),
    PlaylistMove(PlaylistId, usize, usize),
    TogglePause,
    Seek(f64),
    SeekRelative(f64),
    /// Pauses on the next frame, or the one before.
    StepFrame(bool),
    SetSpeed(f64),
    SetVolume(f32),
    /// Plays the sound through this output (`None` = the one the headset
    /// uses), the playing video's too.
    SetAudioOutput(Option<crate::audio_outputs::AudioOutput>),
    ClosePlayback,
    /// Override the format of the playing video (`None` = detected).
    SetFormat(Option<VideoFormat>),
    SaveView,
    /// The Passthrough tab changed this video's chroma key: saved at once.
    SaveKey,
    ResetView,
    /// Saves the playing video's adjustments as a new preset.
    SavePreset,
    /// Sets this preset's adjustments on the playing video.
    ApplyPreset(usize),
    AddKeyframe,
    ClearKeyframes,
    AddBookmark,
    /// Removes the viewer's bookmark at this index in the playback's markers.
    RemoveBookmark(usize),
    /// Marks the part of the video that repeats, where it plays now.
    LoopPart(PartMark),
    /// Plays this video stream of the file from where it is, and keeps it as
    /// this video's pick.
    SelectVideo(usize),
    /// Plays this audio stream, and keeps it as this video's pick.
    SelectAudio(usize),
    SelectSourceAudio(String),
    SelectSourceSubtitles(Option<String>),
    /// Shows these subtitles, and keeps them as this video's pick.
    SelectSubtitles(crate::subtitles::Pick),
    /// Moves the playing audio or the subtitles showing by this many
    /// milliseconds (later when positive), or back without a step.
    Timing(crate::playback::TrackKind, Option<i32>),
    SubtitleSearch(subtitle_search::Action),
    /// Plays the file as it is, or transcoded by the server, from where it
    /// is.
    SelectQuality(crate::playback::Quality),
    /// Puts a flat screen, the control bar, the adjust panel and the browse
    /// panel back where they start.
    ResetPlacement,
    SetFavorite(MediaId, bool),
    SetRating(MediaId, u8),
    SetUserFormat(MediaId, Option<VideoFormat>),
    RemoveFromHistory(MediaId),
    /// Scans a library now; `force` makes its thumbnails again.
    Rescan {
        source: String,
        force: bool,
    },
    /// Tries a library's videos that couldn't be read again.
    RetryFailed(String),
    ClearHistory,
    /// Stops keeping a watch history, deleting what it holds.
    TurnOffHistory,
    /// Deletes the server pictures kept on the headset.
    ClearImageCache,
    AddSource(SourceConfig, Option<usize>),
    /// Saves an edited source (the same id).
    UpdateSource(SourceConfig, Option<usize>),
    RemoveSource(String),
    /// Unlock a source with its PIN (the form says when it is wrong).
    UnlockSource {
        source: String,
        pin: String,
    },
    /// Lock a source with a PIN again.
    LockSource(String),
    /// Give a source a PIN, or take it away (`None`).
    SetSourcePin {
        source: String,
        pin: Option<String>,
    },
    /// Opens a source at its top, in the browser its kind gets.
    OpenSource(String),
    /// Lists a folder of a source.
    Browse {
        source: String,
        location: Option<String>,
    },
    /// Trusts this key for an SFTP source in place of the one it had.
    TrustKey {
        source: String,
        key: String,
    },
    /// Loads a server catalog page; the answer goes to the page
    /// that asked (`seq`).
    Catalog {
        source: String,
        seq: u64,
        load: catalog::Load,
    },
    /// Marks a catalog item as a favourite, or as watched, on the
    /// server.
    CatalogMark {
        source: String,
        id: String,
        mark: catalog::Mark,
        on: bool,
    },
    /// Plays a catalog video from one of its versions (a media
    /// source id) from now on; `None` from the tallest that fits.
    CatalogVersion {
        source: String,
        location: String,
        version: Option<String>,
    },
    /// Reads a DeoVR feed's or HereSphere API's groups and scenes.
    FeedLoad {
        source: String,
    },
    /// Fetches feed scenes' details: `front` (cards on screen) before those
    /// already waiting.
    FeedFill {
        source: String,
        urls: Vec<String>,
        front: bool,
    },
    /// Fetches everything about one scene, for its details page.
    FeedScene {
        source: String,
        url: String,
    },
    /// Marks or unmarks a feed scene as a favourite on the server.
    FeedFavorite {
        source: String,
        url: String,
        on: bool,
    },
    /// Gives a feed scene stars on the server, or takes them away (0).
    FeedRating {
        source: String,
        url: String,
        rating: u8,
    },
    /// Plays a feed scene from this file wherever it is opened (`None`:
    /// the tallest that fits).
    FeedVersion {
        source: String,
        url: String,
        version: Option<String>,
    },
    /// Asks a file's server whether it may be deleted.
    CheckDelete {
        source_id: Option<String>,
        location: String,
    },
    /// Asks a video's server whether it may be downloaded.
    CheckDownload {
        source_id: String,
        location: String,
    },
    /// Downloads a video to where Settings › General › Download to says.
    Download {
        req: OpenRequest,
        title: String,
    },
    /// Stops a download, or deletes a finished one; the video stays.
    RemoveDownload(MediaId),
    /// Tries a failed download again.
    RetryDownload(MediaId),
    /// Deletes a file for good (Delete file was pressed twice).
    DeleteFile(DeleteTarget),
    DiscoverDlna,
    /// Request a Quick Connect code from a Jellyfin/Emby server.
    QuickConnectInitiate {
        address: String,
        insecure_tls: bool,
    },
    /// Poll for Quick Connect authorization.
    QuickConnectPoll {
        address: String,
        secret: String,
        insecure_tls: bool,
    },
    PlexLinkStart,
    PlexLinkPoll {
        generation: u64,
        pin: fp_sources::plex::auth::PlexPin,
    },
    PlexConnect(fp_sources::PlexConfig),
    /// Ask Microsoft for a code to sign in to OneDrive with.
    OneDriveStart,
    /// Ask whether the code was entered.
    OneDrivePoll {
        generation: u64,
        code: fp_sources::onedrive::auth::DeviceCode,
    },
    AddDevice(HapticDeviceConfig),
    RemoveDevice(usize),
    ReconnectDevices,
    /// Unpairs every phone from the web remote.
    RegenerateToken,
    /// Whether the new device that wants to cast may.
    AnswerCast(fp_remote::CastAnswer),
    /// Every device that casts has to be allowed again.
    ForgetCastDevices,
    /// Whether casting apps can find the headset easily, for a while.
    MakeDiscoverable(bool),
    /// Pairing again after wrong codes stopped it.
    NewPairingCode,
    CheckUpdates,
    InstallUpdate,
    /// Opens an HTTPS address in Steam's browser.
    OpenWebPage(WebAddress),
    /// Send the crash report the start offered, or don't.
    SendCrashReport,
    DismissCrashReport,
    CloseWhatsNew,
    /// Settings › About › Send diagnostics, and its page's Send and close.
    OpenDiagnostics,
    SendDiagnostics,
    CloseDiagnostics,
    Recenter,
    TogglePassthrough,
    /// Settings › General › Screen follows you.
    ToggleFollow,
    /// Hands-free navigation, from its key at the top of the library.
    ToggleHandsFree,
    /// The video playing starts again when it ends.
    ToggleLoopVideo,
    /// Up next plays through.
    ToggleAutoplay,
    /// Up next starts again from the first video after the last.
    ToggleLoopPlaylist,
    /// Show the library/browser panel (during playback).
    ShowBrowser(bool),
    /// Hide the player controls (the trigger on empty space brings them
    /// back).
    HideControls,
    /// Bring the player controls back.
    ShowControls,
    /// Plays what Up next offers in the last credits.
    PlayUpNext,
    /// Hides Skip intro, Skip credits or Up next until its part is over.
    HideSkip,
    /// Opens the video playing again from where it is, to try the hardware
    /// decoder once more after it failed to start.
    RetryHardwareDecoder,
    /// Ends Steam's browser helpers holding the hardware decoder and reopens
    /// the video.
    FreeDecoder,
    Quit,
    /// Quit and start again, to run an installed update.
    Restart,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    /// Everything watched, searchable and sortable.
    History,
    Sources,
    Settings,
    /// Your playlists, and one of them.
    Playlists,
    /// The queue, opened from the control bar.
    UpNext,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    General,
    Playback,
    VideoPosition,
    /// How videos look until adjusted: picture, and 3D depth and alignment.
    Picture,
    /// Sound and subtitles.
    Sound,
    Passthrough,
    Controller,
    /// Keyboards, mice, trackpads and media remotes.
    BluetoothUsb,
    Haptics,
    Remote,
    Updates,
    About,
}

/// Format filter chips in the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatFilter {
    All,
    Flat,
    Vr180,
    Vr360,
    Fisheye,
}

/// See [`Action::LoopPart`].
#[derive(Clone, Copy, Debug)]
pub enum PartMark {
    Start,
    End,
    /// Nothing repeats any more.
    Clear,
}

/// The key an SFTP server showed in place of the one trusted for it.
pub struct ServerKey {
    /// In OpenSSH form.
    pub key: String,
    pub fingerprint: String,
}

/// State of a folder listing.
#[derive(Default)]
pub struct Browse {
    pub source: String,
    pub location: Option<String>,
    /// Parent locations, for the back button.
    pub stack: Vec<Option<String>>,
    /// The names of the folders entered from the top, one for each of
    /// `stack`: the way here, on the page's header.
    pub names: Vec<String>,
    pub entries: Vec<Entry>,
    pub loading: bool,
    pub error: Option<String>,
    /// Asked about in place of the error, when that is what it is.
    pub new_key: Option<ServerKey>,
    /// Words the names shown must contain.
    pub filter: String,
    /// Play all takes in the videos of every folder below this one.
    pub include_subfolders: bool,
    /// How far down each folder on the way here was scrolled, by location.
    pub scrolled: std::collections::HashMap<Option<String>, f32>,
    /// How far down this folder's list is scrolled.
    pub offset: f32,
    /// This folder's list has been shown since it was opened. Until then
    /// it opens where it was left, for a folder gone back to, else at its
    /// top.
    pub placed: bool,
}

impl Browse {
    /// Into folder `name` at `location`; what lists it.
    pub fn enter(&mut self, name: &str, location: String) -> Action {
        self.scrolled.insert(self.location.clone(), self.offset);
        self.placed = false;
        self.stack.push(self.location.replace(location.clone()));
        self.names.push(name.to_string());
        self.loading = true;
        self.filter.clear();
        Action::Browse {
            source: self.source.clone(),
            location: Some(location),
        }
    }

    /// Up to the folder `depth` folders below the top (0, the top).
    fn up_to(&mut self, depth: usize) -> Back {
        if depth >= self.stack.len() {
            return Back::Done;
        }
        let location = self.stack[depth].clone();
        self.stack.truncate(depth);
        self.names.truncate(depth);
        // Folders below it open at their top when entered again.
        self.scrolled
            .retain(|l, _| *l == location || self.stack.contains(l));
        self.placed = false;
        self.location = location.clone();
        self.loading = true;
        self.filter.clear();
        Back::Parent(Box::new(Action::Browse {
            source: self.source.clone(),
            location,
        }))
    }
}

/// A source being browsed, in the browser its kind gets.
pub struct SourceView {
    pub source: String,
    pub name: String,
    pub page: SourcePage,
}

pub enum SourcePage {
    /// Files and folders (SMB, NFS, WebDAV, HTTP, DLNA, local folders).
    Folders(Browse),
    /// The headset's folders and drives.
    Local(local::LocalView),
    /// A library's videos, and its folders.
    Library(local::LibraryView),
    /// A media server's libraries, series and films.
    Catalog(catalog::CatalogView),
    /// A DeoVR feed's or HereSphere API's scenes.
    Feed(feeds::FeedView),
    /// Each network source's downloads.
    Downloads(downloads::DownloadsView),
}

/// What going back in a source browser did.
pub enum Back {
    /// Stepped back inside the browser.
    Done,
    /// Back to a parent folder, which lists again.
    Parent(Box<Action>),
    /// Left the browser.
    Leave,
}

impl SourceView {
    /// The folder listing on screen, if any.
    pub fn folder_mut(&mut self) -> Option<&mut Browse> {
        match &mut self.page {
            SourcePage::Folders(b) => Some(b),
            SourcePage::Local(l) => l.folder.as_mut(),
            SourcePage::Library(l) if l.folders => l.folder.as_mut(),
            SourcePage::Catalog(j) => j.folder_mut(),
            _ => None,
        }
    }

    /// The way from the source's top to where it is: each place's name, the
    /// source's own first.
    pub fn trail(&self) -> Vec<String> {
        let mut trail = vec![self.name.clone()];
        match &self.page {
            SourcePage::Folders(b) => trail.extend(b.names.iter().cloned()),
            SourcePage::Local(l) => {
                if let Some(b) = &l.folder {
                    trail.push(local::root_name(&b.source));
                    trail.extend(b.names.iter().cloned());
                }
            }
            SourcePage::Library(l) => {
                if l.folders {
                    trail.push(tr!("local-folders").to_string());
                    if let Some(b) = &l.folder {
                        trail.extend(b.names.iter().cloned());
                    }
                }
            }
            SourcePage::Catalog(j) => {
                trail.extend(j.pages.iter().skip(1).map(catalog::page_name));
                if let Some(b) = j.folder() {
                    trail.extend(b.names.iter().cloned());
                }
            }
            SourcePage::Feed(f) => trail.extend(f.details_title()),
            SourcePage::Downloads(d) => trail.extend(d.source.as_ref().map(|(_, n)| n.clone())),
        }
        trail
    }

    /// Back to place `level` of [`SourceView::trail`], 0 for the source's
    /// top.
    pub fn up_to(&mut self, level: usize) -> Back {
        match &mut self.page {
            SourcePage::Folders(b) => b.up_to(level),
            SourcePage::Local(l) if level == 0 => {
                l.folder = None;
                Back::Done
            }
            SourcePage::Local(l) => l.folder.as_mut().map_or(Back::Done, |b| b.up_to(level - 1)),
            SourcePage::Library(l) if level == 0 => {
                l.folders = false;
                Back::Done
            }
            SourcePage::Library(l) if l.folders => {
                l.folder.as_mut().map_or(Back::Done, |b| b.up_to(level - 1))
            }
            SourcePage::Library(_) => Back::Done,
            // A place inside a folder page's folders, or that page itself.
            SourcePage::Catalog(j) if j.folder().is_some() && level + 1 >= j.pages.len() => {
                let top = j.pages.len() - 1;
                j.folder_mut().map_or(Back::Done, |b| b.up_to(level - top))
            }
            SourcePage::Catalog(j) => {
                j.close_to(level + 1);
                Back::Done
            }
            SourcePage::Feed(f) => {
                f.filters_open = false;
                f.details = None;
                Back::Done
            }
            SourcePage::Downloads(d) => {
                d.source = None;
                Back::Done
            }
        }
    }

    /// One step back: the parent folder, the previous page, or out.
    pub fn back(&mut self) -> Back {
        let parent = |b: &mut Browse| {
            let depth = b.stack.len().checked_sub(1)?;
            Some(b.up_to(depth))
        };
        match &mut self.page {
            SourcePage::Folders(b) => parent(b).unwrap_or(Back::Leave),
            SourcePage::Local(l) => match l.folder.as_mut() {
                Some(b) => parent(b).unwrap_or_else(|| {
                    l.folder = None;
                    Back::Done
                }),
                None => Back::Leave,
            },
            // Up the folders, then to the videos, then out.
            SourcePage::Library(l) if l.folders => match l.folder.as_mut() {
                Some(b) => parent(b).unwrap_or_else(|| {
                    l.folders = false;
                    Back::Done
                }),
                None => {
                    l.folders = false;
                    Back::Done
                }
            },
            SourcePage::Catalog(j) if j.filters_open() => {
                j.show_filters(false);
                Back::Done
            }
            // Up a folder page's folders, then off it.
            SourcePage::Catalog(j) if j.folder().is_some_and(|b| !b.stack.is_empty()) => {
                j.folder_mut().and_then(parent).unwrap_or(Back::Done)
            }
            SourcePage::Catalog(j) if j.pages.len() > 1 => {
                j.close_to(j.pages.len() - 1);
                Back::Done
            }
            SourcePage::Feed(f) if f.filters_open => {
                f.filters_open = false;
                Back::Done
            }
            SourcePage::Feed(f) if f.details.is_some() => {
                f.details = None;
                Back::Done
            }
            SourcePage::Downloads(d) if d.source.is_some() => {
                d.source = None;
                Back::Done
            }
            _ => Back::Leave,
        }
    }
}

/// A searchable, filterable, sortable grid of library videos: the watch
/// history, or the videos on the headset.
pub struct LibraryGrid {
    /// What every query keeps (watched only, some sources).
    pub base: Query,
    pub search: String,
    pub sort: fp_library::Sort,
    pub favorites_only: bool,
    pub format_filter: FormatFilter,
    pub stereo_only: bool,
    pub page_size: usize,
    /// The part of the results that is loaded, `page_size` long.
    pub window: page::Window,
    /// Results; `None` when they must be re-queried.
    pub results: Option<Vec<fp_library::MediaRecord>>,
    pub total: usize,
}

impl LibraryGrid {
    pub fn new(base: Query, sort: fp_library::Sort) -> LibraryGrid {
        LibraryGrid {
            base,
            search: String::new(),
            sort,
            favorites_only: false,
            format_filter: FormatFilter::All,
            stereo_only: false,
            page_size: 48,
            window: Default::default(),
            results: None,
            total: 0,
        }
    }

    /// Everything played, most recent first.
    pub fn history() -> LibraryGrid {
        let base = Query {
            watched_only: true,
            ..Default::default()
        };
        LibraryGrid::new(base, fp_library::Sort::LastPlayed)
    }

    /// A library's videos, newest first.
    pub fn of(source: &str) -> LibraryGrid {
        let base = Query {
            sources: vec![source.to_string()],
            ..Default::default()
        };
        LibraryGrid::new(base, fp_library::Sort::Added)
    }

    pub fn query(&self) -> Query {
        use fp_library::ProjectionKind as P;
        let projections = match self.format_filter {
            FormatFilter::All => vec![],
            FormatFilter::Flat => vec![P::Flat],
            FormatFilter::Vr180 => vec![P::Equirect180],
            FormatFilter::Vr360 => vec![P::Equirect360, P::Eac],
            FormatFilter::Fisheye => vec![P::Fisheye],
        };
        Query {
            text: self.search.trim().to_string(),
            favorites_only: self.favorites_only,
            projections,
            stereo: self.stereo_only.then_some(fp_library::StereoFilter::Stereo),
            sort: if self.search.trim().is_empty() {
                self.sort
            } else {
                fp_library::Sort::Relevance
            },
            limit: Some(self.page_size),
            offset: self.window.first,
            ..self.base.clone()
        }
    }
}

/// The PIN form of the Sources page.
#[derive(Default)]
pub struct PinForm {
    pub source: String,
    /// The source's name, for the title.
    pub name: String,
    /// Setting a new PIN (entered twice); else unlocking.
    pub set: bool,
    pub pin: String,
    pub confirm: String,
    /// The last PIN entered was wrong.
    pub wrong: bool,
    /// Asked for from Downloads: unlocked, the source's downloads show
    /// rather than the source.
    pub downloads: bool,
}

/// Add-source form, also for editing one.
pub struct SourceForm {
    /// The source being edited (its id and what the form doesn't show are
    /// kept); `None` when adding.
    pub editing: Option<SourceConfig>,
    pub kind: fp_sources::SourceKind,
    pub name: String,
    pub address: String,
    pub username: String,
    pub password: String,
    /// An SFTP source's private key file and its passphrase.
    pub key_file: String,
    pub key_passphrase: String,
    /// Key files found on the headset, offered for an SFTP source; looked
    /// for once, when the form first shows them.
    pub key_files: Option<Vec<String>>,
    /// Whether the key file is password-protected, with the path it was
    /// checked at; checked again when the path changes.
    pub key_locked: Option<(String, Option<bool>)>,
    pub insecure_tls: bool,
    pub parallel_downloads: bool,
    /// A media server's page has a Folders library.
    pub folders_library: bool,
    /// A share is scanned and shown as a library.
    pub library: bool,
    /// The user and group IDs an NFS source sends; blank for this device's.
    pub nfs_uid: String,
    pub nfs_gid: String,
    pub limit_play_all: bool,
    pub play_all_limit: String,
    /// Signing in to a Jellyfin/Emby server with Quick Connect rather than a
    /// password.
    pub use_quick_connect: bool,
    pub quick_connect: QuickConnect,
    pub plex: plex::Connect,
    /// Remove source was pressed once: pressing again within 4 seconds
    /// removes the source.
    pub remove_armed: Option<std::time::Instant>,
    pub onedrive: onedrive::Connect,
}

/// Signing in to a Jellyfin/Emby server with Quick Connect.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum QuickConnect {
    #[default]
    Idle,
    /// Asking the server for a pairing code.
    Requesting,
    /// Showing `code` until it is approved in another app; the server is
    /// asked with `secret` every few seconds.
    Waiting {
        code: String,
        secret: String,
        polled: std::time::Instant,
    },
    Authorized {
        token: String,
        user_id: Option<String>,
    },
    Failed(String),
}

impl Default for SourceForm {
    fn default() -> Self {
        SourceForm {
            editing: None,
            kind: fp_sources::SourceKind::MediaBrowser,
            name: String::new(),
            address: String::new(),
            username: String::new(),
            password: String::new(),
            key_file: String::new(),
            key_passphrase: String::new(),
            key_files: None,
            key_locked: None,
            insecure_tls: false,
            parallel_downloads: true,
            folders_library: false,
            library: false,
            nfs_uid: String::new(),
            nfs_gid: String::new(),
            limit_play_all: true,
            play_all_limit: crate::settings::DEFAULT_PLAY_ALL_LIMIT.to_string(),
            use_quick_connect: true,
            quick_connect: QuickConnect::Idle,
            plex: plex::Connect::default(),
            remove_armed: None,
            onedrive: onedrive::Connect::default(),
        }
    }
}

/// Status of the update check, shown in settings.
#[derive(Default, Clone, Debug)]
pub enum UpdateStatus {
    #[default]
    Unknown,
    Checking,
    UpToDate,
    Available {
        version: String,
        notes: String,
    },
    Downloading {
        done: u64,
        total: u64,
    },
    Installed {
        version: String,
    },
    Failed(String),
}

/// A remappable controller input, by hand (see [`crate::bindings`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemapSlot {
    Button(usize, crate::bindings::Button),
    /// The button pressed with its controller's grip held.
    Grip(usize, crate::bindings::Button),
    Axis(usize, crate::bindings::Axis),
}

impl RemapSlot {
    /// The same input, pressed or pushed alone or with the grip held.
    pub fn with_grip(self, grip: bool) -> RemapSlot {
        use crate::bindings::Axis;
        match (self, grip) {
            (RemapSlot::Button(h, b) | RemapSlot::Grip(h, b), false) => RemapSlot::Button(h, b),
            (RemapSlot::Button(h, b) | RemapSlot::Grip(h, b), true) => RemapSlot::Grip(h, b),
            (RemapSlot::Axis(h, Axis::StickX | Axis::GripX), g) => {
                RemapSlot::Axis(h, if g { Axis::GripX } else { Axis::StickX })
            }
            (RemapSlot::Axis(h, Axis::StickY | Axis::GripY), g) => {
                RemapSlot::Axis(h, if g { Axis::GripY } else { Axis::StickY })
            }
        }
    }
}

/// Videos being added to a playlist, and what the picker calls them.
pub struct Picking {
    pub reqs: Vec<OpenRequest>,
    pub title: String,
    /// Opened from a folder row's ⋯: the page is the video's, and offers
    /// Download and Delete file too.
    pub from_row: bool,
    /// What Play does in place of playing the video alone: a folder row's
    /// Play follows the folder's Queue all, as opening the row does.
    pub play: Option<Action>,
}

/// View-local UI state.
pub struct UiState {
    pub screen: Screen,
    pub settings_tab: SettingsTab,
    /// The controller input whose choices are open in Settings > Controller.
    pub remap_open: Option<RemapSlot>,
    /// Settings > Controller shows what the buttons do with the grip held.
    pub remap_grip: bool,
    /// The Settings › Bluetooth and USB action waiting for a key, mouse
    /// button or gamepad button.
    pub km_listening: Option<crate::km_bindings::KeyAction>,
    /// Connected keyboards, mice and gamepads as last polled.
    pub km_status: crate::evdev::DeviceStatus,
    /// The subtitle languages are listed in Settings › Sound and subtitles.
    pub languages_open: bool,
    /// The audio languages are, there too.
    pub audio_languages_open: bool,
    /// The sound outputs are, there too.
    pub audio_outputs_open: bool,
    pub audio_outputs: crate::audio_outputs::AudioOutputs,
    /// The interface's languages are listed in Settings › General.
    pub interface_languages_open: bool,
    pub keyboards_open: bool,
    pub history: LibraryGrid,
    /// "Clear history" was pressed once: pressing again within a few
    /// seconds clears it.
    pub clear_armed: Option<std::time::Instant>,
    /// Watch history was switched off while it held something: the warning
    /// that it will all be deleted shows until it is confirmed or cancelled.
    pub history_off_asked: bool,
    pub home: Option<HomeRows>,
    pub home_server: Option<HomeServer>,
    /// The video whose details page is open, and the tab it shows on.
    pub details: Option<(Screen, MediaId)>,
    /// The video whose details page has its format drawer open.
    pub format_drawer: Option<MediaId>,
    /// The playlist open on the Playlists screen.
    pub playlist: Option<PlaylistId>,
    /// The playlists, and the open one's videos, as last read.
    pub playlists: Option<Vec<fp_library::Playlist>>,
    pub playlist_items: Option<(PlaylistId, Vec<fp_library::PlaylistEntry>)>,
    /// A new playlist's name, or the open one's while it is renamed.
    pub playlist_name: String,
    pub renaming: bool,
    /// Delete was pressed once on the open playlist: pressing again within
    /// a few seconds deletes it.
    pub delete_armed: Option<std::time::Instant>,
    /// The adjust panel lists the presets to rename or delete.
    pub presets_editing: bool,
    /// The preset being renamed, with the name as typed.
    pub preset_renaming: Option<(usize, String)>,
    /// Delete was pressed once on this preset, as for playlists.
    pub preset_delete_armed: Option<(usize, std::time::Instant)>,
    /// Videos being added to a playlist (the picker shows instead of the
    /// screen).
    pub picking: Option<Picking>,
    /// Up next as last shown, with the queue's version it was made from.
    pub up_next: Option<(u64, Vec<queue::Row>)>,
    /// The source being browsed (shown on the Sources screen).
    pub source: Option<SourceView>,
    /// Sources left since the app started, by id (see
    /// [`UiState::keep_source`]).
    pub left: std::collections::HashMap<String, SourceView>,
    /// Counts requests to sources, so answers reach the page that asked.
    pub seq: u64,
    pub source_form: Option<SourceForm>,
    /// Entering a source's PIN (to unlock it, or to set one).
    pub pin_form: Option<PinForm>,
    /// Sources with a PIN that were unlocked since FramePlayerX started.
    pub unlocked_sources: std::collections::HashSet<String>,
    pub dlna_found: Vec<fp_sources::DlnaDevice>,
    pub dlna_searching: bool,
    pub new_device: String,
    pub new_device_kind: usize,
    /// Libraries being scanned, with how far each got.
    pub scans: std::collections::BTreeMap<String, String>,
    pub update: UpdateStatus,
    pub adjust_open: bool,
    pub adjust_tab: usize,
    /// The audio and subtitles picker shows above the control bar.
    pub tracks_open: bool,
    /// The picker shows this list's timing in its place.
    pub timing_open: Option<crate::playback::TrackKind>,
    /// The picker shows the subtitles' size, height, depth and colour in
    /// place of their list.
    pub subtitle_style_open: bool,
    pub subtitle_search: Option<subtitle_search::Search>,
    pub subtitle_account: subtitle_search::Account,
    /// This version can't use the library a newer one keeps: there is only
    /// the page asking to update.
    pub outdated: bool,
    /// The last run crashed: asks whether to send a report.
    pub crash: Option<crash::CrashPrompt>,
    /// The first start after an upgrade: what changed since the version
    /// run before.
    pub whats_new: Option<crate::whats_new::WhatsNew>,
    /// Send diagnostics, from Settings › About.
    pub diagnostics: Option<diagnostics::Form>,
    /// The file whose Delete file was pressed once, and when: a second
    /// press within 4 seconds deletes it.
    pub delete_file_armed: Option<(String, std::time::Instant)>,
    /// The file being deleted.
    pub deleting: Option<String>,
    /// Whether files may be deleted, as their servers answered.
    pub delete_checks: std::collections::HashMap<(Option<String>, String), ServerCheck>,
    /// Whether videos may be downloaded, by source and location, as their
    /// servers answered.
    pub download_checks: std::collections::HashMap<(String, String), ServerCheck>,
    /// Videos whose Download was pressed, until their download is noted.
    pub download_asked: std::collections::HashSet<String>,
    /// The download whose Cancel or Remove was pressed once, and when.
    pub download_armed: Option<(String, std::time::Instant)>,
    /// How many downloads each source has, as read at a generation of the
    /// downloads with these sources hidden.
    pub download_counts: Option<(
        u64,
        fp_library::Hidden,
        std::collections::HashMap<String, fp_library::DownloadCount>,
    )>,
    pub open_error: Option<String>,
    pub opening: Option<String>,
    /// It is a cast video, which the app that casts it is slow to send.
    pub cast_waits: bool,
    /// Free decoder was pressed and Steam's browser helpers are being ended.
    pub freeing_decoder: bool,
    /// A jump over a damaged stretch of video has held the picture long
    /// enough to notice.
    pub skipping_damaged: bool,
    /// What the server's intro, recap and credits markers offer now, and
    /// the episode Up next would play.
    pub skip: Option<(crate::skips::Offer, Option<player::NextUp>)>,
    /// A device that wants to cast for the first time.
    pub cast_ask: Option<player::CastAsk>,
    pub toast: Option<(String, std::time::Instant)>,
    /// Where on the seek bar a drag, or the held thumbstick, is.
    pub scrub: Option<f64>,
    /// The volume before muting from the control bar.
    pub unmute_volume: Option<f32>,
    pub keyboard: keyboard::Keyboard,
    /// Show keyboard was pressed while a keyboard with letter keys is
    /// connected: the floating keyboard shows anyway, until no text field
    /// is being typed in.
    pub keyboard_anyway: bool,
    /// Facts for the About tab (runtime, GPU, decoder...).
    pub about: Vec<(String, String)>,
}

/// A file Delete file deletes.
#[derive(Clone, Debug)]
pub struct DeleteTarget {
    /// The video's name, for the toast.
    pub title: String,
    pub location: String,
    pub source_id: Option<String>,
    /// The item's id, when it is on a media server's pages.
    pub catalog_item_id: Option<String>,
}

/// The server chosen for Home, on a page of its own there.
pub struct HomeServer {
    pub source: String,
    pub view: catalog::CatalogView,
    /// To be asked for its rows again when Home is next drawn, which shows
    /// the old ones until it answers.
    pub stale: bool,
}

pub struct HomeRows {
    pub continue_watching: Vec<fp_library::MediaRecord>,
    /// The last video watched, for the banner when nothing is half-watched.
    pub last_watched: Option<fp_library::MediaRecord>,
    pub favorites: Vec<fp_library::MediaRecord>,
}

impl Default for UiState {
    fn default() -> Self {
        UiState {
            screen: Screen::Home,
            settings_tab: SettingsTab::General,
            remap_open: None,
            remap_grip: false,
            km_listening: None,
            km_status: Default::default(),
            languages_open: false,
            audio_languages_open: false,
            audio_outputs_open: false,
            audio_outputs: Default::default(),
            interface_languages_open: false,
            keyboards_open: false,
            history: LibraryGrid::history(),
            clear_armed: None,
            history_off_asked: false,
            home: None,
            home_server: None,
            details: None,
            format_drawer: None,
            playlist: None,
            playlists: None,
            playlist_items: None,
            playlist_name: String::new(),
            renaming: false,
            delete_armed: None,
            presets_editing: false,
            preset_renaming: None,
            preset_delete_armed: None,
            picking: None,
            up_next: None,
            source: None,
            left: Default::default(),
            seq: 0,
            source_form: None,
            pin_form: None,
            unlocked_sources: Default::default(),
            dlna_found: Vec::new(),
            dlna_searching: false,
            new_device: String::new(),
            new_device_kind: 0,
            scans: Default::default(),
            update: UpdateStatus::Unknown,
            adjust_open: false,
            adjust_tab: 0,
            tracks_open: false,
            timing_open: None,
            subtitle_style_open: false,
            subtitle_search: None,
            subtitle_account: Default::default(),
            outdated: false,
            crash: None,
            whats_new: None,
            diagnostics: None,
            delete_file_armed: None,
            deleting: None,
            delete_checks: Default::default(),
            download_checks: Default::default(),
            download_asked: Default::default(),
            download_armed: None,
            download_counts: None,
            open_error: None,
            opening: None,
            cast_waits: false,
            freeing_decoder: false,
            skipping_damaged: false,
            skip: None,
            cast_ask: None,
            toast: None,
            scrub: None,
            unmute_volume: None,
            keyboard: Default::default(),
            keyboard_anyway: false,
            about: Vec::new(),
        }
    }
}

impl UiState {
    /// What is said while the video `title` opens.
    pub fn opening_text(&self, title: &str) -> String {
        if self.cast_waits {
            tr!("cast-waiting", title = title)
        } else {
            tr!("library-opening", title = title)
        }
    }

    /// Tab `s` pressed: back where it was left, or to its top when it is
    /// the tab showing. What was being done rather than where (choosing a
    /// playlist, typing a PIN) closes either way.
    pub fn press_tab(&mut self, s: Screen) {
        self.picking = None;
        self.pin_form = None;
        self.diagnostics = None;
        self.km_listening = None;
        if self.screen == s {
            self.close_details_on(s);
            match s {
                Screen::Playlists => {
                    self.playlist = None;
                    self.renaming = false;
                }
                Screen::Sources => {
                    self.leave_source();
                    self.source_form = None;
                }
                _ => {}
            }
        }
        self.screen = s;
        // Read afresh, as they may have changed meanwhile.
        match s {
            Screen::Home => self.refresh_home(),
            Screen::Playlists => self.playlists = None,
            _ => {}
        }
    }

    /// Home reads its rows afresh when next drawn.
    pub fn refresh_home(&mut self) {
        self.home = None;
        if let Some(h) = &mut self.home_server {
            h.stale = true;
        }
    }

    /// The video whose details page shows on the tab showing.
    pub fn details_here(&self) -> Option<MediaId> {
        self.details
            .filter(|(on, _)| *on == self.screen)
            .map(|(_, id)| id)
    }

    /// Opens video `id`'s details page on the tab showing.
    pub fn open_details(&mut self, id: MediaId) {
        self.details = Some((self.screen, id));
    }

    /// Closes the details page open on tab `s`, if any.
    pub fn close_details_on(&mut self, s: Screen) {
        self.details = self.details.filter(|(on, _)| *on != s);
    }

    /// Library changed: re-query on the next paint.
    pub fn invalidate(&mut self) {
        self.history.results = None;
        self.home = None;
        self.playlists = None;
        self.playlist_items = None;
        self.up_next = None;
        self.download_counts = None;
        match self.source.as_mut().map(|s| &mut s.page) {
            Some(SourcePage::Library(l)) => l.grid.results = None,
            Some(SourcePage::Downloads(d)) => d.reload(),
            _ => {}
        }
    }

    pub fn toast(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), std::time::Instant::now()));
    }

    /// What the last toast says, until it has been up for 6 seconds.
    pub fn current_toast(&self) -> Option<&str> {
        self.toast
            .as_ref()
            .filter(|(_, t)| t.elapsed().as_secs_f32() < 6.0)
            .map(|(s, _)| s.as_str())
    }

    /// A toast with more to read: it stays 5 seconds longer.
    pub fn long_toast(&mut self, text: impl Into<String>) {
        let from = std::time::Instant::now() + std::time::Duration::from_secs(5);
        self.toast = Some((text.into(), from));
    }

    /// A new request number (see [`UiState::seq`]).
    pub fn next_seq(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }

    /// Leaves the source open under Sources, if any, for another or for the
    /// list of them.
    pub fn leave_source(&mut self) {
        if let Some(sv) = self.source.take() {
            self.keep_source(sv);
        }
    }

    /// Keeps source page `sv`, being left, for [`UiState::left_source`] when
    /// it is a kind with filters: a library, a media server or a feed.
    pub fn keep_source(&mut self, mut sv: SourceView) {
        if !matches!(
            sv.page,
            SourcePage::Library(_) | SourcePage::Catalog(_) | SourcePage::Feed(_)
        ) {
            return;
        }
        sv.up_to(0);
        if let SourcePage::Feed(f) = &mut sv.page {
            f.left();
        }
        self.left.insert(sv.source.clone(), sv);
    }

    /// Source `id` at its top as it was left, if it was since the app
    /// started. What it shows is from then, to be brought up to date.
    pub fn left_source(&mut self, id: &str) -> Option<SourceView> {
        self.left.remove(id)
    }

    /// Shows `view` under Sources, in place of what was open there.
    pub fn open_source_view(&mut self, view: SourceView) {
        self.close_details_on(Screen::Sources);
        self.pin_form = None;
        self.source_form = None;
        self.screen = Screen::Sources;
        self.source = Some(view);
    }

    /// The folder listing on screen, if any.
    pub fn folder_mut(&mut self) -> Option<&mut Browse> {
        self.source.as_mut().and_then(SourceView::folder_mut)
    }

    /// The pages of server `source`, under Sources and on Home.
    pub fn catalog_views(
        &mut self,
        source: &str,
    ) -> impl Iterator<Item = &mut catalog::CatalogView> {
        let opened = match &mut self.source {
            Some(SourceView {
                source: s,
                page: SourcePage::Catalog(j),
                ..
            }) if s == source => Some(j),
            _ => None,
        };
        let home = self
            .home_server
            .as_mut()
            .filter(|h| h.source == source)
            .map(|h| &mut h.view);
        opened.into_iter().chain(home)
    }

    /// The library page of `source`, if that is what is open.
    pub fn library_page(&mut self, source: &str) -> Option<&mut local::LibraryView> {
        match self.source.as_mut()? {
            SourceView {
                source: s,
                page: SourcePage::Library(l),
                ..
            } if s == source => Some(l),
            _ => None,
        }
    }

    /// The scene feed page of `source`, if that is what is open.
    pub fn feed_page(&mut self, source: &str) -> Option<&mut feeds::FeedView> {
        match self.source.as_mut()? {
            SourceView {
                source: s,
                page: SourcePage::Feed(f),
                ..
            } if s == source => Some(f),
            _ => None,
        }
    }

    /// One step back in the source browser, out of it to the list of
    /// sources from its top. Returns what must list again.
    pub fn source_back(&mut self) -> Option<Action> {
        let sv = self.source.as_mut()?;
        match sv.back() {
            Back::Done => None,
            Back::Parent(a) => Some(*a),
            Back::Leave => {
                self.leave_source();
                None
            }
        }
    }
}

/// Everything a panel's UI may read or change.
pub struct View<'a> {
    pub state: &'a mut UiState,
    pub queue: &'a crate::queue::Queue,
    pub folder_play_all: Option<folders::PlayAllStatus>,
    pub settings: &'a mut crate::settings::Settings,
    pub services: &'a crate::services::Services,
    pub thumbs: &'a mut thumbs::Thumbs,
    pub playback: Option<&'a mut crate::playback::Playback>,
    pub actions: &'a mut Vec<Action>,
    pub passthrough_available: bool,
    pub devices: &'a [fp_haptics::DeviceStatus],
    /// The headset's battery, where it has one.
    pub battery: Option<crate::battery::Battery>,
}

/// What a server said about deleting or downloading a file.
#[derive(Clone, Copy, Debug)]
pub enum ServerCheck {
    Asking,
    Answered(bool),
    /// It couldn't be asked, at this time: it is asked again after
    /// [`CHECK_RETRY`].
    Failed(std::time::Instant),
}

/// How long a check that couldn't reach its server waits before it asks
/// again.
const CHECK_RETRY: std::time::Duration = std::time::Duration::from_secs(30);

/// Returns whether `location` in `source_id` can be deleted right now, queueing
/// a single background check when the source must ask its server first.
pub(super) fn can_delete_entry(v: &mut View<'_>, source_id: Option<&str>, location: &str) -> bool {
    if let Some(allowed) = v.services.opener.delete_allowed_in(source_id, location) {
        return allowed;
    }
    let key = (source_id.map(str::to_owned), location.to_string());
    match v.state.delete_checks.get(&key) {
        Some(ServerCheck::Answered(allowed)) => *allowed,
        Some(ServerCheck::Asking) => false,
        Some(ServerCheck::Failed(at)) if at.elapsed() < CHECK_RETRY => false,
        _ => {
            v.state.delete_checks.insert(key, ServerCheck::Asking);
            v.actions.push(Action::CheckDelete {
                source_id: source_id.map(str::to_owned),
                location: location.to_string(),
            });
            false
        }
    }
}

/// Delete file for the file at `location`, which asks again: pressed once
/// it turns red as "Delete for good?" for 4 seconds. Whether it was pressed
/// again, so the file is to be deleted.
pub(super) fn delete_button(ui: &mut egui::Ui, state: &mut UiState, location: &str) -> bool {
    use widgets::Kind;
    if state.deleting.as_deref() == Some(location) {
        ui.add_enabled_ui(false, |ui| {
            widgets::button(
                ui,
                Some(icons::TRASH),
                tr!("delete-deleting"),
                Kind::Secondary,
            )
        });
        return false;
    }
    let before = state
        .delete_file_armed
        .as_ref()
        .filter(|(l, _)| l == location)
        .map(|&(_, at)| at);
    let mut at = before;
    let confirmed = confirm_button(
        ui,
        &mut at,
        tr!("delete-file"),
        tr!("delete-file-confirm"),
        |ui, label, kind| widgets::button(ui, Some(icons::TRASH), label, kind),
    );
    // Only a press changes it, and makes it this video's.
    if at != before {
        state.delete_file_armed = at.map(|at| (location.to_string(), at));
    }
    confirmed
}

/// How long a button that asks again waits for its second press.
const CONFIRM_WINDOW: std::time::Duration = std::time::Duration::from_secs(4);

/// A button that asks again: pressed once, at `armed`, it shows `confirm`
/// in red for [`CONFIRM_WINDOW`]. Whether it was pressed again in that time.
pub(super) fn confirm_button(
    ui: &mut egui::Ui,
    armed: &mut Option<std::time::Instant>,
    idle: &str,
    confirm: &str,
    button: impl FnOnce(&mut egui::Ui, &str, widgets::Kind) -> egui::Response,
) -> bool {
    let left = armed.and_then(|at| CONFIRM_WINDOW.checked_sub(at.elapsed()));
    let on = left.is_some_and(|d| !d.is_zero());
    let (label, kind) = if on {
        (confirm, widgets::Kind::Danger)
    } else {
        (idle, widgets::Kind::Secondary)
    };
    let pressed = button(ui, label, kind).clicked();
    if let Some(left) = left.filter(|_| on) {
        ui.ctx().request_repaint_after(left);
    }
    if pressed {
        *armed = (!on).then(std::time::Instant::now);
    }
    pressed && on
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_a_track_can_be_in_has_a_name() {
        for (code, english, _) in fp_core::language::LANGUAGES {
            assert!(language_name(code).is_some(), "{english}");
        }
    }

    #[test]
    fn times() {
        assert_eq!(fmt_time(0.0), "0:00");
        assert_eq!(fmt_time(65.4), "1:05");
        assert_eq!(fmt_time(3600.0 + 61.0), "1:01:01");
        assert_eq!(fmt_time(f64::NAN), "0:00");
        assert_eq!(fmt_size(1_500_000_000), "1.5 GB");
        assert_eq!(fmt_date(0), "1 Jan 1970");
        assert_eq!(fmt_date(1_791_763_200), "12 Oct 2026");
    }

    #[test]
    fn back_climbs_folders_then_leaves_the_source() {
        let mut s = UiState {
            screen: Screen::Sources,
            ..Default::default()
        };
        s.source = Some(SourceView {
            source: "nas".into(),
            name: "NAS".into(),
            page: SourcePage::Folders(Browse {
                source: "nas".into(),
                location: Some("smb://nas/v/a".into()),
                stack: vec![None, Some("smb://nas/v".into())],
                names: vec!["v".into(), "a".into()],
                filter: "beach".into(),
                ..Default::default()
            }),
        });
        match s.source_back() {
            Some(Action::Browse { source, location }) => {
                assert_eq!(source, "nas");
                assert_eq!(location.as_deref(), Some("smb://nas/v"));
            }
            other => panic!("{other:?}"),
        }
        assert!(
            s.folder_mut()
                .is_some_and(|b| b.filter.is_empty() && b.loading)
        );
        assert!(matches!(
            s.source_back(),
            Some(Action::Browse { location: None, .. })
        ));
        assert!(s.source_back().is_none());
        assert!(s.source.is_none());
        assert_eq!(s.screen, Screen::Sources, "back to the list of sources");
    }

    #[test]
    fn back_closes_inner_pages_first() {
        let mut s = UiState::default();
        let local = local::LocalView {
            folder: Some(Browse {
                source: crate::services::HOME_SOURCE.into(),
                ..Default::default()
            }),
        };
        s.source = Some(SourceView {
            source: crate::services::LOCAL_HUB.into(),
            name: "On this device".into(),
            page: SourcePage::Local(local),
        });
        // The folder closes, back to the headset's page...
        assert!(s.source_back().is_none());
        assert!(s.source.is_some() && s.folder_mut().is_none());
        // ...then the page itself.
        assert!(s.source_back().is_none());
        assert!(s.source.is_none());

        // A library's folders: up to its top, then its videos, then out.
        let mut lib = local::LibraryView::new("movies");
        lib.folders = true;
        lib.folder = Some(Browse {
            source: "movies".into(),
            location: Some("/v/Movies/Old".into()),
            stack: vec![None],
            ..Default::default()
        });
        s.source = Some(SourceView {
            source: "movies".into(),
            name: "Movies".into(),
            page: SourcePage::Library(lib),
        });
        assert!(matches!(
            s.source_back(),
            Some(Action::Browse { location: None, .. })
        ));
        assert!(s.source_back().is_none());
        assert!(s.source.is_some() && s.folder_mut().is_none(), "its videos");
        assert!(s.source_back().is_none());
        assert!(s.source.is_none());

        let mut j = catalog::CatalogView::new(1);
        j.pages.push(catalog::Page {
            seq: 2,
            request_seq: None,
            loading: false,
            error: None,
            body: catalog::Body::Item {
                item: Box::default(),
                extras: Vec::new(),
            },
        });
        s.source = Some(SourceView {
            source: "jf".into(),
            name: "Jellyfin".into(),
            page: SourcePage::Catalog(j),
        });
        assert!(s.source_back().is_none());
        assert!(matches!(
            s.source.as_ref().map(|v| &v.page),
            Some(SourcePage::Catalog(j)) if j.pages.len() == 1
        ));
    }

    #[test]
    fn a_source_with_filters_is_kept_as_it_was_left_and_folders_are_not() {
        let mut f = feeds::FeedView::new(fp_sources::SourceKind::HereSphere);
        f.search = "beach".into();
        f.scripted_only = true;
        f.filters_open = true;
        f.scanning = true;
        f.requested.insert("http://vr/1".into());
        f.details = Some(feeds::Details {
            url: "http://vr/1".into(),
            info: None,
            loading: true,
            error: None,
        });
        let mut s = UiState {
            screen: Screen::Sources,
            ..Default::default()
        };
        s.source = Some(SourceView {
            source: "vr".into(),
            name: "VR".into(),
            page: SourcePage::Feed(f),
        });
        // From a scene's page, over the whole trail at once.
        s.press_tab(Screen::Sources);
        assert!(s.source.is_none());
        let Some(SourcePage::Feed(f)) = s.left_source("vr").map(|sv| sv.page) else {
            panic!("not kept")
        };
        assert!(f.search == "beach" && f.scripted_only);
        assert!(f.details.is_none() && !f.filters_open, "at its top");
        assert!(!f.scanning && f.requested.is_empty(), "asked for again");
        assert!(s.left_source("vr").is_none());

        // Folders open at their top.
        s.source = Some(SourceView {
            source: "nas".into(),
            name: "NAS".into(),
            page: SourcePage::Folders(Browse::default()),
        });
        assert!(s.source_back().is_none());
        assert!(s.source.is_none() && s.left_source("nas").is_none());
    }

    #[test]
    fn a_servers_answers_go_to_the_page_that_asked_on_home_or_under_sources() {
        use catalog::{Body, CatalogView, Load, Loaded};
        let mut s = UiState {
            home_server: Some(HomeServer {
                source: "jf".into(),
                view: CatalogView::new(1),
                stale: false,
            }),
            ..Default::default()
        };
        s.open_source_view(SourceView {
            source: "jf".into(),
            name: "Jellyfin".into(),
            page: SourcePage::Catalog(CatalogView::new(2)),
        });
        let mut ask = |seq, request, load| {
            s.catalog_views("jf")
                .find_map(|j| j.begin_request(seq, request, &load))
        };
        assert_eq!(ask(1, 3, Load::Front { retry: false }), Some(3));
        assert_eq!(ask(2, 4, Load::Home), Some(4));
        let answer = Loaded::Home(fp_sources::CatalogHome::default());
        let page = s.catalog_views("jf").find(|j| j.awaits(3)).unwrap();
        page.loaded(3, Ok(answer));
        let answered =
            |j: &CatalogView| matches!(&j.pages[0].body, Body::Home { home, .. } if home.is_some());
        assert_eq!(
            s.catalog_views("jf")
                .map(|j| answered(j))
                .collect::<Vec<_>>(),
            [false, true],
            "Home's alone"
        );
        assert_eq!(s.catalog_views("plex").count(), 0);

        // Its rows stay until newer ones come.
        s.press_tab(Screen::Home);
        let home = s.home_server.as_ref().unwrap();
        assert!(home.stale && answered(&home.view));
    }

    #[test]
    fn the_trail_names_each_folder_and_goes_back_to_any_of_them() {
        let mut b = Browse {
            source: "nas".into(),
            ..Default::default()
        };
        b.enter("Films", "smb://nas/v/Films".into());
        b.enter("2026", "smb://nas/v/Films/2026".into());
        assert_eq!(b.stack, [None, Some("smb://nas/v/Films".into())]);
        let mut sv = SourceView {
            source: "nas".into(),
            name: "NAS".into(),
            page: SourcePage::Folders(b),
        };
        assert_eq!(sv.trail(), ["NAS", "Films", "2026"]);
        // Where it is already: nothing to list.
        assert!(matches!(sv.up_to(2), Back::Done));
        match sv.up_to(0) {
            Back::Parent(a) => assert!(matches!(*a, Action::Browse { location: None, .. })),
            _ => panic!("the top lists again"),
        }
        assert_eq!(sv.trail(), ["NAS"]);
        assert!(sv.folder_mut().is_some_and(|b| b.stack.is_empty()));

        let mut j = catalog::CatalogView::new(1);
        for seq in [2, 3] {
            j.pages.push(catalog::Page {
                seq,
                request_seq: None,
                loading: false,
                error: None,
                body: catalog::Body::Item {
                    item: Box::default(),
                    extras: Vec::new(),
                },
            });
        }
        let mut sv = SourceView {
            source: "jf".into(),
            name: "Jellyfin".into(),
            page: SourcePage::Catalog(j),
        };
        assert_eq!(sv.trail().len(), 3);
        assert!(matches!(sv.up_to(0), Back::Done));
        assert_eq!(sv.trail(), ["Jellyfin"], "the server's home");
    }

    #[test]
    fn a_servers_folders_library_is_browsed_as_folders_and_left_by_back() {
        let folders = |stack_to: &[(&str, &str)]| {
            let mut b = Browse {
                source: "jf".into(),
                location: Some("view".into()),
                ..Default::default()
            };
            for (name, location) in stack_to {
                b.enter(name, (*location).into());
            }
            let mut j = catalog::CatalogView::new(1);
            j.pages.push(catalog::Page {
                seq: 2,
                request_seq: None,
                loading: false,
                error: None,
                body: catalog::Body::Folders {
                    name: "Folders".into(),
                    browse: Box::new(b),
                },
            });
            SourceView {
                source: "jf".into(),
                name: "Jellyfin".into(),
                page: SourcePage::Catalog(j),
            }
        };
        let mut sv = folders(&[("Movies", "movies"), ("Alien", "alien")]);
        assert_eq!(sv.trail(), ["Jellyfin", "Folders", "Movies", "Alien"]);
        assert!(sv.folder_mut().is_some(), "its listings come to it");
        match sv.back() {
            Back::Parent(a) => assert!(matches!(
                *a,
                Action::Browse { location: Some(ref l), .. } if l == "movies"
            )),
            _ => panic!("back goes up a folder"),
        }
        match sv.up_to(1) {
            Back::Parent(a) => assert!(matches!(
                *a,
                Action::Browse { location: Some(ref l), .. } if l == "view"
            )),
            _ => panic!("the trail goes to the library's top"),
        }
        assert_eq!(sv.trail(), ["Jellyfin", "Folders"]);
        assert!(matches!(sv.back(), Back::Done), "off the page");
        assert_eq!(sv.trail(), ["Jellyfin"], "to the server's home");

        let mut sv = folders(&[("Movies", "movies")]);
        assert!(matches!(sv.up_to(0), Back::Done));
        assert_eq!(sv.trail(), ["Jellyfin"]);
    }

    #[test]
    fn tabs_keep_their_place_and_pressed_again_go_to_their_top() {
        let mut s = UiState {
            screen: Screen::Sources,
            ..Default::default()
        };
        s.source = Some(SourceView {
            source: "nas".into(),
            name: "NAS".into(),
            page: SourcePage::Folders(Browse::default()),
        });
        s.pin_form = Some(PinForm::default());
        s.press_tab(Screen::Settings);
        assert!(s.pin_form.is_none(), "a PIN being typed closes");
        s.press_tab(Screen::Sources);
        assert!(s.source.is_some(), "back in the source");
        s.press_tab(Screen::Sources);
        assert!(s.source.is_none(), "the list of sources");

        s.press_tab(Screen::History);
        s.open_details(MediaId(7));
        s.press_tab(Screen::Home);
        assert_eq!(s.details_here(), None, "History's, not Home's");
        s.press_tab(Screen::History);
        assert_eq!(s.details_here(), Some(MediaId(7)));
        s.press_tab(Screen::History);
        assert_eq!(s.details, None);

        s.press_tab(Screen::Playlists);
        s.playlist = Some(PlaylistId(3));
        s.press_tab(Screen::Home);
        s.press_tab(Screen::Playlists);
        assert_eq!(s.playlist, Some(PlaylistId(3)));
        s.press_tab(Screen::Playlists);
        assert_eq!(s.playlist, None);
    }

    #[test]
    fn grids_keep_their_base_query() {
        let mut g = LibraryGrid::history();
        g.search = "beach".into();
        g.format_filter = FormatFilter::Vr180;
        let q = g.query();
        assert!(q.watched_only);
        assert_eq!(q.text, "beach");
        assert_eq!(q.sort, fp_library::Sort::Relevance);
        assert_eq!(q.projections, [fp_library::ProjectionKind::Equirect180]);
        let movies = LibraryGrid::of("movies").query();
        assert!(!movies.watched_only);
        assert_eq!(movies.sources, ["movies"]);
        assert_eq!(movies.sort, fp_library::Sort::Added);
    }
}
