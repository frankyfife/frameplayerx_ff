//! Background work and its results: opening videos, scans, updates, drives.

use super::*;
use crate::folder_playback::{ScanError, scan_share};
use std::sync::atomic::Ordering;

type PlexLink = Option<(
    fp_sources::plex::auth::PlexCredentials,
    Vec<fp_sources::plex::auth::PlexResource>,
)>;

pub(super) enum Job {
    Opened(u64, Box<Result<Opened, String>>),
    Listed {
        source: String,
        location: Option<String>,
        result: Result<Vec<fp_core::source::Entry>, String>,
        new_key: Option<ui::ServerKey>,
    },
    /// How far scanning library or share `source` got.
    ScanStatus {
        source: String,
        status: String,
    },
    /// Library `source` scanned; `told`: someone asked, so say how it went.
    ScanDone {
        source: String,
        result: Result<fp_library::ScanReport, String>,
        told: bool,
    },
    /// Share `source` scanned, or why not to its end, with the key its SFTP
    /// server shows in place of the trusted one; `stop`: the scan's flag to
    /// give up. `told` as for [`Job::ScanDone`].
    ShareScanned {
        source: String,
        stop: Arc<AtomicBool>,
        result: Result<fp_library::ScanReport, (String, Option<ui::ServerKey>)>,
        told: bool,
    },
    Catalog {
        source: String,
        seq: u64,
        result: Box<Result<ui::catalog::Loaded, String>>,
    },
    /// The videos a server grid's Play all fetched, for Up next, played
    /// from the one at `.1`.
    PlayAll(Result<(Vec<OpenRequest>, usize), String>),
    /// The next episode of the series of the video opened `seq`th, if it
    /// has one, for Up next.
    NextEpisode(u64, Option<Box<OpenRequest>>),
    /// A folder tree's queue, identified by the cancellation flag of its scan.
    FolderPlayAll {
        cancel: Arc<AtomicBool>,
        result: sources::FolderPlayAllResult,
    },
    FolderPlayAllLarge(Arc<AtomicBool>),
    /// A scene feed's listing; `cached`: the one saved last time, shown
    /// while the server answers.
    FeedLibrary {
        source: String,
        result: Result<fp_sources::FeedLibrary, String>,
        cached: bool,
    },
    /// A HereSphere scan, after its listing (`None`: the server has none).
    FeedScan {
        source: String,
        scenes: Option<Vec<fp_sources::FeedScene>>,
    },
    /// A scene's details: for its page (`full`, with media) or a card.
    FeedScene {
        source: String,
        url: String,
        full: bool,
        result: Box<Result<fp_sources::SceneInfo, String>>,
    },
    /// Whether a file may be deleted, as its server answered; `None` when
    /// it couldn't be asked.
    DeleteCheck {
        source_id: Option<String>,
        location: String,
        allowed: Option<bool>,
    },
    /// A file deleted, or why it couldn't be; `playing` when it was the
    /// video playing, closed for the delete.
    Deleted {
        target: ui::DeleteTarget,
        playing: bool,
        result: Result<(), String>,
    },
    /// Whether a video may be downloaded, as its server answered; `None`
    /// when it couldn't be asked.
    DownloadCheck {
        source_id: String,
        location: String,
        allowed: Option<bool>,
    },
    /// A download noted, for the downloads to take in turn, or why not.
    DownloadAdded {
        location: String,
        title: String,
        result: Result<(), String>,
    },
    Toast(String),
    /// Nothing to show (a server took a change).
    Done,
    Dlna(Result<Vec<fp_sources::DlnaDevice>, String>),
    /// A device connected, with the haptics generation it was started in.
    Device(
        crate::settings::HapticDeviceConfig,
        u64,
        Result<Box<dyn fp_haptics::Device>, String>,
    ),
    /// Download and install progress.
    Update(UpdateStatus),
    /// The result of update check number `.0`.
    UpdateChecked(u64, UpdateStatus, Option<Box<fp_updater::Update>>),
    Mounted(String, Result<std::path::PathBuf, String>),
    /// The answer to pairing code request number `.0`.
    QuickConnectInitiated(u64, Result<fp_sources::QuickConnectState, String>),
    /// The answer to a poll with secret `.0`.
    QuickConnectPolled(String, Result<Option<(String, String)>, String>),
    /// Whether the server of an NFS source being added, or saved when
    /// `.2`, exports `/`.
    NfsRootChecked(Box<fp_sources::NfsConfig>, Result<bool, String>, bool),
    PlexInitiated(u64, Result<fp_sources::plex::auth::PlexPin, String>),
    PlexPolled(u64, Box<Result<PlexLink, String>>),
    PlexConnected(u64, Box<Result<fp_sources::PlexConfig, String>>),
    OneDriveStarted(u64, Result<fp_sources::onedrive::auth::DeviceCode, String>),
    /// The answer to a poll for sign-in number `.0` with code `.1`.
    OneDrivePolled(
        u64,
        fp_sources::onedrive::auth::DeviceCode,
        Box<Result<onedrive::SignedIn, String>>,
    ),
    /// The last run crashed: the report the user may send.
    CrashReport(Box<crate::crash::Report>),
    CrashSent(Result<(), String>),
    DiagnosticsGathered(Box<crate::crash::Diagnostics>),
    /// Sent, with the number the relay gave it.
    DiagnosticsSent(Result<Option<u64>, String>),
    /// Steam was asked to open a web page.
    WebPageOpened(Result<(), String>),
    /// Steam's browser helpers holding the hardware decoder were ended, or
    /// why they couldn't be.
    DecoderFreed(Result<usize, String>),
    SubtitleSearch(Box<subtitle_search::Job>),
    /// A subtitle file read for a particular playback and selection.
    Subtitles {
        seq: u64,
        selection: u64,
        search: Option<u64>,
        location: String,
        result: Result<fp_media::subtitle::Subtitles, String>,
    },
}

impl App {
    /// Scans the libraries `which` picks whose folder can be reached now,
    /// each on its own (so a card that is out never marks videos missing),
    /// unless it is being scanned already. `force` makes thumbnails again;
    /// `told` says how it went.
    pub(super) fn scan_libraries(
        &mut self,
        which: impl Fn(&fp_sources::LibraryConfig) -> bool,
        force: bool,
        told: bool,
    ) {
        let targets: Vec<_> = self
            .services
            .source_configs
            .iter()
            .filter_map(|c| match c {
                fp_sources::SourceConfig::Library(l) => Some(l),
                _ => None,
            })
            .filter(|l| which(l) && !self.ui.scans.contains_key(&l.id))
            .filter_map(|l| crate::libraries::scan_target(l).map(|t| (l.id.clone(), t)))
            .collect();
        for (source, (root, location_root)) in targets {
            let lib = self.services.library.clone();
            let tx = self.jobs.sender();
            self.ui
                .scans
                .insert(source.clone(), tr!("scan-starting").into());
            self.jobs.spawn("scan", move || {
                let opts = fp_library::ScanOptions {
                    force,
                    location_root,
                    ..Default::default()
                };
                let mut last = Instant::now();
                let result = lib
                    .scan_folder(&root, &source, &opts, |p| {
                        if last.elapsed() > Duration::from_millis(300) {
                            last = Instant::now();
                            let _ = tx.send(Job::ScanStatus {
                                source: source.clone(),
                                status: tr!("scan-progress", count = p.videos_found),
                            });
                        }
                    })
                    .map_err(|e| e.to_string());
                Job::ScanDone {
                    source,
                    result,
                    told,
                }
            });
        }
    }

    /// Scans source `source` if it is a library, unless it is being scanned
    /// already; `force` and `told` as for [`Self::scan_libraries`].
    pub(super) fn scan_source(&mut self, source: &str, force: bool, told: bool) {
        match self.source_config(source) {
            Some(fp_sources::SourceConfig::Library(_)) => {
                self.scan_libraries(|l| l.id == source, force, told);
            }
            Some(c) if c.is_library() => self.scan_share(source, force, told),
            _ => {}
        }
    }

    /// Scans a share that is a library. Only when the viewer opens it or asks
    /// for it: listing it wakes a server that sleeps, and tries a sign-in it
    /// refused once more.
    fn scan_share(&mut self, source: &str, force: bool, told: bool) {
        if self.ui.scans.contains_key(source) {
            return;
        }
        let Some(src) = self.services.opener.source(source) else {
            return;
        };
        if let Some(l) = self.ui.library_page(source) {
            l.error = None;
            l.new_key = None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.share_scans.insert(source.to_string(), stop.clone());
        self.ui
            .scans
            .insert(source.to_string(), tr!("scan-starting").into());
        let source = source.to_string();
        let lib = self.services.library.clone();
        let tx = self.jobs.sender();
        self.jobs.spawn("scan-share", move || {
            let stopped = || stop.load(Ordering::Acquire);
            let mut last = Instant::now();
            let found = |count: usize| {
                if last.elapsed() > Duration::from_secs(1) && !stopped() {
                    last = Instant::now();
                    let _ = tx.send(Job::ScanStatus {
                        source: source.clone(),
                        status: tr!("scan-progress", count = count),
                    });
                }
            };
            let result = scan_share(src.as_ref(), &lib, force, stopped, found);
            Job::ShareScanned {
                result: result.map_err(|e| match e {
                    ScanError::Source(e) => (ui::errors::source(&e), sources::new_key(&e)),
                    ScanError::Library(e) => (e.to_string(), None),
                }),
                source,
                stop,
                told,
            }
        });
    }

    /// Gives up on the scan of share `source`; whether there was one.
    pub(super) fn stop_share_scan(&mut self, source: &str) -> bool {
        let Some(stop) = self.share_scans.remove(source) else {
            return false;
        };
        stop.store(true, Ordering::Release);
        self.ui.scans.remove(source);
        true
    }

    fn share_scanned(
        &mut self,
        source: &str,
        stop: &AtomicBool,
        result: Result<fp_library::ScanReport, (String, Option<ui::ServerKey>)>,
        told: bool,
    ) {
        if stop.load(Ordering::Acquire) {
            // It may have written more since it was told to stop.
            let lib = &self.services.library;
            let forgotten = match self.source_config(source) {
                None => lib.forget_source(source),
                Some(c) if !c.is_library() => lib.forget_waiting(source),
                Some(_) => Ok(0),
            };
            if let Err(e) = forgotten {
                log::warn!("letting go of the videos of {source}: {e}");
            }
            return;
        }
        self.share_scans.remove(source);
        // The page says what went wrong for as long as it is open.
        let mut told = told;
        let result = result.map_err(|(error, new_key)| {
            if let Some(l) = self.ui.library_page(source) {
                l.error = Some(error.clone());
                l.new_key = new_key;
                told = false;
            }
            error
        });
        self.scanned(source, result, told);
    }

    fn scanned(
        &mut self,
        source: &str,
        result: Result<fp_library::ScanReport, String>,
        told: bool,
    ) {
        self.ui.scans.remove(source);
        if self.source_config(source).is_none() {
            // Removed while it was scanned.
            let _ = self.services.library.forget_source(source);
            return;
        }
        let name = self.source_name(source);
        match result {
            Ok(r) => {
                log::info!(
                    "scanned {name}: {} new, {} missing, {} unreadable",
                    r.added,
                    r.missing,
                    r.errors.len()
                );
                let msg = tr!(
                    "scan-done",
                    name = name.as_str(),
                    added = r.added,
                    missing = r.missing
                );
                if told {
                    self.ui.toast(msg);
                }
            }
            Err(e) => {
                log::warn!("scanning {name}: {e}");
                if told {
                    self.ui
                        .toast(tr!("scan-failed", name = name.as_str(), error = e.as_str()));
                }
            }
        }
        self.ui.invalidate();
        self.services.wake_worker();
    }

    /// Connects every configured device, while haptics are turned on.
    pub(super) fn connect_devices(&mut self) {
        for cfg in self.settings.haptic_devices.clone() {
            self.connect_device(cfg);
        }
    }

    pub(super) fn connect_device(&mut self, cfg: crate::settings::HapticDeviceConfig) {
        if !self.settings.haptics_enabled {
            return;
        }
        let generation = self.services.haptics_generation();
        self.jobs.spawn("haptics", move || {
            let r = Services::connect_device(&cfg);
            Job::Device(cfg, generation, r)
        });
    }

    /// Offers a crash report when the last run crashed. Reading its log
    /// and hiding every name in it takes a moment with a big library.
    pub(super) fn check_last_run(&mut self) {
        let Some(_) = crate::crash::REPORT_URL else {
            return;
        };
        let old = crate::logger::log_path().with_extension("log.old");
        let Ok(log) = std::fs::read_to_string(&old) else {
            return;
        };
        let private = crate::crash::Private::gather(
            &self.services.library,
            &self.services.source_configs,
            &self.settings,
        );
        self.jobs.spawn(
            "crash-report",
            move || match crate::crash::Report::from_log(&log, &private, &crate::crash::system()) {
                Some(r) => Job::CrashReport(Box::new(r)),
                None => Job::Done,
            },
        );
    }

    /// The crash page for `log`, at once: the preview's way to show it.
    pub(crate) fn offer_crash_report(&mut self, log: &str) {
        let private = crate::crash::Private::gather(
            &self.services.library,
            &self.services.source_configs,
            &self.settings,
        );
        self.ui.crash = crate::crash::Report::from_log(log, &private, &crate::crash::system())
            .map(ui::crash::CrashPrompt::new);
    }

    /// On start: what's new since the version run before, if this one is
    /// newer. `returning` is false on the first start, which has nothing
    /// to compare with. Nothing to show records this version at once.
    pub(crate) fn offer_whats_new(&mut self, returning: bool) {
        let Ok(current) = fp_updater::Version::parse(env!("CARGO_PKG_VERSION")) else {
            return;
        };
        let seen = self.settings.seen_version.as_deref();
        let seen = seen.and_then(|s| fp_updater::Version::parse(s).ok());
        if seen
            .as_ref()
            .is_some_and(|s| current.cmp_precedence(s).is_le())
        {
            return;
        }
        self.ui.whats_new = returning
            .then(|| crate::whats_new::since(seen.as_ref(), &current))
            .flatten();
        if self.ui.whats_new.is_none() {
            self.settings.seen_version = Some(current.to_string());
        }
    }

    /// What's New was read: the next start compares with this version.
    pub(super) fn close_whats_new(&mut self) {
        if let Some(w) = self.ui.whats_new.take() {
            self.settings.seen_version = Some(w.to);
        }
    }

    /// Opens `address` in Steam's browser, which shows over the app: the
    /// headset has no other browser to hand it to. A PC has its own.
    pub(super) fn open_web_page(&mut self, address: &str) {
        if !address.starts_with("https://") || address.chars().any(char::is_control) {
            return;
        }
        let address = address.to_string();
        self.jobs.spawn("open-web-page", move || {
            Job::WebPageOpened(show_web_page(&address))
        });
    }

    /// Sends the crash report the user agreed to send.
    pub(super) fn send_crash_report(&mut self) {
        let (Some(url), Some(c)) = (crate::crash::REPORT_URL, &mut self.ui.crash) else {
            return;
        };
        c.sending = true;
        c.error = None;
        let body = c.report.body();
        self.jobs.spawn("crash-send", move || {
            Job::CrashSent(diagnostics::post_report(url, &body).map(|_| ()))
        });
    }

    pub(super) fn check_updates(&mut self) {
        self.ui.update = UpdateStatus::Checking;
        self.update = None;
        self.update_check += 1;
        let seq = self.update_check;
        let channel = self.settings.update_channel;
        self.jobs.spawn("update-check", move || {
            match fp_updater::check_channel(env!("CARGO_PKG_VERSION"), channel) {
                Ok(Some(u)) => Job::UpdateChecked(
                    seq,
                    UpdateStatus::Available {
                        version: u.version.to_string(),
                        notes: u.notes.clone(),
                    },
                    Some(Box::new(u)),
                ),
                Ok(None) => Job::UpdateChecked(seq, UpdateStatus::UpToDate, None),
                Err(fp_updater::Error::RateLimited { until }) => {
                    Job::UpdateChecked(seq, UpdateStatus::Failed(rate_limited(until)), None)
                }
                Err(e) => Job::UpdateChecked(seq, UpdateStatus::Failed(e.to_string()), None),
            }
        });
    }

    pub(super) fn install_update(&mut self) {
        let Some(u) = self.update.clone() else { return };
        let tx = self.jobs.sender();
        self.ui.update = UpdateStatus::Downloading {
            done: 0,
            total: u.artifact.size,
        };
        self.jobs.spawn("update-install", move || {
            let install = match updatable_dir() {
                Ok(install) => install,
                Err(why) => return Job::Update(UpdateStatus::Failed(why)),
            };
            let dir = updates_dir();
            let cancel = AtomicBool::new(false);
            let mut last = Instant::now();
            let r = std::fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|_| {
                    fp_updater::download(
                        &u,
                        &dir,
                        |done, total| {
                            if last.elapsed() > Duration::from_millis(250) {
                                last = Instant::now();
                                let _ =
                                    tx.send(Job::Update(UpdateStatus::Downloading { done, total }));
                            }
                        },
                        &cancel,
                    )
                    .map_err(|e| e.to_string())
                })
                .and_then(|zip| {
                    fp_updater::install::install_expecting(&zip, &install, &u.version)
                        .map_err(|e| e.to_string())
                });
            match r {
                Ok(v) => Job::Update(UpdateStatus::Installed {
                    version: v.to_string(),
                }),
                Err(e) => Job::Update(UpdateStatus::Failed(e)),
            }
        });
    }

    /// Deletes the downloaded updates that are installed by now.
    pub(super) fn clear_old_updates(&self) {
        let Ok(current) = fp_updater::Version::parse(env!("CARGO_PKG_VERSION")) else {
            return;
        };
        self.jobs.spawn("update-cleanup", move || {
            match fp_updater::clear_downloads(&updates_dir(), &current) {
                Ok(0) => {}
                Ok(freed) => log::info!("updates: {} MB of old downloads deleted", freed >> 20),
                Err(e) => log::warn!("updates: old downloads stay: {e}"),
            }
            Job::Done
        });
    }

    /// Takes in finished background work and the metadata worker's progress.
    pub(super) fn poll_jobs(&mut self) {
        self.check_folder_play_all();
        self.services.poll_source_updates();
        for job in self.jobs.poll() {
            self.on_job(job);
        }
        self.poll_worker();
        self.poll_downloads();
    }

    fn on_job(&mut self, job: Job) {
        match job {
            Job::Opened(seq, r) => self.opened(seq, *r),
            Job::Listed {
                source,
                location,
                result,
                new_key,
            } => self.listed(&source, location.as_deref(), result, new_key),
            Job::ScanStatus { source, status } => {
                if let Some(s) = self.ui.scans.get_mut(&source) {
                    *s = status;
                }
                // Listing a share can take a while: what is found shows.
                if self.share_scans.contains_key(&source)
                    && let Some(l) = self.ui.library_page(&source)
                {
                    l.grid.results = None;
                }
            }
            Job::ScanDone {
                source,
                result,
                told,
            } => self.scanned(&source, result, told),
            Job::ShareScanned {
                source,
                stop,
                result,
                told,
            } => self.share_scanned(&source, &stop, result, told),
            Job::Catalog {
                source,
                seq,
                result,
            } => {
                if let Some(j) = self.ui.catalog_views(&source).find(|j| j.awaits(seq)) {
                    j.loaded(seq, *result);
                }
            }
            Job::NextEpisode(seq, req) => {
                if let Some(req) = req.filter(|_| seq == self.open_seq) {
                    self.queue.add_next_episode(*req);
                }
            }
            Job::PlayAll(result) => match result {
                Ok((reqs, from)) if !reqs.is_empty() => self.apply(Action::PlayAll(reqs, from)),
                Ok(_) => self.ui.toast(tr!("toast-nothing-to-play")),
                Err(e) => self.ui.toast(e),
            },
            Job::FolderPlayAll { cancel, result } => {
                self.folder_play_all_done(&cancel, result);
            }
            Job::FolderPlayAllLarge(cancel) => self.folder_play_all_large(&cancel),
            Job::FeedLibrary {
                source,
                result,
                cached,
            } => {
                if let Some(f) = self.ui.feed_page(&source) {
                    f.loaded(result, cached);
                }
            }
            Job::FeedScan { source, scenes } => {
                if let Some(f) = self.ui.feed_page(&source) {
                    f.scanned(scenes);
                }
            }
            Job::FeedScene {
                source,
                url,
                full,
                result,
            } => {
                if !full {
                    self.feed_busy = self.feed_busy.saturating_sub(1);
                }
                if let Some(f) = self.ui.feed_page(&source) {
                    f.scene_loaded(&url, *result, full);
                }
                self.pump_feed();
                // A batch of details done: kept with the listing, so a search
                // finds their tags next time too.
                if self.feed_busy == 0
                    && self.feed_queue.is_empty()
                    && let Some(f) = self.ui.feed_page(&source).filter(|f| f.unsaved > 0)
                {
                    f.unsaved = 0;
                    let lib = f.library();
                    self.jobs.spawn("feed-save", move || {
                        let path = fp_sources::FeedLibrary::cache_path(&source);
                        if let Err(e) = lib.save(&path) {
                            log::warn!("saving the listing of {source}: {e}");
                        }
                        Job::Done
                    });
                }
            }
            Job::DeleteCheck {
                source_id,
                location,
                allowed,
            } => {
                let check = match allowed {
                    Some(allowed) => ui::ServerCheck::Answered(allowed),
                    None => ui::ServerCheck::Failed(Instant::now()),
                };
                self.ui.delete_checks.insert((source_id, location), check);
                self.panels[MAIN].request_repaint();
            }
            Job::Deleted {
                target,
                playing,
                result,
            } => self.on_deleted(target, playing, result),
            Job::DownloadCheck {
                source_id,
                location,
                allowed,
            } => {
                let check = match allowed {
                    Some(allowed) => ui::ServerCheck::Answered(allowed),
                    None => ui::ServerCheck::Failed(Instant::now()),
                };
                self.ui.download_checks.insert((source_id, location), check);
                self.panels[MAIN].request_repaint();
            }
            Job::DownloadAdded {
                location,
                title,
                result,
            } => self.download_added(location, title, result),
            Job::Toast(t) => self.ui.toast(t),
            Job::Done | Job::WebPageOpened(Ok(())) => {}
            Job::SubtitleSearch(job) => self.subtitle_search_finished(*job),
            Job::Subtitles {
                seq,
                selection,
                search,
                location,
                result,
            } => self.subtitle_file_finished(seq, selection, search, location, result),
            Job::Dlna(r) => {
                self.ui.dlna_searching = false;
                match r {
                    Ok(d) => self.ui.dlna_found = d,
                    Err(e) => self
                        .ui
                        .toast(tr!("dlna-search-failed", error = e.to_string())),
                }
            }
            // A device connected before haptics were turned off and on
            // again, or that was removed or changed meanwhile, is let go.
            Job::Device(cfg, generation, _)
                if generation != self.services.haptics_generation()
                    || !self.settings.haptic_devices.contains(&cfg) =>
            {
                log::info!("haptics {}: dropped a late connection", cfg.label());
            }
            Job::Device(cfg, _, r) => {
                if let Err(e) = &r {
                    log::warn!("haptics {}: {e}", cfg.label());
                    self.ui.toast(format!("{}: {e}", cfg.label()));
                }
                self.services.device_connected(cfg, r);
            }
            Job::Mounted(device, r) => match r {
                // check_mounts announces the new drive.
                Ok(p) => log::info!("mounted /dev/{device} at {}", p.display()),
                Err(e) => {
                    log::warn!("mounting /dev/{device}: {e}");
                    self.ui
                        .toast(tr!("drive-mount-failed", error = e.to_string()));
                }
            },
            Job::Update(status) => self.ui.update = status,
            Job::UpdateChecked(seq, status, update) => {
                if seq == self.update_check {
                    if let UpdateStatus::Available { version, .. } = &status
                        && self.start_check == Some(seq)
                    {
                        self.update_notice = Some(tr!("update-notice", version = version.as_str()));
                    }
                    self.update = update.map(|u| *u);
                    self.ui.update = status;
                }
            }
            Job::QuickConnectInitiated(seq, r) => self.quick_connect_code(seq, r),
            Job::QuickConnectPolled(secret, r) => self.quick_connect_answer(&secret, r),
            Job::NfsRootChecked(c, r, saved) => self.nfs_root_checked(*c, r, saved),
            Job::PlexInitiated(generation, result) => self.plex_initiated(generation, result),
            Job::PlexPolled(generation, result) => self.plex_polled(generation, *result),
            Job::PlexConnected(generation, result) => self.plex_connected(generation, *result),
            Job::OneDriveStarted(generation, result) => self.onedrive_started(generation, result),
            Job::OneDrivePolled(generation, code, result) => {
                self.onedrive_polled(generation, code, *result);
            }
            Job::CrashReport(report) => {
                self.ui.crash = Some(ui::crash::CrashPrompt::new(*report));
                self.show_browser = true;
                self.ui_visible = true;
            }
            Job::CrashSent(Ok(())) => {
                self.ui.crash = None;
                self.ui.toast(tr!("crash-sent"));
            }
            Job::CrashSent(Err(e)) => {
                if let Some(c) = &mut self.ui.crash {
                    c.sending = false;
                    c.error = Some(e);
                }
            }
            Job::DiagnosticsGathered(d) => self.diagnostics_gathered(*d),
            Job::DiagnosticsSent(r) => self.diagnostics_sent(r),
            Job::WebPageOpened(Err(e)) => {
                log::warn!("opening a web page: {e}");
                self.ui.toast(tr!("error-open-page", error = e));
            }
            Job::DecoderFreed(r) => self.decoder_freed(r),
        }
    }

    /// Location aliases (raw path, `volume://` stable URI, canonical URI) that
    /// may refer to the deleted item across queue, library, playback and pages.
    pub(super) fn deleted_location_keys(
        &self,
        source_id: Option<&str>,
        location: &str,
    ) -> Vec<String> {
        let mut keys = Vec::new();
        let mut push = |s: &str| {
            if !s.is_empty() && !keys.iter().any(|k| k == s) {
                keys.push(s.to_string());
            }
        };
        push(location);
        let stable = fp_core::volume::stable(location);
        push(stable.as_ref());
        if let Some(resolved) = fp_core::volume::resolve(location) {
            push(&resolved);
        }
        if let Some(stripped) = location.strip_prefix("file://") {
            push(stripped);
            push(fp_core::volume::stable(stripped).as_ref());
        }
        let owner = fp_sources::location_owner(location).or_else(|| source_id.map(str::to_owned));
        if let Some(src) = owner
            .as_deref()
            .and_then(|id| self.services.opener.source(id))
        {
            if let Some(c) = src.canonical_location(location) {
                push(&c);
            }
            if let Some(resolved) = fp_core::volume::resolve(location)
                && let Some(c) = src.canonical_location(&resolved)
            {
                push(&c);
            }
        }
        keys
    }

    fn on_deleted(&mut self, target: ui::DeleteTarget, playing: bool, result: Result<(), String>) {
        self.ui.deleting = None;
        self.panels[MAIN].request_repaint();
        if let Err(e) = result {
            self.ui.toast(tr!("delete-failed", error = e.as_str()));
            return;
        }
        let ui::DeleteTarget {
            title,
            location,
            source_id,
            catalog_item_id,
        } = target;
        let keys = self.deleted_location_keys(source_id.as_deref(), &location);
        self.ui.delete_checks.clear();

        if self
            .playback
            .as_ref()
            .is_some_and(|p| keys.contains(&p.request.location))
        {
            self.close_playback();
        }
        let next = self
            .queue
            .remove_where(|r| keys.contains(&r.location), self.settings.loop_playlist);
        if self
            .ui
            .picking
            .as_ref()
            .is_some_and(|p| p.reqs.iter().any(|r| keys.contains(&r.location)))
        {
            self.ui.picking = None;
        }
        if let Some(scan) = &mut self.folder_play_all {
            if let FolderPlayAllState::Partial { requests, .. } = &mut scan.state {
                requests.retain(|r| !keys.contains(&r.location));
            }
            scan.deleted.extend(keys.iter().cloned());
        }

        for k in &keys {
            self.thumbs.forget(k);
            if let Ok(Some(rec)) = self.services.library.get_by_location(k) {
                if let Some(pic) = rec.picture() {
                    self.thumbs.forget(&pic);
                }
                for p in [rec.thumbnail.as_ref(), rec.resume_thumbnail.as_ref()]
                    .into_iter()
                    .flatten()
                {
                    self.thumbs.forget(&p.to_string_lossy());
                }
                if let Some(url) = &rec.thumbnail_url {
                    self.thumbs.forget(url);
                }
                if self.ui.details.is_some_and(|(_, id)| id == rec.id) {
                    self.ui.details = None;
                }
                if self.ui.format_drawer == Some(rec.id) {
                    self.ui.format_drawer = None;
                }
                // Its download goes with it, found before its row is gone.
                if let Some(folder) = self.services.downloads.release(rec.id) {
                    self.jobs.spawn("download-delete", move || {
                        crate::downloads::delete_folders(&[folder]);
                        Job::Done
                    });
                }
                if let Err(e) = self.services.library.remove_media(rec.id) {
                    log::warn!("removing deleted media {} from library: {e}", rec.location);
                }
            }
        }

        let mut feed_saved = false;
        // From the source open, and those kept as they were left.
        for sv in self.ui.source.iter_mut().chain(self.ui.left.values_mut()) {
            // A media server's item ids are its own: another server can
            // have the same one.
            let own_source = source_id.as_deref() == Some(sv.source.as_str());
            match &mut sv.page {
                SourcePage::Folders(b) => remove_from_browse(b, &keys, &mut self.thumbs),
                SourcePage::Local(l) => {
                    if let Some(b) = &mut l.folder {
                        remove_from_browse(b, &keys, &mut self.thumbs);
                    }
                }
                SourcePage::Library(l) => {
                    if let Some(b) = &mut l.folder {
                        remove_from_browse(b, &keys, &mut self.thumbs);
                    }
                }
                SourcePage::Catalog(j) => {
                    if let Some(b) = j.folder_mut() {
                        remove_from_browse(b, &keys, &mut self.thumbs);
                    }
                    let id = catalog_item_id.as_deref().filter(|_| own_source);
                    for thumb in j.remove_item(id, &keys) {
                        self.thumbs.forget(&thumb);
                    }
                }
                SourcePage::Feed(f) => {
                    let (changed, forgotten) = f.remove_scene(&keys);
                    for thumb in forgotten {
                        self.thumbs.forget(&thumb);
                    }
                    if changed && let Some(src) = source_id.clone() {
                        f.unsaved = 0;
                        feed_saved = true;
                        let lib = f.library();
                        self.jobs.spawn("feed-save", move || {
                            let path = fp_sources::FeedLibrary::cache_path(&src);
                            if let Err(e) = lib.save(&path) {
                                log::warn!("saving the listing of {src}: {e}");
                            }
                            Job::Done
                        });
                    }
                }
                // Its rows are read again with the downloads' generation.
                SourcePage::Downloads(_) => {}
            }
        }
        if let Some(h) = self.ui.home_server.as_mut() {
            let id = catalog_item_id
                .as_deref()
                .filter(|_| source_id.as_ref() == Some(&h.source));
            for thumb in h.view.remove_item(id, &keys) {
                self.thumbs.forget(&thumb);
            }
        }
        // A feed opens from its saved listing, so a video deleted elsewhere
        // leaves that too.
        if !feed_saved
            && let Some(src) = source_id
            && self
                .services
                .opener
                .source(&src)
                .is_some_and(|s| s.as_scene_feed().is_some())
        {
            let keys = keys.clone();
            self.jobs.spawn("feed-save", move || {
                let path = fp_sources::FeedLibrary::cache_path(&src);
                if let Some(mut lib) = fp_sources::FeedLibrary::load(&path)
                    && lib.remove(&keys)
                    && let Err(e) = lib.save(&path)
                {
                    log::warn!("saving the listing of {src}: {e}");
                }
                Job::Done
            });
        }

        self.ui.invalidate();
        let shown = ui::widgets::display_title(&title);
        self.ui.toast(tr!("toast-deleted", title = shown.as_str()));
        self.panels[MAIN].request_repaint();
        // Up next goes on, unless another video was opened meanwhile.
        if playing
            && self.playback.is_none()
            && self.ui.opening.is_none()
            && let Some(req) = next.and_then(|i| self.queue.jump(i).cloned())
        {
            self.open_request(req);
        }
    }

    /// A video finished opening; one asked for before the latest is closed.
    fn opened(&mut self, seq: u64, r: Result<Opened, String>) {
        if let Ok(o) = &r {
            for was in &o.were {
                self.queue.follow(was, &o.playback.request);
            }
        }
        if seq != self.open_seq {
            if let Ok(o) = r {
                o.playback.close(&self.services.library);
            }
            return;
        }
        self.ui.opening = None;
        let retried = self.hardware_retry_open.take() == Some(seq);
        let from_free = self.freed_decoder_open.take() == Some(seq);
        match r {
            // Its source was locked while it opened.
            Ok(o) if self.locked_source_of(&o.playback.request).is_some() => {
                o.playback.close(&self.services.library);
                self.cast_opened(false);
            }
            Ok(mut o) => {
                if retried && o.playback.player.stats().hardware {
                    self.ui.toast(tr!("toast-decoder-started"));
                }
                if from_free {
                    o.playback.after_free_decoder = true;
                    if o.playback.player.stats().hardware {
                        self.ui.toast(tr!("toast-decoder-freed-playing"));
                    } else {
                        o.playback
                            .suppress_free_decoder(self.settings.hardware_decoding);
                        self.ui.toast(tr!("toast-decoder-not-freed"));
                    }
                }
                if let Some(old) = self.playback.take() {
                    self.close_video(old);
                }
                if let Some(h) = self.services.haptics() {
                    h.load(o.scripts);
                }
                self.playback = Some(o.playback);
                if let Some(r) = &mut self.perf_readings {
                    r.new_video();
                }
                if let Some(p) = &mut self.playback {
                    p.place_flat(self.offsets.main[0]);
                }
                self.ui.open_error = None;
                self.ui.adjust_open = false;
                self.ui.tracks_open = self.reopen_tracks;
                // An earlier open or autoplay can complete during a scan.
                // Keep the scan controls visible.
                self.show_browser = self
                    .folder_play_all
                    .as_ref()
                    .is_some_and(|scan| scan.state.status().is_some());
                if !self.open_hidden {
                    self.ui_visible = true;
                }
                if self.headset_off {
                    self.pause_unwatched();
                }
                self.cast_opened(true);
                self.last_activity = Instant::now();
                self.sub_key.clear();
                self.ui.invalidate();
                self.find_next_episode();
                self.note_what_plays();
            }
            Err(e) => {
                log::warn!("open failed: {e}");
                self.cast_opened(false);
                self.ui.open_error = Some(e);
            }
        }
    }

    /// Notes what the video now open is known by wherever its file goes,
    /// while the file is surely there.
    fn note_what_plays(&self) {
        let Some((id, p)) = self
            .playback
            .as_ref()
            .filter(|p| !p.downloaded)
            .and_then(|p| Some((p.record_id?, p)))
        else {
            return;
        };
        let (opener, library) = (self.services.opener.clone(), self.services.library.clone());
        let entry = p.request.entry.clone();
        self.jobs.spawn("note", move || {
            crate::prober::background();
            crate::follow::note(&opener, &library, id, entry.as_ref());
            Job::Done
        });
    }

    /// A folder listing, for the folder on screen if it is still that one.
    fn listed(
        &mut self,
        source: &str,
        location: Option<&str>,
        result: Result<Vec<fp_core::source::Entry>, String>,
        new_key: Option<ui::ServerKey>,
    ) {
        let Some(b) = self
            .ui
            .folder_mut()
            .filter(|b| b.source == source && b.location.as_deref() == location)
        else {
            return;
        };
        b.loading = false;
        b.new_key = new_key;
        match result {
            Ok(mut e) => {
                fp_sources::sort_entries_by(&mut e, self.settings.browse_sort);
                b.entries = e;
                b.error = None;
            }
            Err(e) => b.error = Some(e),
        }
    }

    // A Quick Connect answer for a form that has moved on (cancelled,
    // closed, asked again) is dropped.

    fn quick_connect_code(&mut self, seq: u64, r: Result<fp_sources::QuickConnectState, String>) {
        let Some(f) = self.ui.source_form.as_mut() else {
            return;
        };
        if f.quick_connect != QuickConnect::Requesting || seq != self.quick_connect_request {
            return;
        }
        f.quick_connect = match r {
            Ok(qc) => QuickConnect::Waiting {
                code: qc.code,
                secret: qc.secret,
                polled: Instant::now(),
            },
            Err(e) => QuickConnect::Failed(e),
        };
        self.panels[MAIN].request_repaint();
    }

    fn quick_connect_answer(&mut self, secret: &str, r: Result<Option<(String, String)>, String>) {
        let (token, user_id) = match r {
            Ok(Some(t)) => t,
            Ok(None) => return,
            // Asked again shortly; a code that expired stays up until
            // cancelled.
            Err(e) => {
                log::warn!("Quick Connect poll error: {e}");
                return;
            }
        };
        let Some(f) = self.ui.source_form.as_mut() else {
            return;
        };
        if !matches!(&f.quick_connect, QuickConnect::Waiting { secret: s, .. } if s == secret) {
            return;
        }
        f.quick_connect = QuickConnect::Authorized {
            token,
            user_id: Some(user_id),
        };
        self.ui.toast(tr!("quick-connect-authorized-toast"));
        self.panels[MAIN].request_repaint();
    }

    /// Shows what the metadata worker made. A toast says so once when it has
    /// several videos to go through, not again when it goes on after playback.
    fn poll_worker(&mut self) {
        let Some(rx) = &self.services.worker_events else {
            return;
        };
        let playing = self.playback.is_some() || self.ui.opening.is_some();
        for ev in rx.try_iter() {
            use fp_library::WorkerEvent as E;
            let (done, total) = match ev {
                E::Processed {
                    id,
                    done,
                    total,
                    thumbnail,
                    ..
                } => {
                    // Made again under the same name (another format, a
                    // changed file): the old picture must not stay.
                    if thumbnail
                        && let Ok(Some(r)) = self.services.library.get(id)
                        && let Some(p) = r.thumbnail
                    {
                        self.thumbs.forget(&p.display().to_string());
                    }
                    (done, total)
                }
                E::Failed { done, total, .. } => (done, total),
                E::ResumeThumbnail { .. } | E::ResumeThumbnailsDeleted(_) => {
                    self.ui.invalidate();
                    continue;
                }
                E::Idle { processed, failed } => {
                    if processed + failed > 0 {
                        self.ui.invalidate();
                        self.thumbs.retry_failed();
                    }
                    if !playing {
                        self.worker_told = false;
                    }
                    continue;
                }
                E::Error(e) => {
                    log::warn!("metadata worker: {e}");
                    continue;
                }
                E::Started { .. } | E::Stopped => continue,
            };
            // Another message, such as a scan's, is read first.
            let free = self.ui.current_toast().is_none() && self.ui.open_error.is_none();
            if !self.worker_told && !playing && free && done < total {
                self.worker_told = true;
                self.ui.toast(if self.settings.make_thumbnails {
                    tr!("toast-thumbnails", count = total)
                } else {
                    tr!("toast-reading-videos", count = total)
                });
                self.panels[MAIN].request_repaint();
            }
            if done % 12 == 0 || done == total {
                self.ui.invalidate();
                self.thumbs.retry_failed();
            }
        }
    }

    /// Mounts cards and drives SteamOS leaves unmounted (exFAT/FAT/NTFS
    /// microSD cards, any USB drive), once per insertion.
    pub(super) fn mount_drives(&mut self) {
        let drives = crate::drives::unmounted_drives();
        // Forget drives that were removed (or mounted), so they are tried
        // again when inserted again.
        self.mount_tried
            .retain(|d| drives.iter().any(|u| &u.device == d));
        for d in drives {
            if self.mount_tried.contains(&d.device) {
                continue;
            }
            log::info!("mounting /dev/{} ({})", d.device, d.fs_type);
            self.mount_tried.push(d.device.clone());
            self.jobs.spawn("mount", move || {
                let r = crate::drives::mount_drive(&d);
                Job::Mounted(d.device, r)
            });
        }
    }

    /// Notices microSD cards and USB drives being inserted or removed.
    pub(super) fn check_mounts(&mut self) {
        if self.mounts_checked.elapsed() < Duration::from_secs(3) {
            return;
        }
        self.mounts_checked = Instant::now();
        self.mount_drives();
        let now = crate::drives::refresh_mounts();
        if now == self.mounts {
            return;
        }
        let added: Vec<_> = now
            .iter()
            .filter(|m| !self.mounts.contains(m))
            .cloned()
            .collect();
        self.mounts = now;
        if let Some(m) = added.first() {
            let name = m.name();
            log::info!("drive mounted: {}", m.mount.display());
            self.ui.toast(tr!("drive-found", name = name.as_str()));
            self.scan_libraries(|l| l.card.is_some(), false, false);
        } else {
            log::info!("a drive was removed");
        }
        self.ui.invalidate();
        if let Some(b) = self
            .ui
            .folder_mut()
            .filter(|b| b.source == crate::services::REMOVABLE_SOURCE)
        {
            let loc = b.location.clone();
            self.browse(crate::services::REMOVABLE_SOURCE.into(), loc);
        }
    }

    /// Ends Steam's browser helpers holding the hardware decoder off the
    /// frame loop, then reopens the video in hardware.
    pub(super) fn free_decoder(&mut self) {
        if self.ui.freeing_decoder {
            return;
        }
        self.ui.freeing_decoder = true;
        self.decoder_freed_at = Some(Instant::now());
        self.repaint_all();
        self.jobs.spawn("free-decoder", || {
            Job::DecoderFreed(fp_media::free_steam_browser_decoder().map_err(|e| e.to_string()))
        });
    }

    /// With Free decoder automatically on, does so as soon as the button
    /// shows, unless the helpers were ended moments ago: then it stays, to
    /// be pressed.
    pub(super) fn free_decoder_unasked(&mut self) {
        let lately = self
            .decoder_freed_at
            .is_some_and(|at| at.elapsed() < FREE_DECODER_REST);
        if self.settings.free_decoder
            && self
                .playback
                .as_mut()
                .is_some_and(Playback::take_free_offer)
            && !lately
        {
            self.free_decoder();
        }
    }

    fn decoder_freed(&mut self, result: Result<usize, String>) {
        self.ui.freeing_decoder = false;
        self.repaint_all();
        match result {
            Ok(_) => {
                if self
                    .playback
                    .as_ref()
                    .is_some_and(|p| !p.player.stats().hardware)
                {
                    let before = self.open_seq;
                    self.reopen();
                    if self.open_seq != before {
                        self.freed_decoder_open = Some(self.open_seq);
                    }
                } else if self.ui.opening.is_none() {
                    self.ui.toast(tr!("toast-decoder-freed"));
                }
            }
            Err(e) => {
                log::warn!("freeing the hardware decoder: {e}");
                if let Some(p) = &mut self.playback {
                    p.suppress_free_decoder(self.settings.hardware_decoding);
                }
                self.ui.toast(tr!("toast-decoder-not-freed"));
            }
        }
    }

    /// Opens the video playing again from where it is.
    pub(super) fn reopen(&mut self) {
        let Some(p) = &self.playback else {
            return;
        };
        let req = OpenRequest {
            start_at: Some(p.player.position()),
            paused: p.player.is_paused(),
            picked: p.picked.clone(),
            ..p.request.clone()
        };
        self.open_request(req);
    }

    /// Plays video stream `stream` of the file from where it is, and keeps
    /// it as this video's pick. The file opens again for it: another track
    /// can have another codec, size and 3D format.
    pub(super) fn play_video_track(&mut self, stream: usize) {
        let Some(p) = &mut self.playback else {
            return;
        };
        if p.transcoding.is_some() || p.player.info().video == Some(stream) {
            return;
        }
        p.picked.video = Some(stream);
        p.save_tracks(&self.services.library);
        self.reopen();
    }

    /// Opens the video playing again from where it is, to try the hardware
    /// decoder once more after it failed to start; says so if it now plays
    /// in hardware.
    pub(super) fn retry_hardware_decoder(&mut self) {
        let before = self.open_seq;
        self.reopen();
        if self.open_seq != before {
            self.hardware_retry_open = Some(self.open_seq);
        }
    }

    /// Opens the video playing again from where it is, as `quality`.
    pub(super) fn play_quality(&mut self, quality: playback::Quality) {
        let Some(p) = &self.playback else {
            return;
        };
        let transcode = match &quality {
            playback::Quality::Transcode(id) => Some(id.clone()),
            _ => None,
        };
        if p.request.quality == quality && p.request.transcode == transcode {
            return;
        }
        let req = OpenRequest {
            start_at: Some(p.player.position()),
            paused: p.player.is_paused(),
            quality,
            transcode,
            ..p.request.clone()
        };
        self.open_request(req);
    }

    pub(super) fn play_source_track(
        &mut self,
        audio: Option<String>,
        subtitle: Option<Option<String>>,
    ) {
        let Some(p) = &mut self.playback else { return };
        if p.transcoding.is_none() || p.source_tracks.is_empty() {
            return;
        }
        // Kept for when this video next opens, as a pick in the player is.
        if let Some(id) = &audio {
            p.picked.audio = p
                .source_tracks
                .iter()
                .find(|t| !t.subtitle && t.id == *id)
                .and_then(|t| t.index);
        }
        if let Some(subtitle) = &subtitle {
            self.subtitle_search.selection += 1;
            p.picked.subtitles =
                playback::picked_source_subtitles(subtitle.as_deref(), &p.source_tracks);
        }
        p.save_tracks(&self.services.library);
        let mut req = p.request.clone();
        req.start_at = Some(p.player.position());
        req.paused = p.player.is_paused();
        if let Some(audio) = audio {
            req.source_audio = Some(audio);
        }
        if let Some(subtitle) = subtitle {
            req.source_subtitle = Some(subtitle.unwrap_or_else(|| "0".into()));
        }
        self.open_request(req);
    }

    /// Asks the server for the series' next episode after an episode
    /// opened on its own, or reached from one, for Up next.
    fn find_next_episode(&mut self) {
        let Some(p) = self
            .playback
            .as_ref()
            .filter(|_| self.queue.wants_next_episode())
        else {
            return;
        };
        let Some(source_id) = p.request.source_id.clone() else {
            return;
        };
        let Some(src) = self.services.opener.source(&source_id) else {
            return;
        };
        let location = p.request.location.clone();
        let seq = self.open_seq;
        self.jobs.spawn("next-episode", move || {
            let next = src.as_catalog().and_then(|catalog| {
                let id = catalog.id_of(&location)?;
                fp_sources::catalog::next_episode(catalog, &id)
                    .inspect_err(|e| log::info!("next episode after {id}: {e}"))
                    .ok()
                    .flatten()
            });
            Job::NextEpisode(
                seq,
                next.map(|item| Box::new(ui::catalog::request(&source_id, &item, false))),
            )
        });
    }

    pub(super) fn open_request(&mut self, mut req: OpenRequest) {
        // A file on a card goes by the card's ID, as the library has it.
        req.location = fp_core::volume::stable(&req.location).into_owned();
        if let Some(e) = req.entry.as_mut() {
            e.location = fp_core::volume::stable(&e.location).into_owned();
        }
        self.cast_opens(&mut req);
        if let Some(source) = self.locked_source_of(&req) {
            let name = self.source_name(&source);
            self.ui.toast(tr!("source-is-locked", name = name));
            self.ask_pin(&source);
            self.cast_opened(false);
            return;
        }
        self.close_subtitle_search();
        self.reopen_tracks = false;
        self.hardware_retry_open = None;
        // A second Next while the first video still opens keeps the controls
        // hidden too.
        self.open_hidden = !self.ui_visible
            && (self.playback.is_some() || (self.open_hidden && self.ui.opening.is_some()));
        self.freed_decoder_open = None;
        // Close the current video first: it holds a hardware decoder session,
        // and with Steam holding others the new video could not get one, fell
        // back to software and stuttered ("Hardware decoder busy"). It
        // closes on a thread of its own; the open job waits for it.
        if let Some(p) = self.playback.take() {
            self.close_video(p);
            if let Some(h) = self.services.haptics() {
                h.clear();
            }
            self.ui.invalidate();
        }
        self.open_seq += 1;
        self.open_started = Instant::now();
        let lib = self.services.library.clone();
        let seq = self.open_seq;
        let opener = self.services.opener.clone();
        let settings = self.settings.clone();
        let reports = self.services.watch.clone();
        self.ui.opening = Some(req.shown_title());
        self.ui.open_error = None;
        self.services.set_worker_busy(true);
        self.jobs.spawn("open", move || {
            let opened = playback::open(req, &opener, &lib, &settings, &reports);
            Job::Opened(seq, Box::new(opened))
        });
    }

    /// Gives up on a video that has been opening for [`OPEN_TIMEOUT`]: says
    /// so, and closes it if it opens after all (its answer is stale then).
    pub(super) fn give_up_slow_open(&mut self) {
        if self.ui.opening.is_none() || self.open_started.elapsed() < OPEN_TIMEOUT {
            return;
        }
        let title = self.ui.opening.take().unwrap_or_default();
        log::warn!(
            "gave up opening {} after {} s",
            if self.cast.opening {
                "a cast video"
            } else {
                &title
            },
            OPEN_TIMEOUT.as_secs()
        );
        self.open_seq += 1;
        self.cast.stop_opening();
        self.cast_opened(false);
        let seconds = OPEN_TIMEOUT.as_secs();
        self.ui.open_error = Some(tr!(
            "open-timeout",
            title = title.as_str(),
            seconds = seconds
        ));
        self.ui.invalidate();
    }
}

fn remove_from_browse(b: &mut Browse, keys: &[String], thumbs: &mut ui::thumbs::Thumbs) {
    b.entries.retain(|e| {
        if keys.contains(&e.location) {
            if let Some(t) = &e.thumbnail_url {
                thumbs.forget(t);
            }
            false
        } else {
            true
        }
    });
}

/// Where updates are downloaded to.
fn updates_dir() -> std::path::PathBuf {
    fp_core::dirs::data_dir().join("updates")
}

/// The app's folder, unless it was unpacked where the app keeps its library:
/// an update would move that aside with the version before, and the next one
/// delete it. On Windows updates move single files.
fn updatable_dir() -> Result<std::path::PathBuf, String> {
    use fp_core::dirs::{cache_dir, config_dir, data_dir};
    let install = fp_updater::current_install_dir().map_err(|e| e.to_string())?;
    if !cfg!(windows) && is_one_of(&install, &[config_dir(), data_dir(), cache_dir()]) {
        let folder = install.display().to_string();
        return Err(tr!("settings-update-in-library", folder = folder));
    }
    Ok(install)
}

/// Whether `dir` is one of `others`, by whatever path.
fn is_one_of(dir: &std::path::Path, others: &[std::path::PathBuf]) -> bool {
    let real = |p: &std::path::Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    others.iter().any(|other| real(other) == real(dir))
}

/// Why an update check couldn't be made: GitHub turned away this network,
/// until the local time it said.
fn rate_limited(until: Option<u64>) -> String {
    let time = until
        .and_then(|t| i64::try_from(t).ok())
        .filter(|&t| t > crate::clock::unix_now())
        .map(crate::clock::time_at)
        .filter(|time| !time.is_empty());
    match time {
        Some(time) => tr!("settings-update-rate-limited", time = time),
        None => tr!("settings-update-rate-limited-later").to_string(),
    }
}

#[cfg(not(windows))]
fn show_web_page(address: &str) -> Result<(), String> {
    use std::process::Command;
    let mut open = if fp_core::on_a_pc() {
        let mut open = Command::new("xdg-open");
        // The library path is the launcher's, for our own libraries.
        open.arg(address)
            .env_remove("LD_LIBRARY_PATH")
            .env_remove("LD_PRELOAD");
        open
    } else {
        let mut steam = Command::new("steam");
        steam.arg(format!("steam://openurl/{address}"));
        steam
    };
    let status = open.status().map_err(|e| e.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| format!("{:?}: {status}", open.get_program()))
}

#[cfg(windows)]
fn show_web_page(address: &str) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let address: Vec<u16> = address.encode_utf16().chain([0]).collect();
    // SAFETY: NUL-terminated text; the rest may be null.
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            windows_sys::w!("open"),
            address.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;
    // Above 32 means it worked; below, what went wrong.
    (r > 32)
        .then_some(())
        .ok_or_else(|| std::io::Error::last_os_error().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_librarys_folder_is_known_by_whatever_path() {
        let dir = std::env::temp_dir().join(format!("fp-own-folder-{}", std::process::id()));
        let library = dir.join("frameplayerx");
        std::fs::create_dir_all(&library).unwrap();
        let own = [dir.join("missing"), library.clone()];
        assert!(is_one_of(&library, &own));
        assert!(is_one_of(&library.join("..").join("frameplayerx"), &own));
        assert!(!is_one_of(&dir, &own));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_rate_limit_says_when_it_ends_by_the_headsets_clock() {
        let soon = crate::clock::unix_now() + 600;
        let text = rate_limited(Some(soon as u64));
        assert!(text.contains(&crate::clock::time_at(soon)), "{text}");
        let later = tr!("settings-update-rate-limited-later");
        assert_eq!(rate_limited(None), later);
        assert_eq!(rate_limited(Some(1)), later, "already over");
    }

    #[test]
    fn thumbnails_are_announced_once_after_other_messages() {
        use fp_library::WorkerEvent as E;
        let settings = Settings {
            check_updates: false,
            ..Default::default()
        };
        let library = Library::open_in_memory().expect("in-memory library");
        let mut app = App::new(settings, library);
        let (tx, rx) = std::sync::mpsc::channel();
        app.services.worker_events = Some(rx);
        // The toast after one more event, gone by the next. Told by its count
        // alone: other tests load languages meanwhile.
        let said = |app: &mut App, e: E| {
            tx.send(e).unwrap();
            app.poll_worker();
            let text = app.ui.toast.take().map(|(text, _)| text);
            text.map(|t| {
                if t.contains("40") {
                    "40 videos"
                } else {
                    "other"
                }
            })
        };
        let made = |done, total| E::Processed {
            id: fp_library::MediaId(1),
            done,
            total,
            thumbnail: true,
            warning: None,
        };
        let idle = || E::Idle {
            processed: 1,
            failed: 0,
        };
        let announced = Some("40 videos");

        assert_eq!(said(&mut app, made(1, 1)), None, "a single video");
        said(&mut app, idle());

        app.ui.toast("Films scanned");
        assert_eq!(said(&mut app, made(1, 40)), Some("other"));
        assert_eq!(said(&mut app, made(2, 40)), announced);
        assert_eq!(said(&mut app, made(3, 40)), None, "once");

        // A video opened meanwhile holds the worker off.
        app.ui.opening = Some("Film".into());
        said(&mut app, idle());
        app.ui.opening = None;
        assert_eq!(said(&mut app, made(1, 37)), None, "it goes on");

        said(&mut app, idle());
        assert_eq!(said(&mut app, made(1, 40)), announced, "more videos later");
    }
}
