//! Crash reports and diagnostics. When the last run crashed (its log has a
//! panic or a fatal signal, see [`crate::logger`]), the next start asks
//! whether to send a report; Send diagnostics in Settings › About sends one
//! about any problem the user describes. Nothing is sent unless the user
//! chooses to, and then only [`Report::text`], which they can read first:
//! the versions, and the logs with the names of videos, paths and server
//! addresses replaced.

use fp_sources::urlutil::last_segment;
use std::collections::HashMap;

/// The relay that files reports as issues in a private GitHub repository
/// (tools/crash-relay; DEVELOPMENT.md sets it up). Without one, nobody is
/// asked: this fork has none, and its crashes and diagnostics are not the
/// original project's to sort out.
pub const REPORT_URL: Option<&str> = None;

/// How much of the log a report carries: its start (versions, devices,
/// decoders) and its end, where the crash is.
const LOG_HEAD: usize = 8 * 1024;
const LOG_TAIL: usize = 40 * 1024;

/// Diagnostics share the room (the relay keeps 60000 characters) between
/// this session's log, the end of the one before, where a hang the user
/// quit is, and the settings.
const DIAGNOSTICS_LOG_HEAD: usize = 6 * 1024;
const DIAGNOSTICS_LOG_TAIL: usize = 30 * 1024;
const PREVIOUS_LOG_TAIL: usize = 10 * 1024;
const SETTINGS_MAX: usize = 8 * 1024;
/// What the user may write about what went wrong.
pub const WORDS_MAX: usize = 1500;

/// What a report is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Crash,
    /// A problem the user describes.
    Diagnostics,
}

/// A crash report or diagnostics, ready to show and to send.
#[derive(Clone, Debug)]
pub struct Report {
    pub kind: Kind,
    /// What happened: the panic or the signal, or the start of what the
    /// user wrote.
    pub summary: String,
    /// Everything that is sent, as the user reads it.
    pub text: String,
}

/// Names a report must not show, by what they stand for.
#[derive(Clone, Debug, Default)]
pub struct Private {
    /// Videos' titles and locations.
    pub videos: Vec<String>,
    /// What sources were set up with: names, addresses, users, passwords.
    pub servers: Vec<String>,
    /// Folders and devices on the headset.
    pub local: Vec<String>,
}

impl Private {
    /// Every video in the library (hidden ones too), every source and the
    /// folders and devices in the settings.
    pub fn gather(
        library: &fp_library::Library,
        sources: &[fp_sources::SourceConfig],
        settings: &crate::settings::Settings,
    ) -> Private {
        let mut p = Private::default();
        for (title, location) in library.names().unwrap_or_default() {
            p.videos.push(title);
            p.videos.push(location);
        }
        for s in sources {
            leaves(&serde_json::to_value(s).unwrap_or_default(), &mut p.servers);
        }
        leaves(
            &serde_json::to_value((
                &settings.haptic_devices,
                &settings.audio_output,
                &settings.cast_devices,
            ))
            .unwrap_or_default(),
            &mut p.local,
        );
        if let Some(home) = fp_core::dirs::home() {
            let path = home.to_string_lossy().into_owned();
            p.local.push(fp_core::local::normal(&path).into_owned());
            p.local.push(path);
        }
        p
    }
}

/// The strings in a JSON value, but for the names of variants.
fn leaves(v: &serde_json::Value, out: &mut Vec<String>) {
    match v {
        serde_json::Value::String(s) => out.push(s.clone()),
        serde_json::Value::Array(a) => a.iter().for_each(|v| leaves(v, out)),
        serde_json::Value::Object(o) => o
            .iter()
            .filter(|(k, _)| !matches!(k.as_str(), "type" | "kind"))
            .for_each(|(_, v)| leaves(v, out)),
        _ => {}
    }
}

impl Report {
    /// The report on the run that wrote `log`, if it crashed. `system`
    /// describes the headset.
    pub fn from_log(log: &str, private: &Private, system: &str) -> Option<Report> {
        let summary = what_happened(log)?;
        let mut scrub = Scrubber::new(private);
        let summary = scrub.text(&summary);
        let log = scrub.text(&shorten(log, LOG_HEAD, LOG_TAIL));
        let text = format!(
            "FramePlayerX {}\n{system}\n\nWhat happened: {summary}\n\nLog of that session:\n{log}",
            env!("CARGO_PKG_VERSION")
        );
        Some(Report {
            kind: Kind::Crash,
            summary,
            text,
        })
    }

    /// What the relay is sent.
    pub fn body(&self) -> Vec<u8> {
        serde_json::json!({
            "app": "frameplayerx",
            "kind": match self.kind {
                Kind::Crash => "crash",
                Kind::Diagnostics => "diagnostics",
            },
            "version": env!("CARGO_PKG_VERSION"),
            "summary": self.summary,
            "text": self.text,
        })
        .to_string()
        .into_bytes()
    }
}

/// What diagnostics hold besides the user's words, as the app tells it.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    /// [`system`].
    pub system: String,
    /// What Settings › About lists under This headset.
    pub about: Vec<(String, String)>,
    /// The kinds of the sources set up.
    pub sources: Vec<String>,
    /// What Stream info shows for the open video, if one is.
    pub video: Option<String>,
    /// The settings file, as JSON.
    pub settings: String,
    /// This session's log, and the one before.
    pub log: String,
    pub previous_log: String,
}

/// Diagnostics gathered, their names already hidden, waiting for what the
/// user writes: [`Diagnostics::report`] hides the names in that the same
/// way, a name the logs have getting the same placeholder.
pub struct Diagnostics {
    scrub: Scrubber,
    /// Everything after what went wrong.
    facts: String,
}

impl Diagnostics {
    /// Hides every name in `facts`, which takes a moment with a big library.
    pub fn gather(facts: &Facts, private: &Private) -> Diagnostics {
        let mut text = format!("{}\n", facts.system);
        for (k, v) in &facts.about {
            text += &format!("{k}: {v}\n");
        }
        let sources = if facts.sources.is_empty() {
            "none".to_string()
        } else {
            facts.sources.join(", ")
        };
        text += &format!("Sources: {sources}\n");
        if let Some(video) = &facts.video {
            text += &format!("\nThe open video:\n{video}\n");
        }
        text += &format!(
            "\nSettings:\n{}\n",
            shorten(&facts.settings, SETTINGS_MAX, 0)
        );
        if !facts.previous_log.is_empty() {
            text += &format!(
                "\nThe end of the session before:\n{}\n",
                shorten(&facts.previous_log, 0, PREVIOUS_LOG_TAIL)
            );
        }
        text += &format!(
            "\nLog of this session:\n{}",
            shorten(&facts.log, DIAGNOSTICS_LOG_HEAD, DIAGNOSTICS_LOG_TAIL)
        );
        let mut scrub = Scrubber::new(private);
        let facts = scrub.text(&text);
        Diagnostics { scrub, facts }
    }

    /// The report, with `words` on what went wrong.
    pub fn report(&mut self, words: &str) -> Report {
        let words = self.scrub.text(words.trim());
        let first = words.lines().next().unwrap_or_default();
        let summary = match first.char_indices().nth(80) {
            Some((i, _)) => format!("{}…", &first[..i]),
            None => first.to_string(),
        };
        let text = format!(
            "FramePlayerX {}\n\nWhat went wrong: {words}\n\n{}",
            env!("CARGO_PKG_VERSION"),
            self.facts
        );
        Report {
            kind: Kind::Diagnostics,
            summary,
            text,
        }
    }
}

/// The PC's system, for the report.
#[cfg(windows)]
pub fn system() -> String {
    format!("System: {}", crate::win::system::describe())
}

/// The headset's system, for the report.
#[cfg(not(windows))]
pub fn system() -> String {
    let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let field = |key: &str| {
        release.lines().find_map(|l| {
            let v = l.strip_prefix(key)?.strip_prefix('=')?;
            Some(v.trim_matches('"').to_string())
        })
    };
    let read = |path: &str| {
        std::fs::read_to_string(path)
            .unwrap_or_default()
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .to_string()
    };
    let mut s = format!(
        "System: {}",
        field("PRETTY_NAME").unwrap_or_else(|| std::env::consts::OS.into())
    );
    if let Some(build) = field("BUILD_ID").or_else(|| field("VERSION_ID")) {
        s += &format!(" (build {build})");
    }
    s += &format!(
        ", kernel {}, {}",
        read("/proc/sys/kernel/osrelease"),
        std::env::consts::ARCH
    );
    let model = read("/proc/device-tree/model");
    let model = if model.is_empty() {
        read("/sys/class/dmi/id/product_name")
    } else {
        model
    };
    if !model.is_empty() {
        s += &format!(", {model}");
    }
    s
}

/// The panic, else the fatal signal, in the log.
fn what_happened(log: &str) -> Option<String> {
    let lines: Vec<&str> = log.lines().collect();
    if let Some(i) = lines.iter().rposition(|l| l.contains(" panicked at ")) {
        // "1.234 [ERROR] frameplayerx::logger: thread main panicked at a.rs:1:2:",
        // then the message.
        let head = lines[i].split_once("] ").map_or(lines[i], |(_, rest)| rest);
        let head = head.split_once(": ").map_or(head, |(_, rest)| rest);
        let message = lines.get(i + 1).map_or("", |l| l.trim());
        return Some(format!("{} {message}", head.trim_end_matches(':')));
    }
    let line = lines
        .iter()
        .rev()
        .find(|l| l.contains("[FATAL] crashed with "))?;
    let code = line.rsplit(' ').next()?.trim();
    if line.contains(" exception ") {
        let name = match code {
            "c0000005" => "access violation",
            "c00000fd" => "stack overflow",
            "c0000409" => "abort",
            "c000001d" => "illegal instruction",
            _ => "fatal exception",
        };
        return Some(format!("exception {code} ({name})"));
    }
    // Linux's numbers: Windows has exceptions instead.
    let signal: i32 = code.parse().ok()?;
    let name = match signal {
        11 => "segmentation fault",
        7 => "bus error",
        4 => "illegal instruction",
        8 => "arithmetic error",
        6 => "abort",
        _ => "fatal signal",
    };
    Some(format!("signal {signal} ({name})"))
}

/// A log's first `head` and last `tail` bytes, at line breaks.
fn shorten(log: &str, head: usize, tail: usize) -> String {
    if log.len() <= head + tail {
        return log.to_string();
    }
    let mut head = head;
    while !log.is_char_boundary(head) {
        head -= 1;
    }
    let head = log[..head].rfind('\n').map_or(head, |i| i + 1);
    let mut tail = log.len() - tail;
    while !log.is_char_boundary(tail) {
        tail += 1;
    }
    let tail = log[tail..].find('\n').map_or(tail, |i| tail + i + 1);
    format!("{}…\n{}", &log[..head], &log[tail..])
}

/// Video, subtitle, script and picture files, by extension.
const PRIVATE_EXTENSIONS: &[&str] = &[
    "mp4",
    "m4v",
    "mkv",
    "webm",
    "avi",
    "mov",
    "wmv",
    "flv",
    "ts",
    "m2ts",
    "mts",
    "ssif",
    "iso",
    "mpg",
    "mpeg",
    "3gp",
    "srt",
    "ass",
    "ssa",
    "vtt",
    "sup",
    "sub",
    "funscript",
    "jpg",
    "jpeg",
    "png",
    "webp",
];

/// Where people's own files are.
const PRIVATE_ROOTS: &[&str] = &[
    "/home/",
    "/var/home/",
    "/run/media/",
    "/media/",
    "/mnt/",
    "/tmp/",
    "/storage/",
    "/sdcard/",
    "~/",
];

/// `C:\Films\a.mkv`, `C:/Films/a.mkv` or `\\nas\films`.
fn is_windows_path(word: &str) -> bool {
    matches!(word.as_bytes(), [d, b':', b'/' | b'\\', ..] if d.is_ascii_alphabetic())
        || word.starts_with(r"\\")
}

/// The words placeholders are made of: a name inside one of them would be
/// replaced in the placeholders too.
const PLACEHOLDER_WORDS: &str = "video server local address file path";

/// Replaces private names with placeholders, the same name with the same
/// one: the names it was given, then addresses, paths and media files.
struct Scrubber {
    /// Names, longest first, and what they stand for.
    known: Vec<(String, &'static str)>,
    given: HashMap<String, String>,
    counts: HashMap<&'static str, usize>,
}

impl Scrubber {
    fn new(p: &Private) -> Scrubber {
        let mut known = Vec::new();
        let mut add = |name: &str, kind: &'static str| {
            let name = name.trim();
            // Short or numberless names would replace ordinary words.
            if name.chars().count() >= 4
                && (name.chars().any(char::is_alphabetic) || is_ip(name) || is_mac(name))
                && !PLACEHOLDER_WORDS.contains(name)
            {
                known.push((name.to_string(), kind));
            }
        };
        for v in &p.videos {
            add(v, "video");
            let file = last_segment(v);
            add(&file, "video");
            let stem = file.rsplit_once('.').map_or(&*file, |(stem, _)| stem);
            add(stem, "video");
            // As the interface shows it, which is how people write it.
            add(&crate::ui::widgets::display_title(stem), "video");
        }
        for s in &p.servers {
            add(s, "server");
            if let Some(host) = host(s) {
                add(host, "server");
            }
        }
        for l in &p.local {
            add(l, "local");
        }
        known.sort_by(|a, b| b.0.len().cmp(&a.0.len()).then_with(|| a.0.cmp(&b.0)));
        known.dedup_by(|a, b| a.0 == b.0);
        Scrubber {
            known,
            given: HashMap::new(),
            counts: HashMap::new(),
        }
    }

    fn placeholder(&mut self, kind: &'static str, value: &str) -> String {
        if let Some(p) = self.given.get(value) {
            return p.clone();
        }
        let n = self.counts.entry(kind).or_default();
        *n += 1;
        let p = format!("<{kind} {n}>");
        self.given.insert(value.to_string(), p.clone());
        p
    }

    fn text(&mut self, s: &str) -> String {
        let mut out = s.to_string();
        let known = std::mem::take(&mut self.known);
        for (name, kind) in &known {
            if out.contains(name.as_str()) {
                let p = self.placeholder(kind, name);
                out = out.replace(name.as_str(), &p);
            }
        }
        self.known = known;
        let mut result = String::with_capacity(out.len());
        for piece in out.split_inclusive(char::is_whitespace) {
            let token = piece.trim_end_matches(char::is_whitespace);
            result += &self.token(token);
            result += &piece[token.len()..];
        }
        result
    }

    /// One word: an address, a path or a media file becomes a placeholder,
    /// the quotes and punctuation round it stay.
    fn token(&mut self, token: &str) -> String {
        let start = token
            .find(|c: char| !matches!(c, '"' | '\'' | '(' | '[' | '`'))
            .unwrap_or(token.len());
        let end = token
            .trim_end_matches(['"', '\'', ')', ']', ',', ';', ':', '.', '`'])
            .len()
            .max(start);
        let word = &token[start..end];
        let kind = if word.contains(['<', '>']) {
            // Part of a placeholder already.
            return token.to_string();
        } else if word.contains("://") || is_ip(word) || is_email(word) {
            "address"
        } else if PRIVATE_ROOTS.iter().any(|r| word.starts_with(r)) || is_windows_path(word) {
            "path"
        } else if word
            .rsplit_once('.')
            .is_some_and(|(_, ext)| PRIVATE_EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
        {
            "file"
        } else {
            return token.to_string();
        };
        let p = self.placeholder(kind, word);
        format!("{}{p}{}", &token[..start], &token[end..])
    }
}

/// The host of a URL.
fn host(url: &str) -> Option<&str> {
    let rest = url.split_once("://")?.1;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit_once('@').map_or(authority, |(_, h)| h);
    Some(host.rsplit_once(':').map_or(host, |(h, _)| h))
}

/// An IPv4 address, with or without a port.
fn is_ip(word: &str) -> bool {
    let ip = word.split_once(':').map_or(word, |(ip, _)| ip);
    let parts: Vec<&str> = ip.split('.').collect();
    parts.len() == 4
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 3 && p.parse::<u8>().is_ok())
}

/// A network adapter's address.
fn is_mac(word: &str) -> bool {
    word.split(':').count() == 6
        && word
            .split(':')
            .all(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_hexdigit()))
}

fn is_email(word: &str) -> bool {
    word.split_once('@')
        .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "\
    0.012 [INFO ] frameplayerx: FramePlayerX 1.0.0 on SteamOS
    0.500 [INFO ] fp_sources::mediabrowser: signed in to http://alice:hunter22@jf.lan:8096 as alice
    2.100 [INFO ] frameplayerx::playback: opening /home/deck/Videos/Garden Party_FLAT.webm
    2.300 [INFO ] frameplayerx::playback: format Flat mono (from the file name), 1920x1080
    2.310 [WARN ] frameplayerx::playback: Garden Party_FLAT.webm: no hardware decoder, decoding with vp9
    3.000 [INFO ] fp_media: reading from 192.168.1.20:8096 for Holiday Trip
";

    fn private() -> Private {
        Private {
            videos: vec![
                "Garden Party".into(),
                "/home/deck/Videos/Garden Party_FLAT.webm".into(),
                "Holiday Trip".into(),
                "mb:http://jf.lan:8096#item=42".into(),
            ],
            servers: vec![
                "My Jellyfin".into(),
                "http://jf.lan:8096".into(),
                "alice".into(),
                "hunter22".into(),
            ],
            local: vec!["/home/deck/Videos".into()],
        }
    }

    #[test]
    fn only_a_crashed_run_has_a_report() {
        assert!(Report::from_log(LOG, &private(), "System: test").is_none());
    }

    #[test]
    fn a_panic_says_where_and_why() {
        let log = format!(
            "{LOG}    6.000 [ERROR] frameplayerx::logger: thread decoder panicked at crates/fp-media/src/decode.rs:120:9:\n\
             index out of bounds\n   0: frameplayerx::logger::init::{{closure#0}}\n"
        );
        let r = Report::from_log(&log, &private(), "System: test").unwrap();
        assert_eq!(
            r.summary,
            "thread decoder panicked at crates/fp-media/src/decode.rs:120:9 index out of bounds"
        );
        assert!(r.text.contains("decode.rs:120:9"));
    }

    #[test]
    fn a_signal_is_named() {
        let log = format!("{LOG}          [FATAL] crashed with signal 11\n");
        let r = Report::from_log(&log, &private(), "System: test").unwrap();
        assert_eq!(r.summary, "signal 11 (segmentation fault)");
    }

    #[test]
    fn names_paths_and_addresses_are_replaced() {
        let log = format!("{LOG}          [FATAL] crashed with signal 11\n");
        let r = Report::from_log(&log, &private(), "System: test").unwrap();
        for hidden in [
            "Garden",
            "Holiday",
            "alice",
            "hunter22",
            "jf.lan",
            "192.168",
            "/home/deck",
        ] {
            assert!(!r.text.contains(hidden), "{hidden} is in the report");
        }
        // What tells a crash apart stays.
        for kept in [
            "1920x1080",
            "decoding with vp9",
            "Flat mono",
            "FramePlayerX 1.0.0",
        ] {
            assert!(r.text.contains(kept), "{kept} missing from\n{}", r.text);
        }
    }

    #[test]
    fn the_same_name_gets_the_same_placeholder() {
        let mut s = Scrubber::new(&private());
        assert_eq!(
            s.text("Holiday Trip, again Holiday Trip"),
            "<video 1>, again <video 1>"
        );
        assert_eq!(s.text("then Holiday Trip.mkv"), "then <video 1>.mkv");
        assert_eq!(
            s.text("\"/home/deck/Other.mp4\" Clip.MP4: 10.0.0.2"),
            "\"<path 1>\" <file 1>: <address 1>"
        );
    }

    #[test]
    fn long_logs_keep_their_start_and_end() {
        let middle = "0.1 [INFO ] filler line\n".repeat(10_000);
        let log = format!("first line\n{middle}last line\n");
        let short = shorten(&log, LOG_HEAD, LOG_TAIL);
        assert!(short.len() < LOG_HEAD + LOG_TAIL + 10);
        assert!(short.starts_with("first line\n") && short.ends_with("last line\n"));
    }

    #[test]
    fn the_body_carries_exactly_the_report() {
        let log = format!("{LOG}          [FATAL] crashed with signal 6\n");
        let r = Report::from_log(&log, &private(), "System: test").unwrap();
        let body: serde_json::Value = serde_json::from_slice(&r.body()).unwrap();
        assert_eq!(body["text"], r.text.as_str());
        assert_eq!(body["summary"], "signal 6 (abort)");
        assert_eq!(body["kind"], "crash");
    }

    fn facts(log: &str) -> Facts {
        Facts {
            system: "System: test".into(),
            about: vec![("GPU".into(), "Turnip".into())],
            sources: vec!["mediabrowser".into(), "smb".into()],
            video: Some("Stream: hevc 7680×3840".into()),
            settings: r#"{"hardware_decoding":true}"#.into(),
            log: log.into(),
            previous_log: "0.1 [INFO ] the run before\n".into(),
        }
    }

    #[test]
    fn diagnostics_hide_names_in_what_the_user_wrote_as_in_the_log() {
        let mut d = Diagnostics::gather(&facts(LOG), &private());
        let r = d.report("  Holiday Trip stutters on http://jf.lan:8096\nafter a minute ");
        assert_eq!(r.kind, Kind::Diagnostics);
        assert!(
            r.summary.starts_with("<video ") && r.summary.contains(" stutters on <"),
            "{}",
            r.summary
        );
        assert!(
            !r.summary.contains("after a minute"),
            "only the first line: {}",
            r.summary
        );
        for hidden in ["Holiday", "Garden", "jf.lan", "alice", "/home/deck"] {
            assert!(!r.text.contains(hidden), "{hidden} is in the report");
        }
        // The log names the same video with the same placeholder.
        let video = r.summary.split(' ').next().unwrap().to_string()
            + " "
            + r.summary.split(' ').nth(1).unwrap();
        assert!(
            r.text.contains(&format!("for {video}")),
            "{video}\n{}",
            r.text
        );
        for kept in [
            "GPU: Turnip",
            "Sources: mediabrowser, smb",
            "Stream: hevc 7680×3840",
            "hardware_decoding",
            "the run before",
            "decoding with vp9",
        ] {
            assert!(r.text.contains(kept), "{kept} missing from\n{}", r.text);
        }
        let body: serde_json::Value = serde_json::from_slice(&r.body()).unwrap();
        assert_eq!(body["kind"], "diagnostics");
    }

    #[test]
    fn the_sound_output_picked_is_hidden() {
        let settings = crate::settings::Settings {
            audio_output: Some(crate::audio_outputs::AudioOutput {
                name: "bluez_output.00:11:22:33:44:55".into(),
                description: "Alice's Headphones".into(),
            }),
            ..Default::default()
        };
        let library = fp_library::Library::open_in_memory().unwrap();
        let private = Private::gather(&library, &[], &settings);
        let text =
            Scrubber::new(&private).text("bluez_output.00:11:22:33:44:55 is Alice's Headphones");
        assert!(!text.contains("00:11") && !text.contains("Alice"), "{text}");
    }

    #[test]
    fn devices_allowed_to_cast_are_hidden() {
        let settings = crate::settings::Settings {
            cast_devices: vec!["00:11:22:33:44:55".into(), "192.168.1.30".into()],
            ..Default::default()
        };
        let library = fp_library::Library::open_in_memory().unwrap();
        let private = Private::gather(&library, &[], &settings);
        let mut f = facts("");
        f.settings = serde_json::to_string(&settings).unwrap();
        let text = Diagnostics::gather(&f, &private).report("").text;
        assert!(text.contains("cast_devices"), "{text}");
        assert!(
            !text.contains("00:11") && !text.contains("192.168"),
            "{text}"
        );
    }

    #[test]
    fn a_video_written_as_the_interface_shows_it_is_hidden() {
        let p = Private {
            videos: vec!["/home/deck/Videos/Sunset Beach_180_LR.mp4".into()],
            ..Private::default()
        };
        let mut d = Diagnostics::gather(&facts(""), &p);
        let r = d.report("Sunset Beach stutters");
        assert!(!r.text.contains("Sunset"), "{}", r.text);
    }

    #[test]
    fn diagnostics_fit_what_the_relay_keeps() {
        let line = "0.1 [INFO ] filler line\n";
        let mut f = facts(&line.repeat(20_000));
        f.previous_log = line.repeat(20_000);
        f.settings = "x".repeat(50_000);
        let mut d = Diagnostics::gather(&f, &private());
        let words = "w".repeat(WORDS_MAX);
        assert!(d.report(&words).text.chars().count() < 60_000);
    }
}
