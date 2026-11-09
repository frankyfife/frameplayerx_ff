//! Carrying out what the interface asks for.

use super::*;
use crate::playback::{MAX_DELAY_MS, Timing, TrackKind};

impl App {
    pub(crate) fn apply(&mut self, a: Action) {
        match a {
            // Up next is this video alone.
            Action::Open(req) => {
                self.cancel_folder_play_all();
                self.queue.set(vec![req.clone()], 0);
                self.open_request(req);
            }
            Action::PlayAll(list, pos) => self.play_all(list, pos),
            Action::FolderPlayAll {
                source,
                location,
                sort,
                filter,
                from,
            } => self.folder_play_all(source, location, sort, filter, from),
            Action::CancelFolderPlayAll => self.cancel_folder_play_all(),
            Action::PlayFoundFolderVideos => self.play_found_folder_videos(),
            Action::CatalogPlayAll {
                source,
                query,
                from,
            } => self.catalog_play_all(source, query, from),
            Action::Queue { req, next } => self.queue_video(req, next),
            Action::QueueJump(i) => {
                if let Some(req) = self.queue.jump(i).cloned() {
                    self.show_browser = false;
                    self.open_request(req);
                }
            }
            Action::StepQueue(dir) => self.step_queue(dir),
            Action::QueueRemove(i) => self.queue.remove(i),
            Action::QueueMove(from, to) => self.queue.move_item(from, to),
            Action::QueueShuffle => self.queue.shuffle(crate::shuffle::new_seed()),
            Action::QueueClear => self.queue.clear_rest(),
            Action::ShowUpNext => {
                self.ui.screen = Screen::UpNext;
                self.ui.close_details_on(Screen::UpNext);
                self.ui.picking = None;
                self.show_browser = true;
                self.ui_visible = true;
            }
            Action::AddToPlaylist {
                playlist,
                name,
                reqs,
            } => self.add_to_playlist(playlist, &name, &reqs),
            Action::RenamePlaylist(id, name) => {
                let r = self.services.library.rename_playlist(id, &name);
                self.library_changed("the name", |e| tr!("error-save-name", error = e), r);
            }
            Action::DeletePlaylist(id) => {
                let r = self.services.library.delete_playlist(id);
                if self.ui.playlist == Some(id) {
                    self.ui.playlist = None;
                }
                self.library_changed("the change", |e| tr!("error-save-change", error = e), r);
            }
            Action::PlaylistRemove(id, at) => {
                let r = self.services.library.remove_from_playlist(id, at);
                self.library_changed("the change", |e| tr!("error-save-change", error = e), r);
            }
            Action::PlaylistMove(id, from, to) => {
                let r = self.services.library.move_playlist_item(id, from, to);
                self.library_changed("the change", |e| tr!("error-save-change", error = e), r);
            }
            Action::TogglePause => self.toggle_pause(),
            Action::Seek(t) => {
                if let Some(p) = self.player() {
                    p.seek(t, true);
                }
            }
            Action::SeekRelative(d) => {
                if let Some(p) = self.player() {
                    if p.can_seek() {
                        p.seek_relative(d);
                    } else {
                        self.ui.toast(tr!("player-no-skipping"));
                    }
                }
            }
            Action::StepFrame(forward) => {
                if let Some(p) = self.player() {
                    p.step_frame(forward);
                }
            }
            Action::SetSpeed(s) => {
                if let Some(p) = self.player() {
                    p.set_speed(s.clamp(0.25, 3.0));
                }
            }
            Action::SetVolume(v) => {
                if let Some(p) = self.player() {
                    p.set_volume(v);
                }
                self.settings.volume = v;
            }
            Action::SetAudioOutput(output) => {
                self.settings.audio_device = "default".into();
                self.settings.audio_output = output;
                if let Some(p) = self.player() {
                    p.set_audio_output(self.settings.audio_backend());
                }
            }
            Action::ClosePlayback => self.close_playback(),
            Action::SetFormat(f) => {
                let mut reopen = false;
                if let Some(p) = &mut self.playback {
                    let was_flat = p.format.projection == Projection::Flat;
                    p.set_format(&self.services.library, f);
                    if !was_flat {
                        p.place_flat(self.offsets.main[0]);
                    }
                    // Frame sequential and deinterlaced video decode
                    // differently.
                    let v = p.player.info().video_stream();
                    let paired = v.is_some_and(|v| v.frame_sequential);
                    let sequential =
                        p.format.stereo == fp_core::format::StereoLayout::FrameSequential;
                    let deinterlaced = v.is_some_and(|v| v.deinterlaced);
                    let interlaced = v.is_some_and(|v| {
                        !v.mvc
                            && !v.mv_hevc
                            && !sequential
                            && p.format.interlaced.unwrap_or(v.interlaced)
                    });
                    reopen = p.record_id.is_some()
                        && (paired != sequential || deinterlaced != interlaced);
                }
                if reopen {
                    self.reopen();
                }
                self.ui.invalidate();
            }
            Action::SaveKey => {
                if let Some(p) = &mut self.playback {
                    p.key_changed();
                }
            }
            Action::SaveView => {
                if let Some(p) = &mut self.playback {
                    match p.save_settings(&self.services.library) {
                        Ok(true) => self.ui.toast(tr!("toast-adjustments-saved")),
                        Ok(false) => {}
                        Err(e) => self
                            .ui
                            .toast(tr!("error-save-adjustments", error = e.to_string())),
                    }
                }
            }
            Action::ResetView => self.edit_view(|p, s| {
                p.settings = s.new_video_view();
                p.keyframes = Default::default();
            }),
            Action::SavePreset => {
                if let Some(p) = &self.playback {
                    let (view, format) = p.preset_parts();
                    if let Some(name) = self.settings.add_preset(view, format) {
                        self.ui.toast(tr!("toast-preset-saved", name = name));
                    }
                }
            }
            Action::ApplyPreset(i) => {
                self.apply_preset(i);
            }
            Action::AddKeyframe => self.edit_view(|p, _| {
                p.keyframes.insert(p.player.position(), p.settings);
            }),
            Action::ClearKeyframes => self.edit_view(|p, _| p.keyframes = Default::default()),
            Action::AddBookmark => self.add_bookmark(),
            Action::RemoveBookmark(i) => self.remove_bookmark(i),
            Action::LoopPart(mark) => {
                if let Some(p) = &mut self.playback {
                    let t = p.player.position();
                    match mark {
                        ui::PartMark::Start => p.part.mark_start(t),
                        ui::PartMark::End => p.part.mark_end(t, p.player.seeks()),
                        ui::PartMark::Clear => p.part.clear(),
                    }
                }
            }
            Action::SelectVideo(i) => self.play_video_track(i),
            Action::SelectAudio(i) => {
                if let Some(p) = &mut self.playback {
                    if p.file_tracks.is_some() {
                        if p.audio_playing() == Some(i) {
                            return;
                        }
                        p.picked.audio = Some(i);
                        p.save_tracks(&self.services.library);
                        self.reopen();
                        return;
                    }
                    p.player.select_audio(i);
                    p.picked.audio = Some(i);
                    p.request.source_audio = p
                        .source_tracks
                        .iter()
                        .find(|t| !t.subtitle && t.index == Some(i))
                        .map(|t| t.id.clone());
                    p.save_tracks(&self.services.library);
                    p.apply_timing();
                }
            }
            Action::Timing(kind, step) => self.adjust_timing(kind, step),
            Action::SelectSourceAudio(id) => self.play_source_track(Some(id), None),
            Action::SelectSourceSubtitles(id) => self.play_source_track(None, Some(id)),
            Action::SelectSubtitles(pick) => self.select_subtitles(pick),
            Action::SubtitleSearch(action) => self.subtitle_search_action(action),
            Action::SelectQuality(q) => self.play_quality(q),
            Action::ResetPlacement => self.reset_placement(),
            Action::SetFavorite(id, f) => {
                let r = self.services.library.set_favorite(id, f);
                self.library_changed("the favorite", |e| tr!("error-save-favorite", error = e), r);
            }
            Action::SetRating(id, rating) => {
                self.save_rating(id, rating);
                if let Ok(Some(r)) = self.services.library.get(id) {
                    self.rate_feed(&r.source_id, r.location, rating);
                }
            }
            Action::SetUserFormat(id, f) => {
                let r = self.services.library.set_user_format(id, f);
                self.library_changed("the format", |e| tr!("error-save-format", error = e), r);
                // Its pictures show the part of the frame the format picks.
                self.services.wake_worker();
            }
            Action::RemoveFromHistory(id) => {
                let r = self.services.library.remove_from_history(id);
                self.library_changed("the change", |e| tr!("error-save-change", error = e), r);
                // Its frame where it was left off goes.
                self.services.wake_worker();
            }
            Action::Rescan { source, force } => self.rescan(&source, force),
            Action::RetryFailed(source) => {
                let n = self
                    .services
                    .library
                    .retry_failed_probes(Some(&source))
                    .unwrap_or(0);
                self.services.wake_worker();
                self.ui.toast(tr!("toast-retrying", count = n));
            }
            Action::ClearHistory => self.clear_history(),
            Action::TurnOffHistory => {
                self.settings.watch_history = false;
                self.clear_history();
            }
            Action::ClearImageCache => {
                // Pictures on screen load again from their servers.
                self.thumbs.forget_remote();
                self.skip_thumbs.forget_remote();
                let images = self.services.images.clone();
                // A full cache is thousands of files: not on this thread.
                self.jobs.spawn("clear-images", move || {
                    let mb = images.clear().div_ceil(1 << 20);
                    Job::Toast(tr!("toast-image-cache-cleared", mb = mb))
                });
            }
            Action::AddSource(cfg, play_all_limit) => self.add_source(cfg, play_all_limit),
            Action::UpdateSource(cfg, play_all_limit) => self.update_source(cfg, play_all_limit),
            Action::RemoveSource(id) => self.remove_source(&id),
            Action::CheckDownload {
                source_id,
                location,
            } => self.check_download(source_id, location),
            Action::Download { req, title } => self.start_download(req, title),
            Action::RemoveDownload(id) => self.remove_download(id),
            Action::RetryDownload(id) => self.retry_download(id),
            Action::UnlockSource { source, pin } => self.unlock_source(source, &pin),
            Action::LockSource(id) => self.lock_source(&id),
            Action::SetSourcePin { source, pin } => self.set_source_pin(&source, pin),
            Action::OpenSource(source) => self.open_source(source),
            Action::Browse { source, location } => self.browse(source, location),
            Action::TrustKey { source, key } => self.trust_key(source, key),
            Action::Catalog { source, seq, load } => {
                self.catalog_job(source, seq, load, Duration::ZERO);
            }
            Action::CatalogMark {
                source,
                id,
                mark,
                on,
            } => self.mark_catalog(&source, id, mark, on),
            Action::CatalogVersion {
                source,
                location,
                version,
            } => {
                if let Some(mb) = self
                    .services
                    .opener
                    .source(&source)
                    .as_deref()
                    .and_then(|s| s.as_catalog())
                {
                    mb.set_version(&location, version.as_deref());
                }
            }
            Action::FeedLoad { source } => self.load_feed(source),
            Action::FeedFill {
                source,
                urls,
                front,
            } => self.queue_feed_scenes(&source, urls, front),
            Action::FeedScene { source, url } => self.load_feed_scene(source, url),
            Action::FeedFavorite { source, url, on } => self.mark_feed_favorite(&source, url, on),
            Action::FeedRating {
                source,
                url,
                rating,
            } => {
                if let Ok(Some(r)) = self.services.library.get_by_location(&url) {
                    self.save_rating(r.id, rating);
                }
                self.rate_feed(&source, url, rating);
            }
            Action::FeedVersion {
                source,
                url,
                version,
            } => {
                if let Some(feed) = self
                    .services
                    .opener
                    .source(&source)
                    .as_deref()
                    .and_then(|s| s.as_scene_feed())
                {
                    feed.set_version(&url, version.as_deref());
                }
            }
            Action::CheckDelete {
                source_id,
                location,
            } => self.check_delete(source_id, location),
            Action::DeleteFile(target) => self.delete_file(target),
            Action::DiscoverDlna => self.discover_dlna(),
            Action::QuickConnectInitiate {
                address,
                insecure_tls,
            } => self.quick_connect_initiate(address, insecure_tls),
            Action::QuickConnectPoll {
                address,
                secret,
                insecure_tls,
            } => self.quick_connect_poll(address, secret, insecure_tls),
            Action::AddDevice(cfg) => {
                if !self.settings.haptic_devices.contains(&cfg) {
                    self.settings.haptic_devices.push(cfg.clone());
                }
                self.connect_device(cfg);
            }
            Action::RemoveDevice(i) => {
                if i < self.settings.haptic_devices.len() {
                    let cfg = self.settings.haptic_devices.remove(i);
                    self.services.remove_device(&cfg);
                }
            }
            Action::ReconnectDevices => {
                self.services.remove_devices();
                self.connect_devices();
            }
            Action::RegenerateToken => {
                if let Some(h) = &self.services.remote
                    && let Err(e) = h.regenerate_token()
                {
                    self.ui.toast(e.to_string());
                }
            }
            Action::AnswerCast(answer) => self.answer_cast(answer),
            Action::ForgetCastDevices => self.forget_cast_devices(),
            Action::MakeDiscoverable(on) => {
                if let Some(remote) = &self.services.remote {
                    remote.make_discoverable(on);
                }
            }
            Action::NewPairingCode => {
                if let Some(h) = &self.services.remote {
                    h.new_pairing_code();
                }
            }
            Action::CheckUpdates => self.check_updates(),
            Action::InstallUpdate => self.install_update(),
            Action::PlexLinkStart => self.plex_link_start(),
            Action::PlexLinkPoll { generation, pin } => self.plex_link_poll(generation, pin),
            Action::PlexConnect(config) => self.plex_connect(config),
            Action::OneDriveStart => self.onedrive_start(),
            Action::OneDrivePoll { generation, code } => self.onedrive_poll(generation, code),
            Action::OpenWebPage(address) => self.open_web_page(address.as_str()),
            Action::SendCrashReport => self.send_crash_report(),
            Action::DismissCrashReport => self.ui.crash = None,
            Action::CloseWhatsNew => self.close_whats_new(),
            Action::OpenDiagnostics => self.open_diagnostics(),
            Action::SendDiagnostics => self.send_diagnostics(),
            Action::CloseDiagnostics => self.ui.diagnostics = None,
            Action::Recenter => self.recenter(),
            Action::TogglePassthrough => self.settings.passthrough = !self.settings.passthrough,
            Action::ToggleFollow => self.settings.follow = !self.settings.follow,
            Action::ToggleHandsFree => {
                self.settings.hands_free = !self.settings.hands_free;
                self.ui.toast(if self.settings.hands_free {
                    tr!("toast-hands-free-on")
                } else {
                    tr!("toast-hands-free-off")
                });
            }
            Action::ToggleLoopVideo => self.settings.loop_video = !self.settings.loop_video,
            Action::ToggleAutoplay => self.settings.autoplay = !self.settings.autoplay,
            Action::ToggleLoopPlaylist => {
                self.settings.loop_playlist = !self.settings.loop_playlist;
            }
            Action::ShowBrowser(show) => {
                self.show_browser = show;
                if show {
                    self.ui.invalidate();
                    self.refresh_source();
                }
            }
            Action::Quit => self.quit = true,
            Action::Restart => {
                self.quit = true;
                self.restart = true;
            }
            Action::HideControls => {
                self.ui_visible = false;
                self.show_browser = false;
            }
            Action::ShowControls => {
                self.ui_visible = true;
                self.last_activity = Instant::now();
            }
            Action::PlayUpNext => {
                if let Some(i) = self.up_next_after_credits() {
                    self.play_queued(i);
                }
            }
            Action::HideSkip => {
                if let Some(p) = &mut self.playback {
                    p.skips.hide();
                }
            }
            Action::RetryHardwareDecoder => self.retry_hardware_decoder(),
            Action::FreeDecoder => self.free_decoder(),
        }
    }

    /// What the last credits offer: the series' next episode, when it is
    /// next in Up next, unless this one, or part of it, repeats.
    pub(super) fn up_next_after_credits(&self) -> Option<usize> {
        let repeats =
            self.settings.loop_video || self.playback.as_ref().is_some_and(Playback::repeats_part);
        self.queue.next_episode().filter(|_| !repeats)
    }

    /// The open video's player.
    pub(super) fn player(&self) -> Option<&fp_media::Player> {
        self.playback.as_ref().map(|p| &p.player)
    }

    fn play_all(&mut self, list: Vec<OpenRequest>, pos: usize) {
        if let Some(req) = list.get(pos).cloned() {
            self.cancel_folder_play_all();
            self.queue.set(list, pos);
            self.open_request(req);
        }
    }

    /// Play next or Add to queue. With nothing playing, either plays it:
    /// Up next is on the control bar, so a queue started otherwise would
    /// go unseen.
    fn queue_video(&mut self, req: OpenRequest, next: bool) {
        let title = ui::widgets::display_title(&req.shown_title());
        let Some(playing) = self.playback.as_ref().map(|p| p.request.clone()) else {
            self.queue.set(vec![req.clone()], 0);
            self.open_request(req);
            return;
        };
        self.queue.add(req, &playing, next);
        self.ui.toast(if next {
            tr!("toast-plays-next", title = title.as_str())
        } else {
            tr!("toast-added-up-next", title = title.as_str())
        });
    }

    /// Adds videos to playlist `id`, or to a new one called `name`. Videos
    /// not in the library yet get a row, as opening them does.
    fn add_to_playlist(&mut self, id: Option<PlaylistId>, name: &str, reqs: &[OpenRequest]) {
        let lib = &self.services.library;
        let media: Vec<_> = reqs.iter().filter_map(|r| media_of(lib, r)).collect();
        let result = match id {
            Some(id) => Ok(id),
            None => lib.create_playlist(name),
        }
        .and_then(|id| lib.add_to_playlist(id, &media).map(|_| id));
        match result {
            Ok(id) => {
                let name = lib
                    .playlist(id)
                    .ok()
                    .flatten()
                    .map(|p| p.name)
                    .unwrap_or_default();
                self.ui.toast(match media.len() {
                    0 => tr!("toast-playlist-made", name = name.as_str()),
                    n => tr!("toast-playlist-added", count = n, name = name.as_str()),
                });
                self.ui.picking = None;
                self.ui.playlist_name.clear();
                self.ui.invalidate();
            }
            Err(e) => self
                .ui
                .toast(tr!("error-add-to-playlist", error = e.to_string())),
        }
    }

    fn toggle_pause(&self) {
        if let Some(p) = self.player() {
            if p.state() == PlayerState::Ended {
                p.seek(0.0, false);
                p.play();
            } else {
                p.toggle_pause();
            }
        }
    }

    /// Plays the video that ended again from the start, as Loop video does;
    /// it counts as watched to the end first.
    pub(super) fn play_again(&mut self) {
        let req = {
            let Some(p) = &mut self.playback else {
                return;
            };
            p.save_progress(&self.services.library, true);
            if p.player.can_seek() {
                p.player.seek(0.0, false);
                p.player.play();
                return;
            }
            // A server that can't start transcoding at a time is asked
            // again from the beginning.
            OpenRequest {
                start_at: Some(0.0),
                ..p.request.clone()
            }
        };
        self.open_request(req);
    }

    fn check_delete(&mut self, source_id: Option<String>, location: String) {
        let opener = self.services.opener.clone();
        self.jobs.spawn("delete-check", move || {
            let allowed = match opener.ask_delete_allowed_in(source_id.as_deref(), &location) {
                Ok(v) => Some(v),
                Err(e) => {
                    log::warn!("checking delete permission for {location}: {e}");
                    None
                }
            };
            Job::DeleteCheck {
                source_id,
                location,
                allowed,
            }
        });
    }

    fn delete_file(&mut self, target: ui::DeleteTarget) {
        if self.ui.deleting.is_some() {
            return;
        }
        self.ui.deleting = Some(target.location.clone());
        let keys = self.deleted_location_keys(target.source_id.as_deref(), &target.location);
        let wait_playback = self
            .playback
            .as_ref()
            .is_some_and(|p| keys.contains(&p.request.location));
        if wait_playback {
            self.close_playback();
        }
        let opener = self.services.opener.clone();
        self.jobs.spawn("delete-file", move || {
            if wait_playback {
                let _ = playback::wait_closed(Duration::from_secs(5));
            }
            let result = opener.delete_in(target.source_id.as_deref(), &target.location);
            Job::Deleted {
                target,
                playing: wait_playback,
                result,
            }
        });
    }

    /// Closes `p`, and shows on its row in the folder listed, which isn't
    /// listed again, how far it got, as its server or the watch history
    /// now has it: neither keeps a play with the history off or paused and
    /// no server, and a video once watched stays watched.
    pub(super) fn close_video(&mut self, p: Playback) {
        let location = p.request.location.clone();
        let kept = p.reports_watching() || p.kept_in_history();
        let (at, length) = (p.player.position(), p.player.duration());
        let ended = p.player.state() == PlayerState::Ended;
        p.close(&self.services.library);
        let Some(e) = self
            .ui
            .folder_mut()
            .filter(|_| kept)
            .and_then(|b| b.entries.iter_mut().find(|e| e.location == location))
        else {
            return;
        };
        if ended || (length > 0.0 && at >= length * fp_library::WATCHED_FRACTION) {
            e.progress = Some(0.0);
            e.played = true;
        } else if length > 0.0 {
            e.progress = Some((at / length).clamp(0.0, 1.0) as f32);
        }
        self.panels[MAIN].request_repaint();
    }

    /// Closes the video, and drops one still opening.
    pub(super) fn close_playback(&mut self) {
        self.cancel_folder_play_all();
        self.close_subtitle_search();
        self.reopen_tracks = false;
        if let Some(p) = self.playback.take() {
            self.close_video(p);
        }
        if self.ui.opening.take().is_some() {
            self.open_seq += 1;
            self.cast.stop_opening();
        }
        if let Some(h) = self.services.haptics() {
            h.clear();
        }
        self.show_browser = true;
        self.ui_visible = true;
        self.ui.invalidate();
        self.refresh_source();
    }

    /// Changes the open video's view adjustments (saved later with the
    /// rest of them).
    fn edit_view(&mut self, edit: impl FnOnce(&mut Playback, &Settings)) {
        if let Some(p) = &mut self.playback {
            edit(p, &self.settings);
            p.settings_dirty = true;
        }
    }

    /// Sets the preset after the one the playing video matches, and names it.
    pub(super) fn next_preset(&mut self) {
        let Some(p) = &self.playback else { return };
        let next = self
            .settings
            .next_preset(p.matching_preset(&self.settings.presets));
        match next.and_then(|i| self.apply_preset(i)) {
            Some(name) => self.ui.toast(tr!("toast-preset", name = name)),
            None => self.ui.toast(tr!("toast-no-presets")),
        }
    }

    /// Gives the playing video preset `i`, and its name: the adjustments, a
    /// changed chroma key saved at once as the Passthrough tab saves it,
    /// then the format, last since a format change can open the video again.
    fn apply_preset(&mut self, i: usize) -> Option<String> {
        let preset = self.settings.presets.get(i)?.clone();
        let p = self.playback.as_mut()?;
        let flat = preset.format.unwrap_or(p.format).projection == Projection::Flat;
        let key = |s: &fp_core::view::ViewSettings| (s.key(), s.key_own, s.mask_second);
        let before = key(&p.settings);
        p.settings = preset.view_for(&p.settings, flat);
        p.settings_dirty = true;
        if key(&p.settings) != before {
            p.key_changed();
            if p.settings.own_key() {
                p.colour_picked();
            }
        }
        if let Some(f) = preset.format
            && p.picked_format() != Some(f)
        {
            self.apply(Action::SetFormat(Some(f)));
        }
        Some(preset.name)
    }

    /// Moves the playing audio or the subtitles showing by `step`
    /// milliseconds, or back to where they were without one, and keeps that
    /// with the video.
    fn adjust_timing(&mut self, kind: TrackKind, step: Option<i32>) {
        let Some(p) = &mut self.playback else { return };
        let delay_ms = step.map_or(0, |step| {
            (p.delay_ms(kind) + step).clamp(p.earliest_delay_ms(kind), MAX_DELAY_MS)
        });
        match p.timing(kind) {
            Timing::Kept(track) => {
                p.picked.set_delay_ms(track, delay_ms);
                p.save_tracks(&self.services.library);
            }
            Timing::Download => {
                let (Some(media), Some(id)) = (
                    p.record_id,
                    p.active_managed_subtitle().map(|s| s.id.clone()),
                ) else {
                    return;
                };
                match self
                    .services
                    .library
                    .set_subtitle_delay(media, &id, delay_ms)
                {
                    Ok(true) => {
                        if let Some(s) = p.managed_subtitles.iter_mut().find(|s| s.id == id) {
                            s.delay_ms = delay_ms;
                        }
                    }
                    Ok(false) | Err(_) => {
                        self.ui.toast(tr!("subtitle-error-storage"));
                        return;
                    }
                }
            }
            Timing::InPicture | Timing::Nothing => return,
        }
        p.apply_timing();
    }

    fn add_bookmark(&mut self) {
        let Some(p) = &mut self.playback else { return };
        match p.add_bookmark(&self.services.library) {
            Ok(true) => self.ui.toast(tr!("toast-bookmark-added")),
            Ok(false) => self.ui.toast(tr!("toast-bookmark-exists")),
            Err(e) => self.not_saved(
                "the bookmark",
                |e| tr!("error-save-bookmark", error = e),
                &e,
            ),
        }
    }

    fn remove_bookmark(&mut self, index: usize) {
        let Some(p) = &mut self.playback else { return };
        if let Err(e) = p.remove_bookmark(index, &self.services.library) {
            log::warn!("removing a bookmark: {e}");
            self.ui
                .toast(tr!("error-remove-bookmark", error = e.to_string()));
        }
        self.ui.invalidate();
    }

    fn clear_history(&mut self) {
        match self.services.library.clear_history() {
            Ok(()) => self.ui.toast(tr!("toast-history-cleared")),
            Err(e) => self
                .ui
                .toast(tr!("error-clear-history", error = e.to_string())),
        }
        self.ui.invalidate();
        // The frames where videos were left off go.
        self.services.wake_worker();
    }

    fn save_rating(&mut self, id: fp_library::MediaId, rating: u8) {
        if let Some(p) = self.playback.as_mut().filter(|p| p.record_id == Some(id)) {
            p.rating = rating;
        }
        let r = self.services.library.set_rating(id, rating);
        self.library_changed("the rating", |e| tr!("error-save-rating", error = e), r);
    }

    /// After a change to the library: re-query what shows it, and say so
    /// if it could not be saved.
    /// `failed` says so with the error, `what` in the log.
    fn library_changed(
        &mut self,
        what: &str,
        failed: fn(&str) -> String,
        r: fp_library::Result<()>,
    ) {
        if let Err(e) = r {
            self.not_saved(what, failed, &e);
        }
        self.ui.invalidate();
    }

    /// Tells the user a change to the library could not be saved.
    fn not_saved(&mut self, what: &str, failed: fn(&str) -> String, e: &fp_library::Error) {
        log::warn!("saving {what}: {e}");
        self.ui.toast(failed(&e.to_string()));
    }
}

/// The library's video for `req`, given a row from its entry when it has
/// none yet, as opening it does.
pub(super) fn media_of(lib: &Library, req: &OpenRequest) -> Option<fp_library::MediaId> {
    let source_id = req.bound_source_id().ok()?;
    let location = fp_core::volume::stable(&req.location).into_owned();
    if let Ok(Some(r)) = lib.get_by_location(&location) {
        return Some(r.id);
    }
    let mut e = req.entry.clone().unwrap_or_else(|| {
        fp_core::Entry::new(req.shown_title(), &location, fp_core::EntryKind::Video)
    });
    e.location = location;
    lib.upsert_entry(source_id.as_deref().unwrap_or(""), &e)
        .inspect_err(|err| log::warn!("adding {} to the library: {err}", e.location))
        .ok()
        .map(|o| o.id)
}
