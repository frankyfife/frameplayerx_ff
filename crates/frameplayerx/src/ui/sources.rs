//! Sources: the list, the browser each kind gets, adding one, PINs.

use super::keyboard::latin_field;
use super::page::{self, Card, Go};
use super::theme::{self, Weight};
use super::widgets::{self, Kind, ListArea, Tip};
use super::{Action, Back, PinForm, QuickConnect, Screen, SourceForm, SourcePage, View, icons};
use egui::{Align, Align2, Color32, Layout, RichText, Sense, Vec2};
use fp_sources::{Credentials, SourceConfig, SourceKind, urlutil};

pub(super) fn kind_icon(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::Local => icons::HARD_DRIVE,
        SourceKind::Library => icons::BOOKS,
        SourceKind::Http => icons::GLOBE,
        SourceKind::WebDav => icons::CLOUD,
        SourceKind::Dlna => icons::BROADCAST,
        SourceKind::DeoVr | SourceKind::HereSphere => icons::VIRTUAL_REALITY,
        SourceKind::MediaBrowser | SourceKind::Plex => icons::MONITOR_PLAY,
        SourceKind::Smb | SourceKind::Nfs => icons::SHARE_NETWORK,
        SourceKind::Sftp => icons::TERMINAL_WINDOW,
        SourceKind::OneDrive => icons::CLOUD_ARROW_DOWN,
    }
}

/// What the headset itself holds, as the Sources list and Home name it.
pub(super) fn local_name() -> &'static str {
    tr!("sources-local")
}

/// A kind of source, as the lists and the add form name it.
pub(super) fn kind_label(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::Local => tr!("source-kind-local"),
        SourceKind::Library => tr!("source-kind-library"),
        SourceKind::Http => "HTTP",
        SourceKind::WebDav => "WebDAV",
        SourceKind::Dlna => "DLNA",
        SourceKind::DeoVr => tr!("source-kind-deovr"),
        SourceKind::HereSphere => tr!("source-kind-heresphere"),
        SourceKind::Smb => tr!("source-kind-smb"),
        SourceKind::Sftp => tr!("source-kind-sftp"),
        SourceKind::Nfs => tr!("source-kind-nfs"),
        SourceKind::MediaBrowser => "Jellyfin/Emby",
        SourceKind::Plex => "Plex",
        SourceKind::OneDrive => "OneDrive",
    }
}

/// Compact names for the source-type chips; descriptions keep the full label.
fn kind_chip_label(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::DeoVr => "DeoVR",
        SourceKind::HereSphere => "HereSphere",
        SourceKind::Smb => "SMB",
        SourceKind::Sftp => "SFTP",
        SourceKind::Nfs => "NFS",
        _ => kind_label(kind),
    }
}

/// A page title with an optional line under it and actions on the right.
fn page_header(
    ui: &mut egui::Ui,
    title: &str,
    subtitle: Option<&str>,
    actions: impl FnOnce(&mut egui::Ui),
) {
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(
                RichText::new(title)
                    .font(theme::font(Weight::Bold, 30.0))
                    .color(theme::TEXT),
            );
            if let Some(s) = subtitle {
                ui.label(RichText::new(s).color(theme::TEXT_2));
            }
        });
        ui.with_layout(Layout::right_to_left(Align::Center), actions);
    });
    ui.add_space(14.0);
}

/// A rounded square holding an icon, the leading mark of a list row.
pub(super) fn icon_tile(ui: &mut egui::Ui, icon: &str, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(12), theme::SURFACE_3);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        icon,
        theme::icon(size * 0.5),
        color,
    );
}

/// A source's PIN state on the Sources page.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lock {
    /// No PIN (and the headset itself, which can't have one).
    None,
    Locked,
    Unlocked,
}

fn lock_of(v: &View, id: &str) -> Lock {
    match v.settings.source_pins.contains_key(id) {
        false => Lock::None,
        true if v.state.unlocked_sources.contains(id) => Lock::Unlocked,
        true => Lock::Locked,
    }
}

/// One row of the Sources list.
struct Row {
    id: String,
    name: String,
    desc: String,
    /// What Home's tile says under the name.
    facts: String,
    icon: &'static str,
    /// The headset itself: no PIN, can't be removed.
    builtin: bool,
    lock: Lock,
}

/// The headset first, then its downloads, then the sources the user added.
fn rows(v: &mut View) -> Vec<Row> {
    let local = Row {
        id: crate::services::LOCAL_HUB.into(),
        name: local_name().into(),
        desc: tr!("sources-local-desc").into(),
        facts: tr!("sources-local-facts").into(),
        icon: icons::HARD_DRIVES,
        builtin: true,
        lock: Lock::None,
    };
    // Counted from the sources not locked only, so it gives none away.
    let total = super::downloads::total(&super::downloads::counts(v));
    let downloads = Row {
        id: crate::services::DOWNLOADS_HUB.into(),
        name: tr!("downloads").into(),
        desc: if total.videos == 0 {
            tr!("downloads-desc").into()
        } else {
            super::downloads::summary(&total)
        },
        facts: if total.videos == 0 {
            tr!("downloads-none").into()
        } else {
            tr!("downloads-count", count = total.videos)
        },
        icon: icons::DOWNLOAD_SIMPLE,
        builtin: true,
        lock: Lock::None,
    };
    let v = &*v;
    [local, downloads]
        .into_iter()
        .chain(v.services.source_configs.iter().map(|c| {
            let lock = lock_of(v, c.id());
            let kind = match c {
                SourceConfig::Library(l) if !crate::libraries::present(l) => {
                    tr!("sources-library-not-inserted")
                }
                _ => kind_label(c.kind()),
            };
            // The list's line and Home's; a locked source's address can say
            // what is in it, so it shows neither.
            let (desc, facts) = match lock {
                Lock::Locked => (
                    format!("{kind} · {}", tr!("sources-locked")),
                    tr!("sources-locked").to_string(),
                ),
                Lock::Unlocked => (
                    format!("{kind} · {} · {}", c.address(), tr!("sources-unlocked")),
                    format!("{kind} · {}", tr!("sources-unlocked")),
                ),
                Lock::None => (format!("{kind} · {}", c.address()), kind.to_string()),
            };
            Row {
                id: c.id().to_string(),
                name: c.name().to_string(),
                desc,
                facts,
                icon: kind_icon(c.kind()),
                builtin: false,
                lock,
            }
        }))
        .collect()
}

pub fn sources(ui: &mut egui::Ui, v: &mut View) {
    if v.state.pin_form.is_some() {
        pin_form(ui, v);
        return;
    }
    if v.state.source_form.is_some() {
        // Editing adds the PIN rows: taller than the panel.
        egui::ScrollArea::vertical()
            .id_salt("source-form")
            .auto_shrink(false)
            .show_list(ui, |ui| add_form(ui, v));
        return;
    }
    if v.state.source.is_some() {
        browse(ui, v);
        return;
    }
    let desc = if v.settings.watch_history {
        tr!("sources-desc")
    } else {
        tr!("sources-desc-no-history")
    };
    page_header(ui, tr!("nav-sources"), Some(desc), |ui| {
        if widgets::button(ui, Some(icons::PLUS), tr!("sources-add"), Kind::Primary).clicked() {
            v.state.source_form = Some(SourceForm::default());
        }
    });
    egui::ScrollArea::vertical()
        .id_salt("sources")
        .show_list(ui, |ui| {
            widgets::section_label(ui, tr!("sources-heading"));
            ui.add_space(4.0);
            widgets::card(ui, |ui| {
                for (i, row) in rows(v).into_iter().enumerate() {
                    if i > 0 {
                        let x = ui.max_rect().x_range();
                        ui.painter().hline(
                            (x.min + 84.0)..=(x.max - 16.0),
                            ui.cursor().top(),
                            egui::Stroke::new(1.0_f32, theme::STROKE),
                        );
                    }
                    list_row(ui, v, row);
                }
            });
        });
}

fn list_row(ui: &mut egui::Ui, v: &mut View, row: Row) {
    let Row {
        id,
        name,
        desc,
        icon,
        builtin,
        lock,
        ..
    } = row;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                icon_tile(ui, icon, 52.0, theme::ACCENT_HOVER);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new(&name)
                            .font(theme::font(Weight::SemiBold, 19.0))
                            .color(theme::TEXT),
                    );
                    ui.label(
                        RichText::new(&desc)
                            .font(theme::font(Weight::Regular, 15.0))
                            .color(theme::TEXT_2),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if lock == Lock::Locked {
                        if widgets::button_sized(
                            ui,
                            Some(icons::LOCK),
                            tr!("sources-unlock"),
                            Kind::Secondary,
                            44.0,
                        )
                        .clicked()
                        {
                            v.state.pin_form = Some(PinForm {
                                source: id.clone(),
                                name: name.clone(),
                                ..Default::default()
                            });
                        }
                        return;
                    }
                    if !builtin {
                        if widgets::icon_button(ui, icons::PENCIL_SIMPLE, 44.0, false)
                            .tip(tr!("sources-edit"))
                            .clicked()
                        {
                            edit(v, &id);
                        }
                        let tip = if lock == Lock::Unlocked {
                            tr!("sources-lock")
                        } else {
                            tr!("sources-lock-pin")
                        };
                        if widgets::icon_button(ui, icons::LOCK_OPEN, 44.0, false)
                            .tip(tip)
                            .clicked()
                        {
                            lock_source(v, &id, &name);
                        }
                    }
                    if widgets::button_sized(
                        ui,
                        Some(icons::FOLDER_OPEN),
                        tr!("sources-browse"),
                        Kind::Secondary,
                        44.0,
                    )
                    .clicked()
                    {
                        v.actions.push(Action::OpenSource(id.clone()));
                    }
                });
            });
        });
}

/// The source being browsed, in the browser its kind gets.
fn browse(ui: &mut egui::Ui, v: &mut View) {
    let Some(mut sv) = v.state.source.take() else {
        return;
    };
    // The list of sources first, then the source's own places.
    let mut trail = vec![tr!("nav-sources").to_string()];
    trail.extend(sv.trail());
    let go = match &mut sv.page {
        SourcePage::Folders(b) => super::folders::page(ui, v, &trail, b),
        SourcePage::Local(l) => super::local::page(ui, v, &trail, l),
        SourcePage::Library(l) => super::local::library_page(ui, v, &sv.source, &trail, l),
        SourcePage::Catalog(j) => super::catalog::page(ui, v, &sv.source, &trail, j),
        SourcePage::Feed(f) => super::feeds::page(ui, v, &sv.source, &trail, f),
        SourcePage::Downloads(d) => super::downloads::page(ui, v, &trail, d),
    };
    let step = match go {
        None => Back::Done,
        Some(Go::Back) => sv.back(),
        Some(Go::To(0)) => Back::Leave,
        Some(Go::To(place)) => sv.up_to(place - 1),
    };
    match step {
        Back::Done => {}
        Back::Parent(a) => v.actions.push(*a),
        Back::Leave => return v.state.keep_source(sv),
    }
    // Something on the page may have opened another source meanwhile.
    if v.state.source.is_none() {
        v.state.source = Some(sv);
    }
}

/// Locks a source with a PIN at once; one without a PIN gets the form to
/// choose one.
fn lock_source(v: &mut View, id: &str, name: &str) {
    if v.settings.source_pins.contains_key(id) {
        v.actions.push(Action::LockSource(id.to_string()));
    } else {
        v.state.screen = Screen::Sources;
        v.state.source = None;
        v.state.pin_form = Some(PinForm {
            source: id.to_string(),
            name: name.to_string(),
            set: true,
            ..Default::default()
        });
    }
}

/// Opens the form editing source `id`.
fn edit(v: &mut View, id: &str) {
    if let Some(cfg) = v.services.source_config(id) {
        let mut form = edit_form(cfg);
        let limit = v.settings.play_all_limit(id);
        form.limit_play_all = limit.is_some();
        if let Some(limit) = limit {
            form.play_all_limit = limit.to_string();
        }
        v.state.source_form = Some(form);
    }
}

/// Home's sources: each opens its browser, the last adds one. In a row
/// that scrolls sideways, or with `grid`, when nothing is above them, in
/// rows filling the page. Locked sources stay out until unlocked under
/// Sources.
pub fn source_row(ui: &mut egui::Ui, v: &mut View, grid: bool) {
    let rows: Vec<Row> = rows(v)
        .into_iter()
        .filter(|r| r.lock != Lock::Locked)
        .collect();
    let add = |ui: &mut egui::Ui, i: usize| {
        let Some(row) = rows.get(i) else {
            let c = page::card(
                ui,
                v.thumbs,
                &Card {
                    placeholder: icons::PLUS,
                    tint: theme::ACCENT_HOVER,
                    title: tr!("sources-add-a-source"),
                    facts: tr!("sources-add-a-source-facts"),
                    play: false,
                    ..Card::default()
                },
            );
            if c.open {
                v.state.screen = Screen::Sources;
                v.state.source = None;
                v.state.source_form = Some(SourceForm::default());
            }
            return;
        };
        // A padlock to lock it: always there with a PIN set, on pointing
        // otherwise (it then asks for one).
        let tip = if row.lock == Lock::Unlocked {
            tr!("sources-lock")
        } else {
            tr!("sources-lock-pin")
        };
        let lockable = (!row.builtin).then_some((icons::LOCK_OPEN, tip));
        let c = page::card(
            ui,
            v.thumbs,
            &Card {
                placeholder: row.icon,
                tint: theme::ACCENT_HOVER,
                title: &row.name,
                facts: &row.facts,
                play: false,
                action: lockable,
                action_always: row.lock == Lock::Unlocked,
                ..Card::default()
            },
        );
        if c.action {
            lock_source(v, &row.id, &row.name);
        } else if c.open {
            v.actions.push(Action::OpenSource(row.id.clone()));
        }
    };
    let n = rows.len() + 1;
    if grid {
        page::section_title(ui, tr!("nav-sources"), None);
        page::grid(ui, n, page::LANDSCAPE.x, add);
    } else {
        page::carousel(ui, tr!("nav-sources"), None, n, add);
    }
}

/// Unlocks a source, or sets, changes or removes its PIN.
fn pin_form(ui: &mut egui::Ui, v: &mut View) {
    let has_pin = v
        .state
        .pin_form
        .as_ref()
        .is_some_and(|f| v.settings.source_pins.contains_key(&f.source));
    let Some(f) = v.state.pin_form.as_mut() else {
        return;
    };
    let mut close = false;
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        if widgets::icon_button(ui, icons::ARROW_LEFT, 48.0, false)
            .tip(tr!("common-cancel"))
            .clicked()
        {
            close = true;
        }
        let name = f.name.as_str();
        let title = match (f.set, has_pin) {
            (false, _) => tr!("pin-unlock-title", name = name),
            (true, false) => tr!("pin-lock-title", name = name),
            (true, true) => tr!("pin-change-title", name = name),
        };
        ui.label(
            RichText::new(title)
                .font(theme::font(Weight::Bold, 30.0))
                .color(theme::TEXT),
        );
    });
    ui.add_space(8.0);
    let help = if f.set {
        tr!("pin-lock-help")
    } else {
        tr!("pin-enter")
    };
    ui.label(RichText::new(help).color(theme::TEXT_2));
    ui.add_space(12.0);
    let field = |ui: &mut egui::Ui, value: &mut String| {
        let r = ui.add(
            egui::TextEdit::singleline(value)
                .margin(egui::Margin::symmetric(12, 9))
                .password(true)
                .char_limit(*crate::pin::LENGTH.end())
                .font(theme::font(Weight::Regular, 17.0))
                .desired_width(220.0),
        );
        latin_field(&r);
        value.retain(|c| c.is_ascii_digit());
        r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
    };
    let mut submit = false;
    widgets::rows(ui, |r| {
        let label = if f.set && has_pin {
            tr!("pin-new")
        } else {
            tr!("pin-label")
        };
        r.row(label, Some(tr!("pin-digits")), |ui| {
            submit |= field(ui, &mut f.pin);
        });
        if f.set {
            r.row(tr!("pin-again"), None, |ui| {
                submit |= field(ui, &mut f.confirm);
            });
        }
    });
    ui.add_space(12.0);
    let valid = crate::pin::valid(&f.pin);
    let matches = !f.set || f.pin == f.confirm;
    ui.horizontal(|ui| {
        let label = if f.set {
            tr!("pin-save")
        } else {
            tr!("sources-unlock")
        };
        let icon = if f.set { icons::LOCK } else { icons::LOCK_OPEN };
        let ok = valid && matches;
        if ui
            .add_enabled_ui(ok, |ui| {
                widgets::button(ui, Some(icon), label, Kind::Primary)
            })
            .inner
            .clicked()
            || (submit && ok)
        {
            v.actions.push(if f.set {
                Action::SetSourcePin {
                    source: f.source.clone(),
                    pin: Some(f.pin.clone()),
                }
            } else {
                Action::UnlockSource {
                    source: f.source.clone(),
                    pin: f.pin.clone(),
                }
            });
        }
        if f.wrong {
            ui.label(RichText::new(tr!("pin-wrong")).color(theme::WARN));
        } else if f.set && !matches && f.confirm.len() >= f.pin.len() && !f.confirm.is_empty() {
            ui.label(RichText::new(tr!("pin-mismatch")).color(theme::WARN));
        }
    });
    if !f.pin.is_empty() {
        f.wrong = false;
    }
    if close {
        v.state.pin_form = None;
    }
}

fn kinds() -> [(SourceKind, &'static str); 12] {
    [
        (SourceKind::Library, tr!("source-kind-library-desc")),
        (SourceKind::MediaBrowser, tr!("source-kind-jellyfin-desc")),
        (SourceKind::Plex, tr!("source-kind-plex-desc")),
        (SourceKind::DeoVr, tr!("source-kind-deovr-desc")),
        (SourceKind::HereSphere, tr!("source-kind-heresphere-desc")),
        (SourceKind::OneDrive, tr!("source-kind-onedrive-desc")),
        (SourceKind::WebDav, tr!("source-kind-webdav-desc")),
        (SourceKind::Http, tr!("source-kind-http-desc")),
        (SourceKind::Smb, tr!("source-kind-smb-desc")),
        (SourceKind::Sftp, tr!("source-kind-sftp-desc")),
        (SourceKind::Nfs, tr!("source-kind-nfs-desc")),
        (SourceKind::Dlna, tr!("source-kind-dlna-desc")),
    ]
}

pub(super) fn address_hint(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::Local | SourceKind::Library if cfg!(windows) => r"D:\Movies",
        SourceKind::Local | SourceKind::Library if fp_core::on_a_pc() => "/home/you/Videos/Movies",
        SourceKind::Local | SourceKind::Library => "/home/steamos/Videos/Movies",
        SourceKind::MediaBrowser => "http://192.168.1.10:8096",
        SourceKind::Plex => "http://192.168.1.10:32400",
        SourceKind::DeoVr => "http://192.168.1.10:9999/deovr",
        SourceKind::HereSphere => "http://192.168.1.10:9999/heresphere",
        SourceKind::WebDav => "https://nas.local/dav/videos/",
        SourceKind::Http => "http://192.168.1.10:8080/videos/",
        SourceKind::Smb => "smb://nas.local/videos",
        SourceKind::Sftp => "sftp://pc.local/~/Videos",
        SourceKind::Nfs => "nfs://nas.local/volume1/videos",
        SourceKind::Dlna | SourceKind::OneDrive => "",
    }
}

pub(super) fn name_hint(kind: SourceKind) -> &'static str {
    match kind {
        SourceKind::MediaBrowser => tr!("source-name-hint-jellyfin"),
        SourceKind::Plex => "Plex",
        SourceKind::OneDrive => "OneDrive",
        SourceKind::DeoVr => tr!("source-name-hint-deovr"),
        SourceKind::HereSphere => tr!("source-name-hint-heresphere"),
        SourceKind::WebDav => tr!("source-name-hint-webdav"),
        SourceKind::Http => tr!("source-name-hint-http"),
        SourceKind::Smb | SourceKind::Nfs => tr!("source-name-hint-smb"),
        SourceKind::Sftp => tr!("source-name-hint-sftp"),
        SourceKind::Local | SourceKind::Library => tr!("source-name-hint-library"),
        SourceKind::Dlna => tr!("source-name-hint"),
    }
}

fn add_form(ui: &mut egui::Ui, v: &mut View) {
    let dlna_found = v.state.dlna_found.clone();
    let searching = v.state.dlna_searching;
    let pins = v.settings.source_pins.clone();
    let configs = v.services.source_configs.clone();
    let Some(f) = v.state.source_form.as_mut() else {
        return;
    };
    let editing = f.editing.clone();
    let (cancel, remove) = form_header(ui, f, editing.as_ref());
    if remove && let Some(old) = &editing {
        v.actions.push(Action::RemoveSource(old.id().to_string()));
        v.state.source_form = None;
        return;
    }
    let id = match &editing {
        Some(c) => c.id().to_string(),
        None => format!(
            "{}-{}",
            format!("{:?}", f.kind).to_lowercase(),
            fp_core::playback::now_ms()
        ),
    };
    let save = if f.kind == SourceKind::Plex {
        super::plex::form(ui, f, id, v.actions)
    } else if f.kind == SourceKind::OneDrive {
        super::onedrive::form(ui, f, v.actions)
    } else if let Some(SourceConfig::Dlna(_)) = &editing {
        dlna_edit_form(ui, f, id)
    } else if f.kind == SourceKind::Dlna {
        dlna_search(ui, f, v.actions, &dlna_found, searching, &id)
    } else if f.kind == SourceKind::Library {
        library_form(ui, f, id, &configs, v.actions)
    } else {
        server_form(ui, f, id, editing.as_ref(), v.actions)
    };
    let save = save.zip(form_play_all_limit(f).ok());
    if let Some(old) = &editing {
        pin_rows(ui, v, old.id(), old.name(), pins.contains_key(old.id()));
    }
    if let Some((cfg, limit)) = save {
        v.actions.push(match editing {
            Some(_) => Action::UpdateSource(cfg, limit),
            None => Action::AddSource(cfg, limit),
        });
        v.state.source_form = None;
    } else if cancel {
        v.state.source_form = None;
    }
}

/// Remove source, which asks again: pressed once it turns red as
/// "Remove it?" for 4 seconds. Whether it was pressed again.
fn remove_button(ui: &mut egui::Ui, f: &mut SourceForm) -> bool {
    super::confirm_button(
        ui,
        &mut f.remove_armed,
        tr!("source-remove"),
        tr!("source-remove-confirm"),
        |ui, label, kind| {
            widgets::button_sized(ui, Some(icons::TRASH), label, kind, 44.0)
                .tip(tr!("sources-remove-all"))
        },
    )
}

/// The form's title and its source type; whether it was cancelled, and
/// whether Remove source was pressed again.
fn form_header(
    ui: &mut egui::Ui,
    f: &mut SourceForm,
    editing: Option<&SourceConfig>,
) -> (bool, bool) {
    let mut cancel = false;
    let mut remove = false;
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 12.0;
        if widgets::icon_button(ui, icons::ARROW_LEFT, 48.0, false)
            .tip(tr!("common-cancel"))
            .clicked()
        {
            cancel = true;
        }
        let title = match editing {
            Some(c) => tr!("source-edit-title", name = c.name()),
            None => tr!("sources-add-a-source").to_string(),
        };
        ui.label(
            RichText::new(title)
                .font(theme::font(Weight::Bold, 30.0))
                .color(theme::TEXT),
        );
        if editing.is_some() {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                remove = remove_button(ui, f);
            });
        }
    });
    ui.add_space(12.0);
    widgets::section_label(ui, tr!("source-type"));
    ui.add_space(4.0);
    if editing.is_some() {
        // A source keeps its type; add another for a different one.
        ui.horizontal(|ui| {
            widgets::chip_icon(ui, Some(kind_icon(f.kind)), kind_chip_label(f.kind), true);
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            // Tight enough for every type to fit on one line in English.
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 8.0);
            for (k, _) in kinds() {
                if widgets::chip_icon(ui, Some(kind_icon(k)), kind_chip_label(k), f.kind == k)
                    .clicked()
                {
                    f.kind = k;
                }
            }
        });
    }
    let help = kinds()
        .iter()
        .find(|(k, _)| *k == f.kind)
        .map(|(_, h)| *h)
        .unwrap_or("");
    ui.add_space(4.0);
    ui.label(RichText::new(help).color(theme::TEXT_2));
    ui.add_space(12.0);
    (cancel, remove)
}

fn supports_play_all_limit(kind: SourceKind) -> bool {
    matches!(
        kind,
        SourceKind::Local
            | SourceKind::Library
            | SourceKind::Http
            | SourceKind::WebDav
            | SourceKind::Smb
            | SourceKind::Sftp
            | SourceKind::Nfs
            | SourceKind::Dlna
    )
}

fn form_play_all_limit(form: &SourceForm) -> Result<Option<usize>, String> {
    if !supports_play_all_limit(form.kind) {
        return Ok(Some(crate::settings::DEFAULT_PLAY_ALL_LIMIT));
    }
    if !form.limit_play_all {
        return Ok(None);
    }
    form.play_all_limit
        .trim()
        .parse::<std::num::NonZeroUsize>()
        .map(|limit| Some(limit.get()))
        .map_err(|_| tr!("source-play-all-limit-invalid").into())
}

/// The switch for a media server's Folders library. Jellyfin can show one of
/// its own, which is then the only one.
pub(super) fn folders_library_row(r: &mut widgets::Rows, f: &mut SourceForm) {
    let desc = if f.kind == SourceKind::MediaBrowser {
        tr!("source-folders-library-jellyfin-desc")
    } else {
        tr!("source-folders-library-desc")
    };
    r.switch(
        tr!("source-folders-library"),
        Some(desc),
        &mut f.folders_library,
    );
}

/// The switch that makes a share a library too.
fn share_library_row(r: &mut widgets::Rows, f: &mut SourceForm) {
    r.switch(
        kind_label(SourceKind::Library),
        Some(tr!("source-share-library-desc")),
        &mut f.library,
    );
}

fn play_all_limit_row(rows: &mut widgets::Rows<'_>, form: &mut SourceForm) {
    rows.row(
        tr!("source-play-all-limit"),
        Some(tr!("source-play-all-limit-desc")),
        |ui| {
            widgets::switch(ui, &mut form.limit_play_all);
            if form.limit_play_all {
                let field = ui.add(
                    egui::TextEdit::singleline(&mut form.play_all_limit)
                        .margin(egui::Margin::symmetric(12, 9))
                        .font(theme::font(Weight::Regular, 17.0))
                        .desired_width(104.0),
                );
                latin_field(&field);
            }
        },
    );
}

/// A library's name and folder, with folders worth having one for, and
/// when editing, its videos' upkeep.
fn library_form(
    ui: &mut egui::Ui,
    f: &mut SourceForm,
    id: String,
    configs: &[SourceConfig],
    actions: &mut Vec<Action>,
) -> Option<SourceConfig> {
    let mut save = None;
    widgets::rows(ui, |r| {
        r.row(
            tr!("source-name"),
            Some(tr!("source-name-desc-folder")),
            |ui| name_field(ui, &mut f.name, name_hint(f.kind)),
        );
        r.row(tr!("sources-folder"), None, |ui| {
            text_field(ui, &mut f.address, address_hint(f.kind), false);
        });
        let suggestions = crate::libraries::suggestions(configs);
        if !suggestions.is_empty() {
            r.content(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    for s in suggestions {
                        let text = s.display().to_string();
                        if widgets::chip_icon(ui, Some(icons::FOLDER_SIMPLE), &text, false)
                            .clicked()
                        {
                            f.address = text;
                        }
                    }
                });
            });
        }
        play_all_limit_row(r, f);
    });
    ui.add_space(12.0);
    let built = build_config(f, id).and_then(|cfg| match &cfg {
        SourceConfig::Library(l) => match crate::libraries::overlap(l, configs) {
            Some(other) => Err(tr!("source-library-overlap", other = other)),
            None => Ok(cfg),
        },
        _ => Ok(cfg),
    });
    ui.horizontal(|ui| match built {
        Ok(cfg) => {
            if widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary).clicked()
            {
                save = Some(cfg);
            }
        }
        Err(e) => {
            ui.add_enabled_ui(false, |ui| {
                widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary)
            });
            if !f.address.is_empty() {
                ui.label(RichText::new(e).color(theme::WARN));
            }
        }
    });
    if let Some(l) = &f.editing {
        videos_rows(ui, l.id(), actions);
    } else {
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr!("source-library-network"))
                .font(theme::font(Weight::Regular, 15.0))
                .color(theme::TEXT_3),
        );
    }
    save
}

/// The upkeep of library `id`'s videos.
fn videos_rows(ui: &mut egui::Ui, id: &str, actions: &mut Vec<Action>) {
    ui.add_space(20.0);
    widgets::section_label(ui, tr!("source-videos"));
    ui.add_space(4.0);
    widgets::rows(ui, |r| {
        r.row(
            tr!("source-rebuild-thumbnails"),
            Some(tr!("source-rebuild-thumbnails-desc")),
            |ui| {
                if widgets::button_sized(ui, None, tr!("source-rebuild"), Kind::Secondary, 44.0)
                    .clicked()
                {
                    actions.push(Action::Rescan {
                        source: id.to_string(),
                        force: true,
                    });
                }
            },
        );
        r.row(tr!("source-retry-unreadable"), None, |ui| {
            if widgets::button_sized(ui, None, tr!("source-retry"), Kind::Secondary, 44.0).clicked()
            {
                actions.push(Action::RetryFailed(id.to_string()));
            }
        });
    });
}

/// The name and description address of an existing discovered server.
fn dlna_edit_form(ui: &mut egui::Ui, f: &mut SourceForm, id: String) -> Option<SourceConfig> {
    let mut save = None;
    widgets::rows(ui, |r| {
        r.row(
            tr!("source-name"),
            Some(tr!("source-name-desc-server")),
            |ui| name_field(ui, &mut f.name, name_hint(f.kind)),
        );
        r.row(tr!("source-address"), None, |ui| {
            text_field(ui, &mut f.address, address_hint(f.kind), false);
        });
        parallel_downloads_row(r, f);
        play_all_limit_row(r, f);
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| match build_config(f, id) {
        Ok(cfg) => {
            if widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary).clicked()
            {
                save = Some(cfg);
            }
        }
        Err(e) => {
            ui.add_enabled_ui(false, |ui| {
                widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary)
            });
            if !f.address.is_empty() {
                ui.label(RichText::new(e).color(theme::WARN));
            }
        }
    });
    save
}

/// Searching the network for DLNA servers, and adding one.
fn dlna_search(
    ui: &mut egui::Ui,
    f: &mut SourceForm,
    actions: &mut Vec<Action>,
    found: &[fp_sources::DlnaDevice],
    searching: bool,
    id: &str,
) -> Option<SourceConfig> {
    let mut save = None;
    ui.horizontal(|ui| {
        if ui
            .add_enabled_ui(!searching, |ui| {
                widgets::button(
                    ui,
                    Some(icons::MAGNIFYING_GLASS),
                    tr!("source-dlna-search"),
                    Kind::Primary,
                )
            })
            .inner
            .clicked()
        {
            actions.push(Action::DiscoverDlna);
        }
        if searching {
            ui.spinner();
        }
    });
    ui.add_space(8.0);
    if found.is_empty() {
        if !searching {
            ui.label(RichText::new(tr!("source-dlna-none")).color(theme::TEXT_3));
        }
    } else {
        widgets::rows(ui, |r| {
            parallel_downloads_row(r, f);
            play_all_limit_row(r, f);
            let limit = form_play_all_limit(f);
            if let Err(e) = &limit {
                r.content(|ui| ui.label(RichText::new(e).color(theme::WARN)));
            }
            for d in found {
                r.row(&d.friendly_name, Some(d.manufacturer.as_str()), |ui| {
                    if ui
                        .add_enabled_ui(limit.is_ok(), |ui| {
                            widgets::button_sized(
                                ui,
                                Some(icons::PLUS),
                                tr!("common-add"),
                                Kind::Secondary,
                                44.0,
                            )
                        })
                        .inner
                        .clicked()
                    {
                        save = Some(SourceConfig::Dlna(fp_sources::DlnaConfig {
                            parallel_downloads: f.parallel_downloads,
                            ..d.to_config(id.to_string())
                        }));
                    }
                });
            }
        });
    }
    save
}

/// The Parallel downloads switch of a server's form.
pub(super) fn parallel_downloads_row(r: &mut widgets::Rows, f: &mut SourceForm) {
    r.switch(
        tr!("source-parallel-downloads"),
        Some(tr!("source-parallel-downloads-on-desc")),
        &mut f.parallel_downloads,
    );
}

/// The form for a server or folder: where it is and how to sign in.
fn server_form(
    ui: &mut egui::Ui,
    f: &mut SourceForm,
    id: String,
    editing: Option<&SourceConfig>,
    actions: &mut Vec<Action>,
) -> Option<SourceConfig> {
    let mut save = None;
    let local = f.kind == SourceKind::Local;
    let smb = f.kind == SourceKind::Smb;
    let sftp = f.kind == SourceKind::Sftp;
    let nfs = f.kind == SourceKind::Nfs;
    let is_mb = f.kind == SourceKind::MediaBrowser;
    let share = smb || sftp || nfs || matches!(f.kind, SourceKind::WebDav | SourceKind::Http);
    if is_mb && f.use_quick_connect {
        poll_quick_connect(ui, f, actions);
    }
    widgets::rows(ui, |r| {
        r.row(
            tr!("source-name"),
            Some(tr!("source-name-desc-server")),
            |ui| name_field(ui, &mut f.name, name_hint(f.kind)),
        );
        r.row(
            if local {
                tr!("sources-folder")
            } else {
                tr!("source-address")
            },
            None,
            |ui| {
                text_field(ui, &mut f.address, address_hint(f.kind), false);
            },
        );
        if is_mb {
            r.row(
                tr!("source-sign-in-with"),
                Some(tr!("source-sign-in-with-desc")),
                |ui| {
                    if widgets::chip(ui, tr!("source-password"), !f.use_quick_connect).clicked() {
                        f.use_quick_connect = false;
                    }
                    if widgets::chip(ui, "Quick Connect", f.use_quick_connect).clicked() {
                        f.use_quick_connect = true;
                    }
                },
            );
        }
        if nfs {
            r.row(
                tr!("source-nfs-uid"),
                Some(tr!("source-nfs-ids-desc")),
                |ui| {
                    text_field(ui, &mut f.nfs_uid, &default_id(true), false);
                },
            );
            r.row(tr!("source-nfs-gid"), None, |ui| {
                text_field(ui, &mut f.nfs_gid, &default_id(false), false);
            });
            share_library_row(r, f);
            parallel_downloads_row(r, f);
        } else if !local {
            if is_mb && f.use_quick_connect {
                quick_connect_rows(r, f, actions);
            } else {
                r.row(
                    tr!("source-user-name"),
                    // SFTP always needs one.
                    (!sftp).then_some(tr!("source-user-name-desc")),
                    |ui| {
                        text_field(ui, &mut f.username, "", false);
                    },
                );
                r.row(tr!("source-password"), None, |ui| {
                    text_field(ui, &mut f.password, "", true);
                });
            }
            if sftp {
                key_rows(r, f);
            }
            if !smb && !sftp {
                r.switch(
                    tr!("source-self-signed"),
                    Some(tr!("source-self-signed-desc")),
                    &mut f.insecure_tls,
                );
            }
            if share {
                share_library_row(r, f);
            }
            parallel_downloads_row(r, f);
            if is_mb {
                folders_library_row(r, f);
            }
        }
        if supports_play_all_limit(f.kind) {
            play_all_limit_row(r, f);
        }
    });
    ui.add_space(12.0);
    let built = build_config(f, id).map(|cfg| match editing {
        Some(old) => keep_hidden(cfg, old),
        None => cfg,
    });
    ui.horizontal(|ui| match built {
        Ok(cfg) => {
            if widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary).clicked()
            {
                save = Some(cfg);
            }
        }
        Err(e) => {
            ui.add_enabled_ui(false, |ui| {
                widgets::button(ui, Some(icons::CHECK), tr!("common-save"), Kind::Primary)
            });
            if !f.address.is_empty() {
                ui.label(RichText::new(e).color(theme::WARN));
            }
        }
    });
    if !nfs && (!is_mb || !f.use_quick_connect) {
        ui.add_space(8.0);
        ui.label(
            RichText::new(tr!("source-passwords-note"))
                .font(theme::font(Weight::Regular, 15.0))
                .color(theme::TEXT_3),
        );
    }
    if let Some(old) = editing.filter(|c| c.is_library()) {
        videos_rows(ui, old.id(), actions);
    }
    save
}

/// What a blank NFS user (or group) ID sends: this process's.
fn default_id(user: bool) -> String {
    let (uid, gid) = fp_sources::nfs::default_ids();
    if user { uid } else { gid }.to_string()
}

/// A field for an address, a user name or a password.
pub(super) fn text_field(ui: &mut egui::Ui, value: &mut String, hint: &str, masked: bool) {
    let field = form_field(ui, value, hint, masked);
    latin_field(&field);
}

/// A field for a name, in any language.
pub(super) fn name_field(ui: &mut egui::Ui, value: &mut String, hint: &str) {
    form_field(ui, value, hint, false);
}

fn form_field(ui: &mut egui::Ui, value: &mut String, hint: &str, masked: bool) -> egui::Response {
    const EYE: f32 = 36.0;
    let id = ui.next_auto_id().with("eye");
    let mut eye = Eye::of(ui, id, value, masked);
    let mut margin = egui::Margin::symmetric(12, 9);
    if eye.offered {
        margin.right += EYE as i8;
    }
    let field = ui.add(
        egui::TextEdit::singleline(value)
            .margin(margin)
            .password(masked && !eye.open)
            .hint_text(hint)
            .font(theme::font(Weight::Regular, 17.0))
            .desired_width(460.0 + 24.0 - margin.sum().x),
    );
    if eye.offered {
        let at = egui::Rect::from_center_size(
            field.rect.right_center() - Vec2::new(6.0 + EYE / 2.0, 0.0),
            Vec2::splat(EYE),
        );
        let mut over = ui.new_child(egui::UiBuilder::new().max_rect(at));
        let (icon, tip) = if eye.open {
            (icons::EYE_SLASH, tr!("password-hide"))
        } else {
            (icons::EYE, tr!("password-show"))
        };
        if widgets::icon_button(&mut over, icon, EYE, false)
            .tip(tip)
            .clicked()
        {
            eye.open = !eye.open;
        }
    }
    if masked {
        ui.data_mut(|d| d.insert_temp(id, eye));
    }
    field
}

/// A password field's eye, which shows what was typed in it. A password
/// saved earlier is never shown: there is no eye until the field has been
/// emptied.
#[derive(Clone, Copy, Default)]
struct Eye {
    offered: bool,
    open: bool,
    /// The field has been empty since the page opened.
    emptied: bool,
    /// The pass it was last drawn in: one drawn again later starts afresh.
    drawn: u64,
}

impl Eye {
    fn of(ui: &egui::Ui, id: egui::Id, value: &str, masked: bool) -> Eye {
        if !masked {
            return Eye::default();
        }
        let now = ui.ctx().cumulative_pass_nr();
        let mut eye = ui
            .data(|d| d.get_temp::<Eye>(id))
            .filter(|eye| now <= eye.drawn + 1)
            .unwrap_or_default();
        eye.drawn = now;
        eye.emptied |= value.is_empty();
        eye.offered = eye.emptied && !value.is_empty();
        eye.open &= eye.offered;
        eye
    }
}

/// While a pairing code shows, asks the server every few seconds whether
/// it was approved.
fn poll_quick_connect(ui: &egui::Ui, f: &mut SourceForm, actions: &mut Vec<Action>) {
    if let QuickConnect::Waiting { secret, polled, .. } = &mut f.quick_connect {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(500));
        if polled.elapsed() >= std::time::Duration::from_secs(2) {
            *polled = std::time::Instant::now();
            actions.push(Action::QuickConnectPoll {
                address: f.address.clone(),
                secret: secret.clone(),
                insecure_tls: f.insecure_tls,
            });
        }
    }
}

/// Signing in with Quick Connect: get a code, wait for it, or done.
fn quick_connect_rows(r: &mut widgets::Rows, f: &mut SourceForm, actions: &mut Vec<Action>) {
    let state = f.quick_connect.clone();
    if let QuickConnect::Authorized { .. } = state {
        r.row(
            "Quick Connect",
            Some(tr!("quick-connect-authorized-desc")),
            |ui| {
                if widgets::button_sized(ui, None, tr!("common-clear"), Kind::Secondary, 36.0)
                    .clicked()
                {
                    f.quick_connect = QuickConnect::Idle;
                }
                ui.label(
                    RichText::new(format!(
                        "{}  {}",
                        icons::CHECK_CIRCLE,
                        tr!("quick-connect-authorized")
                    ))
                    .font(theme::font(Weight::SemiBold, 17.0))
                    .color(theme::OK),
                );
            },
        );
    } else if let QuickConnect::Waiting { code, .. } = state {
        r.row(
            tr!("quick-connect-code"),
            Some(tr!("quick-connect-code-desc")),
            |ui| {
                if widgets::button_sized(ui, None, tr!("common-cancel"), Kind::Secondary, 36.0)
                    .clicked()
                {
                    f.quick_connect = QuickConnect::Idle;
                }
                ui.label(RichText::new(tr!("quick-connect-waiting")).color(theme::TEXT_3));
                ui.spinner();
                let spaced: String = code
                    .chars()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                ui.label(
                    RichText::new(spaced)
                        .font(theme::font(Weight::Bold, 26.0))
                        .color(theme::ACCENT),
                );
            },
        );
    } else {
        let desc = if let QuickConnect::Failed(err) = &state {
            tr!("quick-connect-error", error = err.as_str())
        } else {
            tr!("quick-connect-desc").to_string()
        };
        let requesting = state == QuickConnect::Requesting;
        r.row("Quick Connect", Some(&desc), |ui| {
            let can_initiate = !f.address.trim().is_empty() && !requesting;
            if ui
                .add_enabled_ui(can_initiate, |ui| {
                    widgets::button(
                        ui,
                        Some(icons::KEY_RETURN),
                        tr!("quick-connect-get-code"),
                        Kind::Secondary,
                    )
                })
                .inner
                .clicked()
            {
                f.quick_connect = QuickConnect::Requesting;
                actions.push(Action::QuickConnectInitiate {
                    address: f.address.clone(),
                    insecure_tls: f.insecure_tls,
                });
            }
            if requesting {
                ui.label(RichText::new(tr!("settings-device-connecting")).color(theme::TEXT_3));
                ui.spinner();
            }
        });
    }
}

/// The PIN part of the edit form: set one, change it or take it away.
fn pin_rows(ui: &mut egui::Ui, v: &mut View, id: &str, name: &str, has_pin: bool) {
    ui.add_space(20.0);
    widgets::section_label(ui, tr!("pin-label"));
    ui.add_space(4.0);
    let desc = if has_pin {
        tr!("pin-section-locked-desc")
    } else {
        tr!("pin-section-desc")
    };
    widgets::rows(ui, |r| {
        r.row(
            if has_pin {
                tr!("sources-locked")
            } else {
                tr!("pin-none")
            },
            Some(desc),
            |ui| {
                let form = |set| PinForm {
                    source: id.to_string(),
                    name: name.to_string(),
                    set,
                    ..Default::default()
                };
                if has_pin {
                    if widgets::button_sized(
                        ui,
                        Some(icons::TRASH),
                        tr!("pin-remove"),
                        Kind::Danger,
                        44.0,
                    )
                    .clicked()
                    {
                        v.actions.push(Action::SetSourcePin {
                            source: id.to_string(),
                            pin: None,
                        });
                    }
                    if widgets::button_sized(ui, None, tr!("pin-change"), Kind::Secondary, 44.0)
                        .clicked()
                    {
                        v.state.pin_form = Some(form(true));
                    }
                } else if widgets::button_sized(
                    ui,
                    Some(icons::LOCK),
                    tr!("pin-set"),
                    Kind::Secondary,
                    44.0,
                )
                .clicked()
                {
                    v.state.pin_form = Some(form(true));
                }
            },
        );
    });
}

/// The form filled in from a saved source, to edit it.
pub fn edit_form(cfg: &SourceConfig) -> SourceForm {
    let mut f = SourceForm {
        editing: Some(cfg.clone()),
        kind: cfg.kind(),
        name: cfg.name().to_string(),
        use_quick_connect: false,
        library: cfg.share_library().unwrap_or_default(),
        ..SourceForm::default()
    };
    let mut creds = |c: &Option<Credentials>| {
        if let Some(c) = c {
            f.username = c.username.clone();
            f.password = c.password.clone();
        }
    };
    match cfg {
        SourceConfig::Local(c) => f.address = c.root.display().to_string(),
        SourceConfig::Library(c) => f.address = library_address(c),
        SourceConfig::Http(c) | SourceConfig::WebDav(c) => {
            creds(&c.credentials);
            f.address = c.url.clone();
            f.insecure_tls = c.insecure_tls;
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::Dlna(c) => {
            f.address = c.location.clone();
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::Plex(c) => {
            f.address = c.url.clone();
            f.insecure_tls = c.insecure_tls;
            f.parallel_downloads = c.parallel_downloads;
            f.folders_library = c.folders_library;
            f.plex.manual = c.auth.is_none();
            f.plex.token = c.access_token.clone();
            f.plex.connection = super::plex::ConnectionMode::from_config(c);
            f.plex.selected = Some(c.clone());
            f.plex.state = super::plex::LinkState::Connected;
        }
        SourceConfig::OneDrive(c) => {
            f.parallel_downloads = c.parallel_downloads;
            f.onedrive.client_id = c.client_id.clone();
            f.onedrive.selected = Some(c.clone());
            f.onedrive.state = super::onedrive::LinkState::Connected;
        }
        SourceConfig::DeoVr(c) | SourceConfig::HereSphere(c) => {
            creds(&c.credentials);
            f.address = c.url.clone();
            f.insecure_tls = c.insecure_tls;
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::Smb(c) => {
            creds(&c.credentials);
            f.address = fp_sources::smb::smb_url(&c.host, c.port, &c.share, &c.path);
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::Sftp(c) => {
            creds(&c.credentials);
            f.address = fp_sources::sftp::sftp_url(&c.host, c.port, &c.path);
            f.key_file = c
                .key_file
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            f.key_passphrase = c.key_passphrase.clone();
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::Nfs(c) => {
            f.address = fp_sources::nfs::nfs_url(&c.host, c.port, &c.export);
            f.nfs_uid = c.uid.map(|u| u.to_string()).unwrap_or_default();
            f.nfs_gid = c.gid.map(|g| g.to_string()).unwrap_or_default();
            f.parallel_downloads = c.parallel_downloads;
        }
        SourceConfig::MediaBrowser(c) => {
            creds(&c.credentials);
            f.address = c.url.clone();
            f.insecure_tls = c.insecure_tls;
            f.parallel_downloads = c.parallel_downloads;
            f.folders_library = c.folders_library;
            // Signed in with Quick Connect: kept until cleared.
            if c.credentials.is_none() {
                f.use_quick_connect = true;
                if let Some(token) = &c.access_token {
                    f.quick_connect = QuickConnect::Authorized {
                        token: token.clone(),
                        user_id: c.user_id.clone(),
                    };
                }
            }
        }
    }
    f
}

/// A library's folder as its form shows it: the path, or while its card is
/// out, the card's name and the folder on it.
fn library_address(c: &fp_sources::LibraryConfig) -> String {
    match fp_core::volume::resolve(&c.root()) {
        Some(path) => path.into_owned(),
        None => SourceConfig::Library(c.clone()).address(),
    }
}

/// What the form doesn't show, kept from the source being edited.
fn keep_hidden(mut new: SourceConfig, old: &SourceConfig) -> SourceConfig {
    match (&mut new, old) {
        (SourceConfig::DeoVr(n), SourceConfig::DeoVr(o))
        | (SourceConfig::HereSphere(n), SourceConfig::HereSphere(o)) => n.max_height = o.max_height,
        (SourceConfig::MediaBrowser(n), SourceConfig::MediaBrowser(o)) => {
            n.max_height = o.max_height;
        }
        // The same server keeps the key trusted for it.
        (SourceConfig::Sftp(n), SourceConfig::Sftp(o))
            if n.host.eq_ignore_ascii_case(&o.host)
                && n.port.unwrap_or(22) == o.port.unwrap_or(22) =>
        {
            n.host_key = o.host_key.clone();
        }
        _ => {}
    }
    new
}

/// An SFTP source's private key file, with the key files found on the
/// headset to pick from, and its passphrase.
fn key_rows(r: &mut widgets::Rows, f: &mut SourceForm) {
    let found = f.key_files.get_or_insert_with(|| {
        fp_sources::sftp::key_files()
            .into_iter()
            .map(|p| p.display().to_string())
            .collect()
    });
    let key_file = &mut f.key_file;
    r.row(
        tr!("source-key-file"),
        Some(tr!("source-key-file-desc")),
        |ui| {
            let hint = if cfg!(windows) {
                r"C:\Users\You\.ssh\id_ed25519"
            } else if fp_core::on_a_pc() {
                "/home/you/.ssh/id_ed25519"
            } else {
                "/home/steamos/.ssh/id_ed25519"
            };
            text_field(ui, key_file, hint, false);
        },
    );
    if !found.is_empty() {
        r.content(|ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                let home = fp_core::dirs::home()
                    .map(|h| h.to_string_lossy().into_owned())
                    .unwrap_or_default();
                for path in found.iter() {
                    let picked = *key_file == *path;
                    let label = match path.strip_prefix(&home) {
                        Some(rest) if !home.is_empty() => format!("~{rest}"),
                        _ => path.clone(),
                    };
                    if widgets::chip_icon(ui, Some(icons::KEY), &label, picked).clicked() {
                        *key_file = if picked { String::new() } else { path.clone() };
                    }
                }
            });
        });
    }
    let path = f.key_file.trim();
    if f.key_locked
        .as_ref()
        .is_none_or(|(checked, _)| checked != path)
    {
        let locked = (!path.is_empty())
            .then(|| fp_sources::sftp::key_is_locked(std::path::Path::new(path)))
            .flatten();
        f.key_locked = Some((path.to_string(), locked));
    }
    // A passphrase for a file that can't be read yet stays in view.
    let ask = match key_locked(f) {
        Some(locked) => locked,
        None => !path.is_empty() && !f.key_passphrase.is_empty(),
    };
    if ask {
        r.row(
            tr!("source-key-passphrase"),
            Some(tr!("source-key-passphrase-desc")),
            |ui| text_field(ui, &mut f.key_passphrase, "", true),
        );
    }
}

/// Whether the form's key file is password-protected, as last checked;
/// `None` when unknown.
fn key_locked(f: &SourceForm) -> Option<bool> {
    f.key_locked
        .as_ref()
        .filter(|(checked, _)| checked == f.key_file.trim())
        .and_then(|(_, locked)| *locked)
}

/// Builds a source configuration from the form, validating the address.
pub fn build_config(f: &SourceForm, id: String) -> Result<SourceConfig, String> {
    form_play_all_limit(f)?;
    if f.kind == SourceKind::Plex {
        return f
            .plex
            .selected
            .clone()
            .map(SourceConfig::Plex)
            .ok_or_else(|| tr!("plex-test-required").into());
    }
    if f.kind == SourceKind::OneDrive {
        return f
            .onedrive
            .selected
            .clone()
            .map(SourceConfig::OneDrive)
            .ok_or_else(|| tr!("onedrive-sign-in-required").into());
    }
    let address = f.address.trim().to_string();
    if address.is_empty() {
        return Err(tr!("source-error-no-address").into());
    }
    let credentials = (!f.username.trim().is_empty())
        .then(|| Credentials::new(f.username.trim(), f.password.clone()));
    let default_name = |a: &str| {
        let host = a.split("://").nth(1).unwrap_or(a);
        host.split(['/', ':']).next().unwrap_or(host).to_string()
    };
    let name = if f.name.trim().is_empty() {
        default_name(&address)
    } else {
        f.name.trim().to_string()
    };
    let http_url = |a: &str| -> Result<String, String> {
        let url = urlutil::with_http_scheme(a.trim_end_matches('/'));
        if urlutil::is_http_url(&url) {
            Ok(url)
        } else {
            Err(tr!("source-error-http").into())
        }
    };
    Ok(match f.kind {
        SourceKind::Local | SourceKind::Library => {
            let path = std::path::Path::new(&address);
            let name = if f.name.trim().is_empty() {
                crate::libraries::default_name(path)
            } else {
                f.name.trim().to_string()
            };
            // Unchanged: kept as it is, also while its card is out.
            if let Some(SourceConfig::Library(old)) = &f.editing
                && address == library_address(old)
            {
                return Ok(SourceConfig::Library(fp_sources::LibraryConfig {
                    name,
                    ..old.clone()
                }));
            }
            SourceConfig::Library(crate::libraries::config_for(id, name, path)?)
        }
        SourceKind::Http | SourceKind::WebDav => {
            let c = fp_sources::HttpConfig {
                id,
                name,
                url: http_url(&address)?,
                credentials,
                insecure_tls: f.insecure_tls,
                parallel_downloads: f.parallel_downloads,
                library: f.library,
            };
            if f.kind == SourceKind::Http {
                SourceConfig::Http(c)
            } else {
                SourceConfig::WebDav(c)
            }
        }
        SourceKind::DeoVr | SourceKind::HereSphere => {
            let c = fp_sources::FeedConfig {
                id,
                name,
                url: http_url(&address)?,
                credentials,
                insecure_tls: f.insecure_tls,
                parallel_downloads: f.parallel_downloads,
                max_height: None,
            };
            if f.kind == SourceKind::DeoVr {
                SourceConfig::DeoVr(c)
            } else {
                SourceConfig::HereSphere(c)
            }
        }
        SourceKind::Smb => {
            let rest = address
                .strip_prefix("smb://")
                .unwrap_or(&address)
                .trim_start_matches(['/', '\\'])
                .replace('\\', "/");
            let mut parts = rest.splitn(3, '/');
            let hostport = parts.next().unwrap_or_default().to_string();
            let share = parts.next().unwrap_or_default().to_string();
            let path = parts
                .next()
                .unwrap_or_default()
                .trim_end_matches('/')
                .to_string();
            // No share: the whole server, which lists its shares.
            if hostport.is_empty() {
                return Err(tr!("source-error-smb").into());
            }
            let (host, port) = match hostport.rsplit_once(':') {
                Some((h, p)) => (
                    h.to_string(),
                    Some(
                        p.parse::<u16>()
                            .map_err(|_| tr!("source-error-port").to_string())?,
                    ),
                ),
                None => (hostport, None),
            };
            SourceConfig::Smb(fp_sources::SmbConfig {
                id,
                name,
                host,
                port,
                share,
                path,
                credentials,
                parallel_downloads: f.parallel_downloads,
                library: f.library,
            })
        }
        SourceKind::Sftp => {
            let a = fp_sources::sftp::SftpAddress::parse(&address)
                .map_err(|_| tr!("source-error-sftp").to_string())?;
            // The user in the address when the field is left empty.
            let user = Some(f.username.trim().to_string())
                .filter(|u| !u.is_empty())
                .or(a.user)
                .ok_or_else(|| tr!("source-error-sftp-user").to_string())?;
            let key_file = Some(f.key_file.trim())
                .filter(|k| !k.is_empty())
                .map(std::path::PathBuf::from);
            if key_file.is_none() && f.password.is_empty() {
                return Err(tr!("source-error-sftp-sign-in").into());
            }
            let locked = key_locked(f);
            if locked == Some(true) && f.key_passphrase.is_empty() {
                return Err(tr!("source-error-key-passphrase").into());
            }
            SourceConfig::Sftp(fp_sources::SftpConfig {
                id,
                name: if f.name.trim().is_empty() {
                    a.host.clone()
                } else {
                    name
                },
                host: a.host,
                port: a.port,
                path: a.path,
                credentials: Some(Credentials::new(user, f.password.clone())),
                key_passphrase: if key_file.is_some() && locked != Some(false) {
                    f.key_passphrase.clone()
                } else {
                    String::new()
                },
                key_file,
                host_key: None,
                parallel_downloads: f.parallel_downloads,
                library: f.library,
            })
        }
        SourceKind::Nfs => {
            let loc = fp_sources::nfs::NfsLocation::parse(&if address.contains("://") {
                address.clone()
            } else {
                // `nas:/volume1/videos`, as mount and /etc/fstab write it.
                format!("nfs://{}", address.replacen(":/", "/", 1))
            })
            .map_err(|_| tr!("source-error-nfs").to_string())?;
            let id_field = |value: &str| -> Result<Option<u32>, String> {
                let value = value.trim();
                if value.is_empty() {
                    return Ok(None);
                }
                value
                    .parse()
                    .map(Some)
                    .map_err(|_| tr!("source-error-nfs-id").to_string())
            };
            SourceConfig::Nfs(fp_sources::NfsConfig {
                id,
                name,
                // `nfs://nas` is the whole server, `nfs://nas/` (and
                // `nas:/`) its export `/`.
                export: if loc.path.is_empty() && loc.export.is_none() {
                    String::new()
                } else {
                    format!("/{}", loc.path.join("/"))
                },
                host: loc.host,
                port: loc.port,
                uid: id_field(&f.nfs_uid)?,
                gid: id_field(&f.nfs_gid)?,
                parallel_downloads: f.parallel_downloads,
                library: f.library,
            })
        }
        SourceKind::MediaBrowser => {
            let (credentials, access_token, user_id) = if f.use_quick_connect {
                match &f.quick_connect {
                    QuickConnect::Authorized { token, user_id } => {
                        (None, Some(token.clone()), user_id.clone())
                    }
                    QuickConnect::Waiting { .. } => {
                        return Err(tr!("source-error-approve-code").into());
                    }
                    _ => return Err(tr!("source-error-get-code").into()),
                }
            } else if credentials.is_none() {
                return Err(tr!("source-error-credentials").into());
            } else {
                (credentials, None, None)
            };
            SourceConfig::MediaBrowser(fp_sources::MediaBrowserConfig {
                id,
                name,
                url: http_url(&address)?,
                credentials,
                insecure_tls: f.insecure_tls,
                parallel_downloads: f.parallel_downloads,
                folders_library: f.folders_library,
                max_height: None,
                access_token,
                user_id,
            })
        }
        SourceKind::Plex => return Err(tr!("plex-test-required").into()),
        SourceKind::OneDrive => return Err(tr!("onedrive-sign-in-required").into()),
        SourceKind::Dlna => {
            let Some(SourceConfig::Dlna(old)) = &f.editing else {
                return Err(tr!("source-error-pick-server").into());
            };
            // A device description is a resource URL, not a server root;
            // keep its trailing slash and query exactly as entered.
            let location = urlutil::with_http_scheme(&address);
            if !urlutil::is_http_url(&location) || urlutil::split_credentials(&location).is_err() {
                return Err(tr!("source-error-http").into());
            }
            let mut config = old.clone();
            config.name = name;
            config.parallel_downloads = f.parallel_downloads;
            if location != old.location {
                config.location = location;
                config.control_url = None;
                config.service_type = None;
            }
            SourceConfig::Dlna(config)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Paints a password field, as it stands in a panel of its own; returns
    /// what it shows.
    fn painted(ctx: &egui::Context, value: &mut String, click: Option<egui::Pos2>) -> String {
        let button = |pressed| egui::Event::PointerButton {
            pos: click.unwrap_or_default(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let mut shown = String::new();
        let steps = match click {
            Some(at) => vec![
                vec![egui::Event::PointerMoved(at)],
                vec![button(true)],
                vec![button(false)],
                vec![],
            ],
            None => vec![vec![]],
        };
        for events in steps {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(600.0, 100.0),
                )),
                events,
                ..Default::default()
            };
            let out = ctx.run(input, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ctx, |ui| text_field(ui, value, "", true));
            });
            shown = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => Some(t.galley.text().to_string()),
                    _ => None,
                })
                .collect();
        }
        shown
    }

    #[test]
    fn the_eye_shows_a_typed_password_and_never_a_saved_one() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let on_eye = Some(egui::pos2(484.0 - 24.0, 20.0));
        // Made at run time, for code scanning.
        let typed = std::process::id().to_string();
        let saved = format!("saved{typed}");

        let mut value = saved.clone();
        let shown = painted(&ctx, &mut value, on_eye);
        assert!(!shown.contains(icons::EYE) && !shown.contains(&saved));
        value.push('x');
        let shown = painted(&ctx, &mut value, on_eye);
        assert!(!shown.contains(icons::EYE), "still holds the saved one");

        value.clear();
        assert!(!painted(&ctx, &mut value, None).contains(icons::EYE));
        value = typed.clone();
        let shown = painted(&ctx, &mut value, None);
        assert!(shown.contains(icons::EYE) && !shown.contains(&typed));
        assert!(painted(&ctx, &mut value, on_eye).contains(&typed));
        assert!(!painted(&ctx, &mut value, on_eye).contains(&typed));

        // Shown, then the page is left and opened again: hidden, and as
        // saved as any other.
        assert!(painted(&ctx, &mut value, on_eye).contains(&typed));
        let _ = ctx.run(egui::RawInput::default(), |_| {});
        let shown = painted(&ctx, &mut value, None);
        assert!(!shown.contains(icons::EYE) && !shown.contains(&typed));
    }

    #[test]
    fn editing_dlna_keeps_identity_and_refreshes_control_after_an_address_change() {
        let saved = fp_sources::DlnaConfig {
            id: "living-room".into(),
            name: "Living room".into(),
            location: "http://old.example:8200/description/".into(),
            control_url: Some("http://old.example:8200/control/content".into()),
            service_type: Some("urn:schemas-upnp-org:service:ContentDirectory:1".into()),
            parallel_downloads: false,
        };
        let mut form = edit_form(&SourceConfig::Dlna(saved.clone()));
        assert_eq!(form.address, saved.location);
        form.name = "  Media server  ".into();
        let renamed = build_config(&form, "unused-new-id".into()).unwrap();
        assert_eq!(
            renamed,
            SourceConfig::Dlna(fp_sources::DlnaConfig {
                name: "Media server".into(),
                ..saved.clone()
            })
        );

        form.address = " https://new.example:8443/device.xml?instance=2 ".into();
        assert_eq!(
            build_config(&form, "unused-new-id".into()).unwrap(),
            SourceConfig::Dlna(fp_sources::DlnaConfig {
                id: saved.id.clone(),
                name: "Media server".into(),
                location: "https://new.example:8443/device.xml?instance=2".into(),
                control_url: None,
                service_type: None,
                parallel_downloads: false,
            })
        );
        for address in ["", "ftp://new.example/device.xml", "http://"] {
            form.address = address.into();
            assert!(build_config(&form, saved.id.clone()).is_err(), "{address}");
        }

        // Adding still goes through discovery rather than this edit form.
        form.address = "http://new.example/device.xml".into();
        form.editing = None;
        assert!(build_config(&form, "new-server".into()).is_err());
    }

    #[test]
    fn editing_a_linked_plex_source_keeps_code_sign_in_without_a_device_key() {
        let mut cfg = fp_sources::PlexConfig {
            id: "plex".into(),
            name: "Plex".into(),
            url: "https://server.plex.direct:32400".into(),
            machine_identifier: "machine".into(),
            access_token: "server-token".into(),
            connections: Vec::new(),
            auth: Some(fp_sources::plex::auth::PlexCredentials::manual(
                "account-token".into(),
                "linked-client".into(),
            )),
            insecure_tls: false,
            parallel_downloads: false,
            folders_library: false,
            max_height: None,
            local_only: false,
            allow_relay: true,
        };
        let saved = SourceConfig::Plex(cfg.clone());
        let form = edit_form(&saved);
        assert!(!form.plex.manual);
        assert!(matches!(
            form.plex.state,
            super::super::plex::LinkState::Connected
        ));
        assert_eq!(form.plex.selected.as_ref(), Some(&cfg));
        assert_eq!(form.editing.as_ref(), Some(&saved));

        cfg.auth = None;
        assert!(edit_form(&SourceConfig::Plex(cfg)).plex.manual);
    }

    #[test]
    fn form_validation() {
        let mut f = SourceForm {
            kind: SourceKind::Smb,
            address: "smb://nas:1445/videos/vr".into(),
            ..Default::default()
        };
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Smb(c) => {
                assert_eq!(
                    (c.host.as_str(), c.port, c.share.as_str(), c.path.as_str()),
                    ("nas", Some(1445), "videos", "vr")
                );
                assert_eq!(c.name, "nas");
            }
            other => panic!("{other:?}"),
        }
        // The whole server, by address or as Windows writes it.
        for address in ["smb://192.168.0.10/", "smb://192.168.0.10", "\\\\nas"] {
            f.address = address.into();
            match build_config(&f, "x".into()).unwrap() {
                SourceConfig::Smb(c) => {
                    assert!(c.share.is_empty() && c.path.is_empty(), "{address}: {c:?}");
                    assert!(!c.host.is_empty(), "{address}");
                }
                other => panic!("{other:?}"),
            }
        }
        f.address = "smb://".into();
        assert!(build_config(&f, "x".into()).is_err());
        // NFS, as a URL or as mount writes it, with optional IDs.
        f.kind = SourceKind::Nfs;
        for address in [
            "nfs://nas:2049/volume1/My%20Videos/",
            "nas:/volume1/My Videos",
        ] {
            f.address = address.into();
            match build_config(&f, "x".into()).unwrap() {
                SourceConfig::Nfs(c) => {
                    assert_eq!(c.host, "nas", "{address}");
                    assert_eq!(c.export, "/volume1/My Videos", "{address}");
                    assert_eq!((c.uid, c.gid), (None, None));
                    assert_eq!(c.name, "nas");
                }
                other => panic!("{other:?}"),
            }
        }
        // `nfs://nas/` and `nas:/` are the export `/`, `nfs://nas` the
        // whole server; each shows again as it was typed.
        for (address, export, shown) in [
            ("nfs://nas/", "/", "nfs://nas/"),
            ("nas:/", "/", "nfs://nas/"),
            ("nfs://nas", "", "nfs://nas"),
        ] {
            f.address = address.into();
            match build_config(&f, "x".into()).unwrap() {
                SourceConfig::Nfs(c) => {
                    assert_eq!(c.export, export, "{address}");
                    assert_eq!(edit_form(&SourceConfig::Nfs(c)).address, shown);
                }
                other => panic!("{other:?}"),
            }
        }
        f.address = "nfs://nas".into();
        f.nfs_uid = "1026".into();
        f.nfs_gid = "100".into();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Nfs(c) => {
                assert!(c.export.is_empty());
                assert_eq!((c.uid, c.gid), (Some(1026), Some(100)));
                let form = edit_form(&SourceConfig::Nfs(c.clone()));
                assert_eq!(form.address, "nfs://nas");
                assert_eq!(
                    (form.nfs_uid.as_str(), form.nfs_gid.as_str()),
                    ("1026", "100")
                );
            }
            other => panic!("{other:?}"),
        }
        f.nfs_uid = "me".into();
        assert!(build_config(&f, "x".into()).is_err());
        f.nfs_uid.clear();
        f.nfs_gid.clear();
        f.address = "nfs://".into();
        assert!(build_config(&f, "x".into()).is_err());

        // SFTP: the user from the address, and a password or a key file.
        let mut f = SourceForm {
            kind: SourceKind::Sftp,
            address: "sftp://me@pc.local:2222/~/Videos".into(),
            ..Default::default()
        };
        assert!(build_config(&f, "x".into()).is_err(), "no way to sign in");
        f.key_file = "/home/steamos/.ssh/desktop.ppk".into();
        f.key_passphrase = "words".into();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Sftp(c) => {
                assert_eq!(
                    (c.host.as_str(), c.port, c.path.as_str(), c.name.as_str()),
                    ("pc.local", Some(2222), "~/Videos", "pc.local")
                );
                assert_eq!(c.credentials.unwrap().username, "me");
                assert_eq!(c.key_passphrase, "words");
            }
            other => panic!("{other:?}"),
        }
        // A password-protected key needs its passphrase; an open one keeps none.
        let path = f.key_file.clone();
        f.key_locked = Some((path.clone(), Some(true)));
        f.key_passphrase.clear();
        assert!(build_config(&f, "x".into()).is_err(), "no passphrase");
        f.key_locked = Some((path, Some(false)));
        f.key_passphrase = "words".into();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Sftp(c) => assert!(c.key_passphrase.is_empty()),
            other => panic!("{other:?}"),
        }
        f.address = "sftp://pc.local/".into();
        assert!(build_config(&f, "x".into()).is_err(), "no user");
        f.username = "you".into();
        f.key_file.clear();
        // Not a literal: CodeQL reports literal passwords, even in tests.
        f.password = std::process::id().to_string();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Sftp(c) => {
                assert!(c.key_file.is_none() && c.key_passphrase.is_empty());
                assert_eq!(c.path, "");
            }
            other => panic!("{other:?}"),
        }
        f.kind = SourceKind::DeoVr;
        f.address = "192.168.1.5:9999/deovr".into();
        f.username = "me".into();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::DeoVr(c) => {
                assert_eq!(c.url, "http://192.168.1.5:9999/deovr");
                assert!(c.credentials.is_some());
            }
            other => panic!("{other:?}"),
        }
        f.kind = SourceKind::Library;
        f.address = "relative/path".into();
        assert!(build_config(&f, "x".into()).is_err());
        let dir = std::env::temp_dir();
        f.address = dir.join("fpx-no-such-folder").display().to_string();
        assert!(build_config(&f, "x".into()).is_err(), "no such folder");
        f.address = dir.display().to_string();
        f.name.clear();
        match build_config(&f, "x".into()).unwrap() {
            SourceConfig::Library(c) => {
                assert_eq!((c.folder.as_path(), c.card), (dir.as_path(), None));
                assert_eq!(c.name, dir.file_name().unwrap().to_string_lossy());
            }
            other => panic!("{other:?}"),
        }

        // MediaBrowser validation
        f.kind = SourceKind::MediaBrowser;
        f.address = "192.168.1.10:8096/".into();
        f.username.clear();
        f.password.clear();
        f.quick_connect = QuickConnect::Idle;
        assert!(build_config(&f, "mb-1".into()).is_err());

        f.quick_connect = QuickConnect::Authorized {
            token: "tok_abc".into(),
            user_id: Some("user_123".into()),
        };
        match build_config(&f, "mb-1".into()).unwrap() {
            SourceConfig::MediaBrowser(c) => {
                assert_eq!(c.url, "http://192.168.1.10:8096");
                assert_eq!(c.name, "192.168.1.10");
                assert_eq!(c.access_token.as_deref(), Some("tok_abc"));
                assert_eq!(c.user_id.as_deref(), Some("user_123"));
                assert!(c.credentials.is_none());
            }
            other => panic!("{other:?}"),
        }

        // MediaBrowser with username/password
        f.use_quick_connect = false;
        f.quick_connect = QuickConnect::Idle;
        assert!(build_config(&f, "mb-2".into()).is_err());
        f.username = "alice".into();
        f.password = "hunter2".into();
        match build_config(&f, "mb-2".into()).unwrap() {
            SourceConfig::MediaBrowser(c) => {
                assert_eq!(c.url, "http://192.168.1.10:8096");
                assert!(c.credentials.is_some());
                assert!(c.access_token.is_none());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn editing_gives_back_what_was_saved() {
        use fp_sources::{FeedConfig, HttpConfig, MediaBrowserConfig, SmbConfig};
        let creds = Some(Credentials::new("bob", "pw"));
        let saved = [
            SourceConfig::Smb(SmbConfig {
                id: "s".into(),
                name: "NAS".into(),
                host: "nas".into(),
                port: Some(1445),
                share: "videos".into(),
                path: "vr".into(),
                credentials: creds.clone(),
                parallel_downloads: false,
                library: true,
            }),
            SourceConfig::WebDav(HttpConfig {
                id: "w".into(),
                name: "Cloud".into(),
                url: "https://nas/dav".into(),
                credentials: creds.clone(),
                insecure_tls: true,
                parallel_downloads: false,
                library: true,
            }),
            SourceConfig::DeoVr(FeedConfig {
                id: "d".into(),
                name: "Feed".into(),
                url: "http://x:9999/deovr".into(),
                credentials: None,
                insecure_tls: false,
                parallel_downloads: false,
                max_height: Some(2160),
            }),
            SourceConfig::MediaBrowser(MediaBrowserConfig {
                id: "j".into(),
                name: "Jellyfin".into(),
                url: "http://jf:8096".into(),
                credentials: None,
                insecure_tls: false,
                parallel_downloads: false,
                folders_library: false,
                max_height: None,
                access_token: Some("tok".into()),
                user_id: Some("u".into()),
            }),
            SourceConfig::Library(fp_sources::LibraryConfig {
                id: "l".into(),
                name: "Private".into(),
                folder: "/home/deck/Private".into(),
                card: None,
            }),
            // On a card that is out.
            SourceConfig::Library(fp_sources::LibraryConfig {
                id: "c".into(),
                name: "Clips".into(),
                folder: "Clips".into(),
                card: Some(fp_sources::CardRef {
                    id: "0000-0000".into(),
                    label: "SDCARD".into(),
                }),
            }),
        ];
        for c in saved {
            let f = edit_form(&c);
            assert_eq!(f.editing.as_ref(), Some(&c));
            let back = build_config(&f, c.id().into()).map(|n| keep_hidden(n, &c));
            assert_eq!(back.as_ref(), Ok(&c), "{c:?}");
        }
    }
}
