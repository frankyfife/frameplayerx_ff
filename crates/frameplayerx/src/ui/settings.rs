//! Settings screen: categories on the left, each a page of grouped rows.
//! Edits [`crate::settings::Settings`] in place; the app notices changes,
//! saves them and applies them to the subsystems.

use super::keyboard::latin_field;
use super::keyboard_layouts::Layout;
use super::theme::{self, Weight};
use super::widgets::{self, Kind, ListArea, Tip};
use super::{Action, SettingsTab, UiState, View, icons};
use crate::audio_outputs::AudioOutput;
use crate::settings::{AUTOMATIC, HapticDeviceConfig, SCREEN_HEIGHT_MAX, SoundSettings};
use egui::{Align2, Color32, RichText, Sense, Vec2};

/// Each page's icon and name. The Frame controller, which the icon font
/// lacks, is `None`.
fn tabs() -> [(SettingsTab, Option<&'static str>, &'static str); 12] {
    [
        (
            SettingsTab::General,
            Some(icons::GEAR_SIX),
            tr!("settings-general"),
        ),
        (
            SettingsTab::Playback,
            Some(icons::PLAY_CIRCLE),
            tr!("settings-playback"),
        ),
        (
            SettingsTab::VideoPosition,
            Some(icons::FRAME_CORNERS),
            tr!("settings-video-position"),
        ),
        (
            SettingsTab::Picture,
            Some(icons::SUN),
            tr!("settings-picture"),
        ),
        (
            SettingsTab::Sound,
            Some(icons::SPEAKER_HIGH),
            tr!("settings-sound"),
        ),
        (
            SettingsTab::Passthrough,
            Some(icons::EYEGLASSES),
            tr!("settings-passthrough"),
        ),
        (SettingsTab::Controller, None, tr!("settings-controller")),
        (
            SettingsTab::BluetoothUsb,
            Some(icons::KEYBOARD),
            tr!("settings-bluetooth-usb"),
        ),
        (
            SettingsTab::Haptics,
            Some(icons::VIBRATE),
            tr!("settings-haptics"),
        ),
        (
            SettingsTab::Remote,
            Some(icons::DEVICE_MOBILE),
            tr!("settings-remote"),
        ),
        (
            SettingsTab::Updates,
            Some(icons::CLOUD_ARROW_DOWN),
            tr!("settings-updates"),
        ),
        (SettingsTab::About, Some(icons::INFO), tr!("settings-about")),
    ]
}

pub fn settings(ui: &mut egui::Ui, v: &mut View) {
    let haptics_on = v.settings.haptics_enabled;
    // Haptics is listed only once turned on, in General.
    if v.state.settings_tab == SettingsTab::Haptics && !haptics_on {
        v.state.settings_tab = SettingsTab::General;
    }
    ui.add_space(12.0);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 28.0;
        ui.vertical(|ui| {
            ui.set_width(240.0);
            // At a large interface size the tabs outgrow the panel.
            egui::ScrollArea::vertical()
                .id_salt("settings-tabs")
                .show_list(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for (t, icon, label) in tabs() {
                        if t == SettingsTab::Haptics && !haptics_on {
                            continue;
                        }
                        if side_tab(ui, icon, label, v.state.settings_tab == t).clicked() {
                            v.state.settings_tab = t;
                            v.state.remap_open = None;
                            v.state.km_listening = None;
                        }
                    }
                });
        });
        ui.vertical(|ui| {
            let tab = v.state.settings_tab;
            egui::ScrollArea::vertical()
                .id_salt(("settings", tab))
                .show_list(ui, |ui| {
                    ui.set_width(ui.available_width() - 8.0);
                    ui.spacing_mut().item_spacing.y = 10.0;
                    let title = tabs()
                        .iter()
                        .find(|t| t.0 == v.state.settings_tab)
                        .map(|t| t.2)
                        .unwrap_or("");
                    ui.label(
                        RichText::new(title)
                            .font(theme::font(Weight::Bold, 30.0))
                            .color(theme::TEXT),
                    );
                    match v.state.settings_tab {
                        SettingsTab::General => general(ui, v),
                        SettingsTab::Playback => playback(ui, v),
                        SettingsTab::VideoPosition => video_position(ui, v),
                        SettingsTab::Picture => picture(ui, v),
                        SettingsTab::Sound => sound(ui, v),
                        SettingsTab::Passthrough => passthrough(ui, v),
                        SettingsTab::Controller => controller(ui, v),
                        SettingsTab::BluetoothUsb => super::km_settings::keyboard_mouse(ui, v),
                        SettingsTab::Haptics => haptics(ui, v),
                        SettingsTab::Remote => remote(ui, v),
                        SettingsTab::Updates => updates(ui, v),
                        SettingsTab::About => about(ui, v),
                    }
                    ui.add_space(24.0);
                });
        });
    });
}

/// A category in the sidebar: icon and label, filled when selected.
fn side_tab(ui: &mut egui::Ui, icon: Option<&str>, label: &str, selected: bool) -> egui::Response {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 50.0), Sense::click());
    if ui.is_rect_visible(rect) {
        let t = ui
            .ctx()
            .animate_bool_with_time(resp.id, resp.hovered(), 0.12);
        let s = ui
            .ctx()
            .animate_bool_with_time(resp.id.with("sel"), selected, 0.12);
        let mut rect = rect;
        if selected || t > 0.01 {
            // The chosen category is a raised key; others rise under the
            // pointer.
            let (face, _) = widgets::key_face(ui, &resp, 12.0, false);
            rect = face;
        }
        let p = ui.painter();
        if s > 0.0 {
            let bar = egui::Rect::from_min_size(
                rect.left_center() - Vec2::new(0.0, 11.0 * s),
                Vec2::new(3.0, 22.0 * s),
            );
            p.rect_filled(bar, egui::CornerRadius::same(2), theme::ACCENT);
        }
        let fg = theme::TEXT_2
            .lerp_to_gamma(theme::TEXT, t)
            .lerp_to_gamma(Color32::WHITE, s);
        let at = rect.left_center() + Vec2::new(30.0, 0.0);
        let color = fg.lerp_to_gamma(theme::ACCENT_HOVER, s);
        match icon {
            Some(icon) => {
                p.text(at, Align2::CENTER_CENTER, icon, theme::icon(22.0), color);
            }
            None => widgets::controller_mark(p, at, 24.0, color),
        }
        // A long name in another language: smaller, then cut short.
        let room = rect.width() - 62.0;
        let mut size: f32 = 17.0;
        while size > 14.0
            && p.layout_no_wrap(label.to_string(), theme::font(Weight::SemiBold, size), fg)
                .size()
                .x
                > room
        {
            size -= 1.0;
        }
        let g = widgets::one_line(
            p,
            label.to_string(),
            theme::font(Weight::SemiBold, size),
            fg,
            room,
        );
        p.galley(
            rect.left_center() + Vec2::new(54.0, -g.size().y / 2.0),
            g,
            fg,
        );
    }
    resp
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(12.0);
    widgets::section_label(ui, text);
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(theme::font(Weight::Regular, 15.0))
            .color(theme::TEXT_3),
    );
}

fn controller(ui: &mut egui::Ui, v: &mut View) {
    use crate::bindings::Bindings;
    use crate::settings::{DEFAULT_HANDS_FREE_HOLD_SECS, HANDS_FREE_HOLD_SECS};
    super::controller_map::controller_map(ui, v);
    heading(ui, tr!("settings-controls-fixed"));
    widgets::rows(ui, |r| {
        for (k, d) in [
            (tr!("settings-trigger"), tr!("settings-trigger-desc")),
            (tr!("settings-grip-panel"), tr!("settings-grip-panel-desc")),
            (
                tr!("settings-grip-corner"),
                tr!("settings-grip-corner-desc"),
            ),
            (
                tr!("settings-grip-trigger"),
                tr!("settings-grip-trigger-desc"),
            ),
            (
                tr!("settings-holding-stick"),
                tr!("settings-holding-stick-desc"),
            ),
            (tr!("settings-both-grips"), tr!("settings-both-grips-desc")),
            (
                tr!("settings-pointing-menu"),
                tr!("settings-pointing-menu-desc"),
            ),
            (
                tr!("settings-pointing-slider"),
                tr!("settings-pointing-slider-desc"),
            ),
        ] {
            r.info(k, d);
        }
    });
    ui.add_space(6.0);
    let defaults = Bindings::default();
    ui.add_enabled_ui(v.settings.controls != defaults, |ui| {
        if widgets::button(
            ui,
            Some(icons::ARROW_COUNTER_CLOCKWISE),
            tr!("settings-reset-controls"),
            Kind::Secondary,
        )
        .clicked()
        {
            v.settings.controls = defaults;
            v.state.remap_open = None;
        }
    });
    heading(ui, tr!("settings-hands-free"));
    note(ui, tr!("settings-hands-free-note"));
    ui.add_space(6.0);
    widgets::rows(ui, |r| {
        r.slider(
            tr!("settings-hands-free-hold"),
            Some(tr!("settings-hands-free-hold-desc")),
            &mut v.settings.hands_free_hold_secs,
            HANDS_FREE_HOLD_SECS,
            DEFAULT_HANDS_FREE_HOLD_SECS,
            " s",
            2,
        );
    });
}

/// The language picked, or the one Automatic comes to, named in itself.
fn language_shown(picked: &Option<String>, automatic: &str) -> String {
    let name = |code: &str| {
        crate::i18n::LANGUAGES
            .iter()
            .find(|l| l.0 == code)
            .map_or("English", |l| l.1)
    };
    match picked {
        Some(code) => name(code).to_string(),
        None => tr!("settings-language-automatic", language = name(automatic)),
    }
}

/// A row that says what is picked and opens the `choices`, each an ID and a
/// name, after `none`, which picks nothing, and with `notes` under them.
#[allow(clippy::too_many_arguments)]
fn choice_row(
    r: &mut widgets::Rows<'_>,
    label: &str,
    shown: &str,
    open: &mut bool,
    picked: &mut Option<String>,
    none: &str,
    choices: &[(&str, impl AsRef<str>)],
    notes: &[&str],
) {
    r.row(label, Some(shown), |ui| {
        let label = if *open {
            tr!("common-done")
        } else {
            tr!("common-change")
        };
        if widgets::button(ui, None, label, Kind::Secondary).clicked() {
            *open = !*open;
        }
    });
    if !*open {
        return;
    }
    r.content(|ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            if widgets::chip(ui, none, picked.is_none()).clicked() {
                *picked = None;
            }
            for (id, name) in choices {
                let on = picked.as_deref() == Some(*id);
                if widgets::chip(ui, name.as_ref(), on).clicked() {
                    *picked = Some(id.to_string());
                }
            }
        });
        for text in notes {
            note(ui, text);
        }
    });
}

/// App-wide switches, the display, thumbnails, then the switches for
/// finding a problem.
fn general(ui: &mut egui::Ui, v: &mut View) {
    let s = &mut *v.settings;
    ui.add_space(12.0);
    widgets::rows(ui, |r| {
        let shown = language_shown(&s.language, crate::i18n::automatic());
        choice_row(
            r,
            tr!("settings-language"),
            &shown,
            &mut v.state.interface_languages_open,
            &mut s.language,
            tr!("settings-language-automatic-chip"),
            &crate::i18n::LANGUAGES,
            &[tr!("settings-language-desc")],
        );
        let usable: Vec<_> = crate::i18n::LANGUAGES
            .into_iter()
            .filter(|l| v.state.keyboard.preview || Layout::named(l.0).usable())
            .collect();
        let shown = language_shown(&s.keyboard, &s.interface_language());
        choice_row(
            r,
            tr!("settings-keyboard"),
            &shown,
            &mut v.state.keyboards_open,
            &mut s.keyboard,
            tr!("settings-language-automatic-chip"),
            &usable,
            &[tr!("settings-keyboard-desc")],
        );
        r.slider(
            tr!("settings-interface-size"),
            Some(tr!("settings-interface-size-desc")),
            &mut s.ui_scale,
            crate::settings::UI_SCALES,
            1.0,
            "×",
            2,
        );
        r.switch(
            tr!("settings-clock-24-hour"),
            Some(tr!("settings-clock-24-hour-desc")),
            &mut s.clock_24_hour,
        );
        // Panels that trail the head can't be pointed at with it.
        let head_points = s.head_points();
        let desc = if head_points {
            tr!("settings-follow-head")
        } else {
            tr!("settings-follow-desc")
        };
        r.row(tr!("settings-follow"), Some(desc), |ui| {
            ui.add_enabled_ui(!head_points, |ui| widgets::switch(ui, &mut s.follow));
        });
        r.switch(
            tr!("settings-haptic-devices"),
            Some(tr!("settings-haptic-devices-desc")),
            &mut s.haptics_enabled,
        );
    });
    watch_history(ui, s, v.state, v.services, v.actions);
    display(ui, &mut s.display);
    heading(ui, tr!("settings-thumbnails"));
    widgets::rows(ui, |r| {
        r.switch(
            tr!("settings-make-thumbnails"),
            Some(tr!("settings-make-thumbnails-desc")),
            &mut s.make_thumbnails,
        );
        r.switch(
            tr!("settings-resume-frames"),
            Some(tr!("settings-resume-frames-desc")),
            &mut s.resume_frames,
        );
        // The sizes under the text, so they fit at any interface size.
        r.row_with(
            tr!("settings-image-cache"),
            Some(tr!("settings-image-cache-desc")),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for mb in crate::settings::IMAGE_CACHE_SIZES {
                        let label = if mb >= 1000 {
                            {
                                let gb = mb / 1000;
                                tr!("size-gb", n = gb)
                            }
                        } else {
                            tr!("size-mb", n = mb)
                        };
                        if widgets::chip(ui, &label, s.image_cache_mb == mb).clicked() {
                            s.image_cache_mb = mb;
                        }
                    }
                });
            },
            |ui| {
                if widgets::button(ui, Some(icons::TRASH), tr!("common-clear"), Kind::Secondary)
                    .clicked()
                {
                    v.actions.push(Action::ClearImageCache);
                }
            },
        );
    });
    download_to(ui, s);
    heading(ui, tr!("settings-diagnostics"));
    widgets::rows(ui, |r| {
        r.switch(
            tr!("settings-hardware-decoding"),
            Some(tr!("settings-hardware-decoding-desc")),
            &mut s.hardware_decoding,
        );
        // Only the Frame's decoder is short of room.
        if !fp_core::on_a_pc() {
            r.switch(
                tr!("settings-free-decoder"),
                Some(tr!("settings-free-decoder-desc")),
                &mut s.free_decoder,
            );
        }
        r.switch(
            tr!("settings-perf-overlay"),
            Some(tr!("settings-perf-panel-desc")),
            &mut s.perf_overlay,
        );
    });
}

/// Where new downloads go: the headset or a card inserted, each with the
/// room it has; a card chosen that is out stays offered until another is.
fn download_to(ui: &mut egui::Ui, s: &mut crate::settings::Settings) {
    let room = |card: Option<&fp_sources::CardRef>| {
        crate::downloads::room_at(&crate::downloads::root_location(card)).map(super::fmt_size)
    };
    let cards: Vec<fp_sources::CardRef> = fp_core::volume::mounted()
        .into_iter()
        .filter_map(|v| {
            Some(fp_sources::CardRef {
                label: v.name(),
                id: v.id?,
            })
        })
        .collect();
    heading(ui, tr!("downloads"));
    widgets::rows(ui, |r| {
        r.row_with(
            tr!("settings-download-to"),
            Some(tr!("settings-download-to-desc")),
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    let headset = match room(None) {
                        Some(size) => tr!("settings-download-headset", size = size),
                        None => tr!("downloads-on-headset").to_string(),
                    };
                    if widgets::chip(ui, &headset, s.download_to.is_none()).clicked() {
                        s.download_to = None;
                    }
                    for card in &cards {
                        let label = match room(Some(card)) {
                            Some(size) => tr!(
                                "settings-download-card",
                                card = card.label.as_str(),
                                size = size
                            ),
                            None => card.label.clone(),
                        };
                        let on = s.download_to.as_ref().is_some_and(|c| c.id == card.id);
                        if widgets::chip(ui, &label, on).clicked() {
                            s.download_to = Some(card.clone());
                        }
                    }
                    if let Some(chosen) = &s.download_to
                        && !cards.iter().any(|c| c.id == chosen.id)
                    {
                        let label = tr!("settings-download-card-out", card = chosen.label.as_str());
                        widgets::chip(ui, &label, true);
                    }
                });
            },
            |_| {},
        );
    });
}

/// The switch that keeps a watch history. Turned off while the history holds
/// something, locked sources' included, it first warns that all of it will
/// be deleted, with a button to go ahead and one to keep it. Off, a media
/// server can open Home instead.
fn watch_history(
    ui: &mut egui::Ui,
    s: &mut crate::settings::Settings,
    state: &mut UiState,
    services: &crate::services::Services,
    actions: &mut Vec<Action>,
) {
    heading(ui, tr!("nav-history"));
    let mut on = s.watch_history && !state.history_off_asked;
    widgets::rows(ui, |r| {
        if r.switch(tr!("history-keep"), Some(tr!("history-keep-desc")), &mut on) {
            if on {
                s.watch_history = true;
                state.history_off_asked = false;
            } else if services.library.has_history().unwrap_or(true) {
                state.history_off_asked = true;
            } else {
                actions.push(Action::TurnOffHistory);
            }
        }
        if !s.watch_history {
            server_on_home(r, s, state, services);
        }
        if !state.history_off_asked {
            return;
        }
        r.content(|ui| {
            ui.label(
                RichText::new(tr!("history-off-warning"))
                    .font(theme::font(Weight::Regular, 16.0))
                    .color(theme::TEXT),
            );
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                if widgets::button(
                    ui,
                    Some(icons::TRASH),
                    tr!("history-off-confirm"),
                    Kind::Danger,
                )
                .clicked()
                {
                    actions.push(Action::TurnOffHistory);
                    state.history_off_asked = false;
                }
                if widgets::button(ui, None, tr!("common-cancel"), Kind::Secondary).clicked() {
                    state.history_off_asked = false;
                }
            });
            ui.add_space(4.0);
        });
    });
}

/// The media server whose rows open Home, of those not locked.
fn server_on_home(
    r: &mut widgets::Rows,
    s: &mut crate::settings::Settings,
    state: &UiState,
    services: &crate::services::Services,
) {
    use fp_sources::SourceKind::{MediaBrowser, Plex};
    let servers: Vec<_> = services
        .source_configs
        .iter()
        .filter(|c| matches!(c.kind(), MediaBrowser | Plex))
        .filter(|c| !crate::pin::locked(&s.source_pins, &state.unlocked_sources, c.id()))
        .collect();
    if servers.is_empty() {
        return;
    }
    r.row_with(
        tr!("home-server"),
        Some(tr!("home-server-desc")),
        |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                if widgets::chip(ui, tr!("home-server-none"), s.home_server.is_none()).clicked() {
                    s.home_server = None;
                }
                for c in servers {
                    let on = s.home_server.as_deref() == Some(c.id());
                    if widgets::chip(ui, c.name(), on).clicked() {
                        s.home_server = Some(c.id().to_string());
                    }
                }
            });
        },
        |_| {},
    );
}

/// Refresh rate, render resolution, foveated rendering and anti-shimmer. A
/// row's chips go right to left, so the first choice is added last.
fn display(ui: &mut egui::Ui, d: &mut fp_core::display::Display) {
    use fp_core::display::{EYE_RESOLUTIONS, Foveation, REFRESH_RATES};
    heading(ui, tr!("settings-display"));
    widgets::rows(ui, |r| {
        // A PC streams at the rate set in SteamVR.
        if !fp_core::on_a_pc() {
            r.row(
                tr!("settings-refresh-rate"),
                Some(tr!("settings-refresh-rate-desc")),
                |ui| {
                    for hz in REFRESH_RATES.into_iter().rev() {
                        if widgets::chip(ui, &format!("{hz} Hz"), d.refresh_rate == hz).clicked() {
                            d.refresh_rate = hz;
                        }
                    }
                },
            );
        }
        r.row(
            tr!("settings-render-resolution"),
            Some(tr!("settings-render-resolution-desc")),
            |ui| {
                for px in EYE_RESOLUTIONS.into_iter().rev() {
                    if widgets::chip(ui, &px.to_string(), d.eye_resolution == px).clicked() {
                        d.eye_resolution = px;
                    }
                }
            },
        );
        r.row(
            tr!("settings-foveation"),
            Some(tr!("settings-foveation-desc")),
            |ui| {
                for level in Foveation::ALL.into_iter().rev() {
                    let label = match level {
                        Foveation::Off => tr!("foveation-off"),
                        Foveation::Low => tr!("foveation-low"),
                        Foveation::High => tr!("foveation-high"),
                    };
                    if widgets::chip(ui, label, d.foveation == level).clicked() {
                        d.foveation = level;
                    }
                }
            },
        );
        r.switch(
            tr!("settings-anti-shimmer"),
            Some(tr!("settings-anti-shimmer-desc")),
            &mut d.anti_shimmer,
        );
    });
}

fn playback(ui: &mut egui::Ui, v: &mut View) {
    let s = &mut *v.settings;
    ui.add_space(12.0);
    widgets::rows(ui, |r| {
        r.switch(
            tr!("settings-resume"),
            Some(tr!("settings-resume-desc")),
            &mut s.resume,
        );
        let mut step = s.seek_step as f32;
        if r.slider(
            tr!("settings-seek-step"),
            Some(tr!("settings-seek-step-hold-desc")),
            &mut step,
            5.0..=60.0,
            10.0,
            " s",
            0,
        ) {
            s.seek_step = step.round() as f64;
        }
        r.slider(
            tr!("settings-auto-hide"),
            Some(tr!("settings-auto-hide-desc")),
            &mut s.auto_hide_secs,
            2.0..=15.0,
            4.0,
            " s",
            0,
        );
        r.switch(
            tr!("settings-seek-previews"),
            Some(tr!("settings-seek-previews-live-desc")),
            &mut s.seek_previews,
        );
        r.switch(
            tr!("settings-skip-intros"),
            Some(tr!("settings-skip-intros-desc")),
            &mut s.skip_intros,
        );
    });
    heading(ui, tr!("settings-default-format"));
    note(ui, tr!("settings-default-format-desc"));
    ui.add_space(6.0);
    if let Some(f) = super::player::format_list(ui, &s.default_format, false, s.fisheye_start) {
        s.default_format = f;
    }
    heading(ui, tr!("settings-fisheye-presets"));
    note(ui, tr!("settings-fisheye-presets-desc"));
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        let mut remove = None;
        for (i, angle) in s.fisheye_presets.iter().enumerate() {
            if widgets::chip(ui, &format!("{angle}°  {}", icons::X), false).clicked() {
                remove = Some(i);
            }
        }
        if let Some(i) = remove {
            s.remove_fisheye_preset(i);
        }
        if s.fisheye_presets_changed()
            && widgets::button_sized(ui, None, tr!("adjust-reset"), Kind::Ghost, 40.0).clicked()
        {
            s.reset_fisheye_presets();
        }
    });
    if !s.fisheye_presets.is_empty() {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
            ui.label(RichText::new(tr!("settings-fisheye-start")).color(theme::TEXT_2));
            for &angle in &s.fisheye_presets {
                if widgets::chip(ui, &format!("{angle}°"), s.fisheye_start == angle).clicked() {
                    s.fisheye_start = angle;
                }
            }
        });
    }
}

/// Where videos start: the defaults for a video with no adjustments saved.
fn video_position(ui: &mut egui::Ui, v: &mut View) {
    note(ui, tr!("settings-video-position-desc"));
    // Here too, so the browse panel can be put back without a video open.
    let moved = super::player::placement_moved(v.settings, v.playback.as_deref());
    widgets::rows(ui, |r| {
        super::player::placement_row(r, tr!("settings-placement-desc"), moved, v.actions);
    });
    let d = &mut v.settings.default_view;
    heading(ui, tr!("settings-flat-videos"));
    widgets::rows(ui, |r| {
        r.slider(
            tr!("settings-screen-distance"),
            None,
            &mut d.screen_distance,
            1.0..=20.0,
            4.0,
            " m",
            1,
        );
        r.slider(
            tr!("settings-screen-width"),
            Some(tr!("settings-screen-width-desc")),
            &mut d.screen_width,
            crate::settings::SCREEN_WIDTH,
            6.0,
            " m",
            1,
        );
        r.slider(
            tr!("settings-screen-height"),
            Some(tr!("adjust-screen-height-desc")),
            &mut d.screen_height,
            -SCREEN_HEIGHT_MAX..=SCREEN_HEIGHT_MAX,
            0.0,
            " m",
            2,
        );
        r.slider(
            tr!("settings-screen-curvature"),
            None,
            &mut d.screen_curvature,
            0.0..=1.0,
            0.0,
            "",
            2,
        );
        r.switch(
            tr!("settings-crop-bars"),
            Some(tr!("settings-crop-bars-desc")),
            &mut v.settings.crop_bars,
        );
    });
    heading(ui, tr!("settings-vr-videos"));
    widgets::rows(ui, |r| {
        r.slider(
            tr!("adjust-zoom"),
            None,
            &mut d.zoom,
            0.5..=2.5,
            1.0,
            "×",
            2,
        );
        r.slider(
            tr!("settings-height"),
            Some(tr!("settings-height-desc")),
            &mut d.height,
            -1.0..=1.0,
            0.0,
            " m",
            2,
        );
        r.slider(
            tr!("adjust-forward"),
            Some(tr!("adjust-forward-desc")),
            &mut d.forward,
            -1.0..=1.0,
            0.0,
            " m",
            2,
        );
    });
    heading(ui, tr!("settings-background"));
    super::player::global_background(ui, v.settings);
    // Whatever the background here: a video can pick the aurora or a cinema
    // of its own.
    heading(ui, tr!("settings-dimming"));
    note(ui, tr!("settings-dimming-both-desc"));
    ui.add_space(6.0);
    super::player::house_lights(ui, &mut v.settings.house_lights);
}

/// How videos look until they are adjusted: the picture, and a 3D video's
/// depth and eye alignment.
fn picture(ui: &mut egui::Ui, v: &mut View) {
    let d = &mut v.settings.default_view;
    note(ui, tr!("settings-picture-desc"));
    heading(ui, tr!("settings-all-videos"));
    super::player::picture_tab(ui, d, false);
    heading(ui, tr!("adjust-vr"));
    super::player::vr_tab(ui, d, None, true);
}

fn sound(ui: &mut egui::Ui, v: &mut View) {
    let s = &mut *v.settings;
    heading(ui, tr!("settings-sound-heading"));
    if v.state.audio_outputs_open {
        v.state.audio_outputs.refresh();
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
    }
    widgets::rows(ui, |r| {
        r.slider(
            tr!("settings-volume"),
            None,
            &mut s.volume,
            0.0..=1.5,
            1.0,
            "",
            2,
        );
        super::player::sound_rows(r, &mut s.sound, SoundSettings::default().bass, true);
        audio_language(r, s, &mut v.state.audio_languages_open);
        audio_device(r, s, v.state, v.actions);
        let mut delay = s.audio_delay_ms as f32;
        if r.slider(
            tr!("settings-audio-timing"),
            Some(tr!("settings-audio-timing-desc")),
            &mut delay,
            -500.0..=500.0,
            0.0,
            " ms",
            0,
        ) {
            s.audio_delay_ms = delay.round() as i32;
        }
    });
    subtitles(ui, s, &mut v.state.languages_open);
    super::subtitle_search::settings(ui, v);
}

/// The language videos start their audio in.
fn audio_language(r: &mut widgets::Rows<'_>, s: &mut crate::settings::Settings, open: &mut bool) {
    let own = tr!("settings-audio-language-own");
    let automatic = tr!("settings-language-automatic-chip").to_string();
    let shown = match s.audio_language.as_deref() {
        None => own.to_string(),
        Some(AUTOMATIC) => automatic_shown(s),
        Some(code) => super::language_name(code).unwrap_or_default(),
    };
    let mut languages = vec![(AUTOMATIC, automatic)];
    languages.extend(track_languages(*open));
    choice_row(
        r,
        tr!("settings-audio-language"),
        &shown,
        open,
        &mut s.audio_language,
        own,
        &languages,
        &[
            tr!("settings-audio-language-desc"),
            tr!("settings-track-language-automatic-desc"),
        ],
    );
}

/// The output the sound plays through.
fn audio_device(
    r: &mut widgets::Rows<'_>,
    s: &crate::settings::Settings,
    state: &mut UiState,
    actions: &mut Vec<Action>,
) {
    let automatic = tr!("settings-language-automatic-chip");
    // An ALSA device typed when this was a text box stays until another is
    // picked.
    let typed = Some(&s.audio_device)
        .filter(|d| *d != "default")
        .map(|d| AudioOutput {
            name: d.clone(),
            description: d.clone(),
        });
    let mut now = s.audio_output.clone().or(typed);
    let found = state.audio_outputs.list();
    let mut outputs = found.clone().unwrap_or_default();
    let mut away = None;
    if let Some(now) = &mut now {
        match outputs.iter().find(|o| o.name == now.name) {
            // As it is called, and numbered, now.
            Some(o) => now.clone_from(o),
            None => {
                outputs.push(now.clone());
                away = found.filter(|_| s.audio_output.is_some()).map(|_| {
                    tr!(
                        "settings-audio-device-away",
                        device = now.description.as_str()
                    )
                });
            }
        }
    }
    let mut picked = now.as_ref().map(|o| o.name.clone());
    let choices: Vec<_> = outputs
        .iter()
        .map(|o| (o.name.as_str(), o.description.as_str()))
        .collect();
    let mut notes = vec![tr!("settings-audio-device-desc")];
    notes.extend(away.as_deref());
    choice_row(
        r,
        tr!("settings-audio-device"),
        now.as_ref().map_or(automatic, |o| &o.description),
        &mut state.audio_outputs_open,
        &mut picked,
        automatic,
        &choices,
        &notes,
    );
    if picked != now.map(|o| o.name) {
        let output = outputs
            .into_iter()
            .find(|o| Some(&o.name) == picked.as_ref());
        actions.push(Action::SetAudioOutput(output));
    }
}

/// Automatic for subtitles and audio, with the language it is.
fn automatic_shown(s: &crate::settings::Settings) -> String {
    let name = super::language_name(s.automatic_language()).unwrap_or_default();
    tr!("settings-language-automatic", language = name)
}

/// The languages a track can be in, named, for a row that is `open`.
fn track_languages(open: bool) -> impl Iterator<Item = (&'static str, String)> {
    fp_core::language::LANGUAGES
        .iter()
        .filter(move |_| open)
        .map(|(code, _, _)| (*code, super::language_name(code).unwrap_or_default()))
}

/// Which subtitles videos start with, in which language, and how far away,
/// how big and how high they show.
fn subtitles(ui: &mut egui::Ui, s: &mut crate::settings::Settings, languages_open: &mut bool) {
    use crate::settings::SubtitleMode;
    heading(ui, tr!("settings-subtitles"));
    note(
        ui,
        match s.subtitles {
            SubtitleMode::Off => tr!("settings-subtitles-off-desc"),
            SubtitleMode::Automatic => {
                tr!("settings-subtitles-automatic-desc")
            }
            SubtitleMode::Always => tr!("settings-subtitles-always-desc"),
        },
    );
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
        for (label, mode) in [
            (tr!("settings-subtitles-off"), SubtitleMode::Off),
            (tr!("settings-subtitles-automatic"), SubtitleMode::Automatic),
            (tr!("settings-subtitles-always"), SubtitleMode::Always),
        ] {
            if widgets::chip(ui, label, s.subtitles == mode).clicked() {
                s.subtitles = mode;
            }
        }
    });
    ui.add_space(6.0);
    widgets::rows(ui, |r| {
        if s.subtitles != SubtitleMode::Off {
            let shown = match s.subtitle_language.as_deref() {
                None => automatic_shown(s),
                Some(code) => super::language_name(code)
                    .unwrap_or_else(|| tr!("settings-language-not-set").to_string()),
            };
            let languages: Vec<_> = track_languages(*languages_open).collect();
            choice_row(
                r,
                tr!("settings-your-language"),
                &shown,
                languages_open,
                &mut s.subtitle_language,
                tr!("settings-language-automatic-chip"),
                &languages,
                &[tr!("settings-track-language-automatic-desc")],
            );
        }
        r.slider(
            tr!("settings-subtitle-depth"),
            Some(tr!("settings-subtitle-depth-desc")),
            &mut s.default_view.subtitle_distance,
            0.8..=10.0,
            2.5,
            " m",
            1,
        );
        let d = fp_core::view::ViewSettings::default();
        r.slider(
            tr!("settings-subtitle-size"),
            Some(tr!("settings-subtitle-size-desc")),
            &mut s.default_view.subtitle_size,
            0.5..=2.0,
            d.subtitle_size,
            "×",
            2,
        );
        r.slider(
            tr!("settings-subtitle-height"),
            Some(tr!("settings-subtitle-height-desc")),
            &mut s.default_view.subtitle_height,
            -40.0..=40.0,
            d.subtitle_height,
            "°",
            0,
        );
    });
    ui.add_space(14.0);
    widgets::section_label(ui, tr!("settings-subtitle-colour"));
    ui.add_space(6.0);
    let white = fp_core::view::SUBTITLE_COLOUR;
    let mut c = s.default_view.subtitle_colour.unwrap_or(white);
    super::player::subtitle_colour_choice(ui, &mut c, white, false);
    s.default_view.subtitle_colour = (c != white).then_some(c);
}

fn passthrough(ui: &mut egui::Ui, v: &mut View) {
    let available = v.passthrough_available;
    let s = &mut *v.settings;
    heading(ui, tr!("settings-your-room"));
    widgets::rows(ui, |r| {
        if available {
            r.switch(
                tr!("settings-show-room"),
                Some(tr!("settings-show-room-desc")),
                &mut s.passthrough,
            );
            super::player::dim_room(r, &mut s.room_dim);
        } else {
            r.row(
                tr!("settings-show-room"),
                Some(tr!("settings-show-room-unavailable")),
                |_| {},
            );
        }
    });
    ui.add_space(14.0);
    widgets::section_label(ui, tr!("settings-passthrough-videos"));
    ui.label(RichText::new(tr!("settings-passthrough-videos-desc")).color(theme::TEXT_2));
    ui.add_space(6.0);
    super::player::chroma_controls(ui, &mut s.default_view, available, false, true);
}

/// The kinds of haptic device, each with the hint its address field shows.
fn device_kinds() -> [(&'static str, &'static str); 3] {
    [
        ("Intiface Central", "ws://192.168.1.20:12345"),
        ("TCode (OSR2/SR6)", tr!("settings-device-hint-tcode")),
        ("The Handy", tr!("settings-device-hint-handy")),
    ]
}

fn haptics(ui: &mut egui::Ui, v: &mut View) {
    heading(ui, tr!("settings-devices"));
    let configs = v.settings.haptic_devices.clone();
    widgets::rows(ui, |r| {
        for (i, cfg) in configs.iter().enumerate() {
            let slot = v.services.haptic_device(cfg);
            let status = slot
                .and_then(|s| s.id)
                .and_then(|id| v.devices.iter().find(|d| d.id == id));
            let desc = match (status, slot) {
                (Some(d), _) if d.connected => {
                    let axes = format!("{:?}", d.axes);
                    tr!("settings-device-connected", axes = axes)
                }
                (Some(d), _) => d
                    .last_error
                    .clone()
                    .unwrap_or_else(|| tr!("settings-device-not-connected").into()),
                (None, Some(s)) => s
                    .error
                    .clone()
                    .unwrap_or_else(|| tr!("settings-device-not-connected").into()),
                (None, None) => tr!("settings-device-connecting").into(),
            };
            r.row(&cfg.label(), Some(desc.as_str()), |ui| {
                if widgets::icon_button(ui, icons::TRASH, 40.0, false)
                    .tip(tr!("settings-device-remove"))
                    .clicked()
                {
                    v.actions.push(Action::RemoveDevice(i));
                }
                let c = if status.is_some_and(|d| d.connected) {
                    theme::OK
                } else {
                    theme::TEXT_3
                };
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                ui.painter().circle_filled(dot.center(), 5.0, c);
            });
        }
        r.content(|ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for (i, (k, _)) in device_kinds().iter().enumerate() {
                    if widgets::chip(ui, k, v.state.new_device_kind == i).clicked() {
                        v.state.new_device_kind = i;
                    }
                }
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                const ADD_HEIGHT: f32 = 44.0;
                let hint = device_kinds()[v.state.new_device_kind.min(2)].1;
                let add = tr!("settings-add-device");
                let add_width = widgets::button_width_sized(ui, Some(icons::PLUS), add, ADD_HEIGHT);
                let margin = egui::Margin::symmetric(12, 9);
                let field_width = ui.available_width() - ui.spacing().item_spacing.x - add_width;
                let field = ui.add(
                    egui::TextEdit::singleline(&mut v.state.new_device)
                        .margin(margin)
                        .hint_text(hint)
                        .font(theme::font(Weight::Regular, 17.0))
                        .desired_width(field_width - margin.sum().x),
                );
                latin_field(&field);
                let text = v.state.new_device.trim().to_string();
                if ui
                    .add_enabled_ui(!text.is_empty(), |ui| {
                        widgets::button_sized(
                            ui,
                            Some(icons::PLUS),
                            add,
                            Kind::Secondary,
                            ADD_HEIGHT,
                        )
                    })
                    .inner
                    .clicked()
                {
                    let cfg = match v.state.new_device_kind {
                        0 => HapticDeviceConfig::Buttplug {
                            url: if text.contains("://") {
                                text
                            } else {
                                format!("ws://{text}")
                            },
                        },
                        1 => HapticDeviceConfig::Tcode { endpoint: text },
                        _ => HapticDeviceConfig::Handy { key: text },
                    };
                    v.actions.push(Action::AddDevice(cfg));
                    v.state.new_device.clear();
                }
            });
        });
    });
    if !configs.is_empty()
        && widgets::button(
            ui,
            Some(icons::ARROWS_CLOCKWISE),
            tr!("settings-reconnect-all"),
            Kind::Secondary,
        )
        .clicked()
    {
        v.actions.push(Action::ReconnectDevices);
    }
    heading(ui, tr!("settings-timing-range"));
    let h = &mut v.settings.haptics;
    widgets::rows(ui, |r| {
        let mut offset = h.offset_ms as f32;
        if r.slider(
            tr!("settings-timing-offset"),
            Some(tr!("settings-timing-offset-desc")),
            &mut offset,
            -500.0..=500.0,
            0.0,
            " ms",
            0,
        ) {
            h.offset_ms = offset.round() as i64;
        }
        r.slider(
            tr!("settings-speed-limit"),
            None,
            &mut h.speed_limit,
            0.0..=1000.0,
            fp_haptics::HapticsSettings::default().speed_limit,
            " u/s",
            0,
        );
        r.switch(
            tr!("settings-vibration"),
            Some(tr!("settings-vibration-desc")),
            &mut h.stroke_to_vibration,
        );
    });
    note(
        ui,
        &tr!(
            "settings-scripts-found",
            folder = fp_core::dirs::interactive_dir().display().to_string()
        ),
    );
}

fn remote(ui: &mut egui::Ui, v: &mut View) {
    let r = &mut v.settings.remote;
    heading(ui, tr!("settings-remotes"));
    widgets::rows(ui, |rows| {
        rows.switch(
            tr!("settings-web-remote"),
            Some(tr!("settings-web-remote-desc")),
            &mut r.web_enabled,
        );
        rows.switch(
            tr!("settings-cast"),
            Some(tr!("settings-cast-desc")),
            &mut r.cast_enabled,
        );
        rows.switch(
            tr!("settings-deovr-remote"),
            Some(tr!("settings-deovr-remote-desc")),
            &mut r.deovr_enabled,
        );
    });
    note(ui, tr!("settings-remotes-local"));
    if let Some(e) = &v.services.remote_error {
        ui.label(RichText::new(e).color(theme::ERROR));
    }
    let Some(hub) = &v.services.remote else {
        return;
    };
    if hub.cast_addr().is_some() {
        heading(ui, tr!("settings-cast-heading"));
        let devices = v.settings.cast_devices.len();
        let left = hub.discoverable_left();
        widgets::rows(ui, |rows| {
            let desc = match left {
                Some(left) => tr!(
                    "settings-cast-discoverable",
                    time = super::fmt_time(left.as_secs_f64().ceil())
                ),
                None => tr!("settings-cast-find-desc").to_owned(),
            };
            rows.row(tr!("settings-cast-find"), Some(&desc), |ui| {
                let (icon, text) = match left {
                    Some(_) => (icons::X, tr!("settings-cast-discover-stop")),
                    None => (icons::BROADCAST, tr!("settings-cast-discover")),
                };
                if widgets::button(ui, Some(icon), text, Kind::Secondary).clicked() {
                    v.actions.push(Action::MakeDiscoverable(left.is_none()));
                }
                if left.is_some() {
                    ui.ctx()
                        .request_repaint_after(std::time::Duration::from_millis(500));
                }
            });
            let count = tr!("settings-cast-devices", count = devices);
            rows.row(&count, Some(tr!("settings-cast-devices-desc")), |ui| {
                if devices == 0 {
                    return;
                }
                let forget = widgets::button(
                    ui,
                    Some(icons::X),
                    tr!("settings-cast-forget"),
                    Kind::Secondary,
                );
                if forget.clicked() {
                    v.actions.push(Action::ForgetCastDevices);
                }
            });
        });
    }
    if let Some(a) = hub.deovr_addr() {
        note(
            ui,
            &tr!(
                "settings-deovr-api-clients",
                port = a.port(),
                count = hub.deovr_client_count()
            ),
        );
    }
    if hub.web_addr().is_none() {
        return;
    }
    heading(ui, tr!("settings-pair"));
    let Some(ip) = fp_remote::lan_addresses().first().copied() else {
        ui.label(RichText::new(tr!("settings-no-network")).color(theme::WARN));
        return;
    };
    let big = |ui: &mut egui::Ui, s: &str| {
        ui.label(
            RichText::new(s)
                .font(theme::font(Weight::SemiBold, 34.0))
                .color(theme::TEXT),
        );
    };
    widgets::card(ui, |ui| {
        egui::Frame::new()
            .inner_margin(egui::Margin::same(16))
            .show(ui, |ui| {
                match hub.pairing_code() {
                    Ok(Some(code)) => {
                        ui.label(RichText::new(tr!("settings-pair-open")).color(theme::TEXT_2));
                        big(ui, &hub.pairing_address(ip));
                        ui.add_space(4.0);
                        ui.label(RichText::new(tr!("settings-pair-enter")).color(theme::TEXT_2));
                        big(ui, &format!("{} {}", &code[..3], &code[3..]));
                    }
                    Ok(None) => {
                        ui.label(RichText::new(tr!("settings-pair-stopped")).color(theme::WARN));
                        ui.add_space(6.0);
                        if widgets::button(
                            ui,
                            Some(icons::ARROWS_CLOCKWISE),
                            tr!("settings-pair-new-code"),
                            Kind::Secondary,
                        )
                        .clicked()
                        {
                            v.actions.push(Action::NewPairingCode);
                        }
                    }
                    Err(e) => {
                        ui.label(RichText::new(e.to_string()).color(theme::ERROR));
                    }
                }
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(tr!("settings-pair-phones", count = hub.web_client_count()))
                            .color(theme::TEXT_2),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if widgets::button(
                            ui,
                            Some(icons::X),
                            tr!("settings-unpair-all"),
                            Kind::Secondary,
                        )
                        .clicked()
                        {
                            v.actions.push(Action::RegenerateToken);
                        }
                    });
                });
            });
    });
}

/// The whole panel while the library is in a newer version's format.
pub(super) fn outdated(ui: &mut egui::Ui, v: &mut View) {
    egui::ScrollArea::vertical()
        .id_salt("outdated")
        .auto_shrink([false, false])
        .show_list(ui, |ui| {
            ui.add_space(18.0);
            ui.label(
                RichText::new(tr!("outdated-title"))
                    .font(theme::font(Weight::Bold, 32.0))
                    .color(theme::TEXT),
            );
            ui.add_space(8.0);
            ui.label(
                RichText::new(tr!("outdated-desc"))
                    .font(theme::font(Weight::Regular, 18.0))
                    .color(theme::TEXT_2),
            );
            ui.add_space(10.0);
            updates(ui, v);
            ui.add_space(24.0);
        });
}

fn updates(ui: &mut egui::Ui, v: &mut View) {
    use super::UpdateStatus as U;
    use fp_updater::Channel;
    heading(ui, &format!("FramePlayerX {}", env!("CARGO_PKG_VERSION")));
    widgets::rows(ui, |r| {
        r.switch(
            tr!("settings-check-updates"),
            None,
            &mut v.settings.check_updates,
        );
        let beta_build = env!("CARGO_PKG_VERSION").contains('-');
        let about = match (v.settings.update_channel, beta_build) {
            (Channel::Beta, _) => tr!("settings-channel-beta-desc"),
            (Channel::Stable, false) => tr!("settings-channel-stable-desc"),
            (Channel::Stable, true) => {
                tr!("settings-channel-stable-on-beta-desc")
            }
        };
        r.row(tr!("settings-channel"), Some(about), |ui| {
            // Right to left: Stable shows first.
            for (c, label) in [
                (Channel::Beta, tr!("settings-channel-beta")),
                (Channel::Stable, tr!("settings-channel-stable")),
            ] {
                if widgets::chip(ui, label, v.settings.update_channel == c).clicked()
                    && v.settings.update_channel != c
                {
                    v.settings.update_channel = c;
                    // What's on offer depends on the channel: ask again.
                    if fp_updater::RELEASE_PUBLIC_KEY.is_some()
                        && !matches!(v.state.update, U::Downloading { .. } | U::Installed { .. })
                    {
                        v.actions.push(Action::CheckUpdates);
                    }
                }
            }
        });
    });
    if fp_updater::RELEASE_PUBLIC_KEY.is_none() {
        note(ui, tr!("settings-dev-build-frame-control"));
        return;
    }
    ui.add_space(6.0);
    widgets::rows(ui, |r| match &v.state.update {
        U::Unknown => {
            r.row(tr!("settings-update-unknown"), None, |ui| {
                check_button(ui, v.actions);
            });
        }
        U::Checking => {
            r.row(tr!("settings-update-checking"), None, |ui| {
                ui.spinner();
            });
        }
        U::UpToDate => {
            r.row(tr!("settings-update-latest"), None, |ui| {
                check_button(ui, v.actions);
                ui.label(
                    RichText::new(icons::CHECK_CIRCLE)
                        .font(theme::icon(24.0))
                        .color(theme::OK),
                );
            });
        }
        U::Available { version, notes } => {
            r.row(
                &tr!("settings-update-available", version = version.as_str()),
                Some(notes.as_str()),
                |ui| {
                    if widgets::button(
                        ui,
                        Some(icons::DOWNLOAD_SIMPLE),
                        tr!("settings-update-install"),
                        Kind::Primary,
                    )
                    .clicked()
                    {
                        v.actions.push(Action::InstallUpdate);
                    }
                },
            );
        }
        U::Downloading { done, total } => {
            r.content(|ui| {
                ui.add(
                    egui::ProgressBar::new(if *total > 0 {
                        *done as f32 / *total as f32
                    } else {
                        0.0
                    })
                    .show_percentage(),
                );
            });
        }
        U::Installed { version } => {
            r.row(
                &tr!("settings-update-installed", version = version.as_str()),
                Some(tr!("settings-update-restart-desc")),
                |ui| {
                    if widgets::button(ui, None, tr!("settings-update-restart"), Kind::Primary)
                        .clicked()
                    {
                        v.actions.push(Action::Restart);
                    }
                },
            );
        }
        U::Failed(e) => {
            r.row(tr!("settings-update-failed"), Some(e.as_str()), |ui| {
                check_button(ui, v.actions);
            });
        }
    });
}

fn check_button(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    if widgets::button_sized(
        ui,
        Some(icons::ARROWS_CLOCKWISE),
        tr!("settings-update-check"),
        Kind::Secondary,
        44.0,
    )
    .clicked()
    {
        actions.push(Action::CheckUpdates);
    }
}

/// What the app tells About about the headset at start (main.rs), in the
/// interface's language.
fn about_text(text: &str) -> &str {
    match text {
        "OpenXR runtime" => tr!("about-runtime"),
        "Headset" => tr!("about-headset-name"),
        "Passthrough for apps" => tr!("about-passthrough"),
        "yes (WebXR immersive-ar possible)" => tr!("about-passthrough-yes"),
        "no (VR only)" => tr!("about-passthrough-no"),
        "Eye resolution" => tr!("about-eye-resolution"),
        "Controllers" => tr!("about-controllers"),
        other => other,
    }
}

/// The project's pages, as About lists them.
const WEBSITE: &str = "frameplayerx.org.uk";
const GUIDE: &str = "github.com/frankyfife/frameplayerx_ff/blob/main/docs/USER-GUIDE.md";
const DISCORD: &str = "discord.gg/tDZRuZDY7d";
const GITHUB: &str = "github.com/frankyfife/frameplayerx_ff";
const ISSUES: &str = "github.com/frankyfife/frameplayerx_ff/issues";
const SPONSOR: &str = "github.com/sponsors/remotesojourner";

fn about(ui: &mut egui::Ui, v: &mut View) {
    ui.label(
        RichText::new(tr!(
            "settings-about-tagline",
            version = env!("CARGO_PKG_VERSION")
        ))
        .color(theme::TEXT_2),
    );
    heading(ui, tr!("settings-about-links"));
    let tiles = [
        (icons::GLOBE, tr!("settings-about-website"), WEBSITE),
        (icons::BOOK_OPEN, tr!("settings-about-guide"), GUIDE),
        (icons::DISCORD_LOGO, tr!("settings-about-discord"), DISCORD),
        (icons::GITHUB_LOGO, tr!("settings-about-github"), GITHUB),
        (icons::BUG, tr!("settings-about-issue"), ISSUES),
        (icons::HEART, tr!("settings-about-sponsor"), SPONSOR),
    ];
    if let Some(i) = widgets::link_tiles(ui, &tiles) {
        v.actions.push(Action::OpenWebPage(tiles[i].2.into()));
    }
    ui.add_space(6.0);
    if crate::crash::REPORT_URL.is_some()
        && widgets::button(
            ui,
            Some(icons::BUG),
            tr!("settings-about-diagnostics"),
            Kind::Secondary,
        )
        .clicked()
    {
        v.actions.push(Action::OpenDiagnostics);
    }
    ui.add_space(6.0);
    note(ui, tr!("settings-about-report-note"));
    heading(ui, tr!("settings-about-headset"));
    widgets::rows_compact(ui, |r| {
        for (k, val) in &v.state.about {
            r.info(about_text(k), about_text(val));
        }
        r.info(
            tr!("settings-about-settings-file"),
            &crate::settings::Settings::path().display().to_string(),
        );
        r.info(
            tr!("settings-about-log"),
            &crate::logger::log_path().display().to_string(),
        );
    });
    ui.add_space(6.0);
    note(ui, tr!("settings-about-licences"));
}
