//! Source configuration, credentials, and their on-disk storage.
//!
//! Credentials live inside [`SourceConfig`] and are written in clear JSON to
//! a file only the user can read (mode 0600, folder 0700): SteamOS gaming
//! mode has no secret service to keep them in.

use crate::error::{Error, Result};
use crate::urlutil::redact;
use fp_core::unread::Unread;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;
use std::io::Write;
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// User name and password for a network source.
#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credentials {
    /// User name; for SMB may be `DOMAIN\user` or `user@domain`.
    pub username: String,
    /// Password, stored in clear in the 0600 config file.
    #[serde(default)]
    pub password: String,
}

impl Credentials {
    /// Builds credentials from a user name and password.
    pub fn new(username: impl Into<String>, password: impl Into<String>) -> Credentials {
        Credentials {
            username: username.into(),
            password: password.into(),
        }
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("username", &self.username)
            .field("password", &"***")
            .finish()
    }
}

/// Which kind of source a configuration or [`crate::Source`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    /// A local folder (internal storage, microSD, USB drive).
    Local,
    /// A folder on the headset or a card, scanned for videos.
    Library,
    /// An HTTP(S) server with autoindex directory listings.
    Http,
    #[serde(rename = "webdav")]
    WebDav,
    /// A DLNA/UPnP media server.
    Dlna,
    /// A DeoVR JSON feed.
    #[serde(rename = "deovr")]
    DeoVr,
    /// A HereSphere JSON API.
    #[serde(rename = "heresphere")]
    HereSphere,
    /// An SMB2/3 share.
    Smb,
    /// A folder on an SFTP (SSH) server.
    Sftp,
    /// An NFSv3 export.
    Nfs,
    /// A Jellyfin or Emby media server (MediaBrowser API).
    #[serde(rename = "mediabrowser")]
    MediaBrowser,
    /// A Plex Media Server.
    Plex,
    /// A Microsoft OneDrive.
    #[serde(rename = "onedrive")]
    OneDrive,
}

impl SourceKind {
    /// Short label for the UI.
    pub fn label(&self) -> &'static str {
        match self {
            SourceKind::Local => "Local folder",
            SourceKind::Library => "Library",
            SourceKind::Http => "HTTP",
            SourceKind::WebDav => "WebDAV",
            SourceKind::Dlna => "DLNA",
            SourceKind::DeoVr => "DeoVR feed",
            SourceKind::HereSphere => "HereSphere API",
            SourceKind::Smb => "SMB share",
            SourceKind::Sftp => "SFTP server",
            SourceKind::Nfs => "NFS export",
            SourceKind::MediaBrowser => "Jellyfin/Emby",
            SourceKind::Plex => "Plex",
            SourceKind::OneDrive => "OneDrive",
        }
    }
}

/// A local folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocalConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Folder shown at the root of the source.
    pub root: PathBuf,
}

/// A library: a folder on the headset or on a microSD card or USB drive,
/// scanned for videos.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LibraryConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// The folder: a path on the headset, or on [`Self::card`] when set.
    pub folder: PathBuf,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<CardRef>,
}

/// A microSD card or USB drive, by its filesystem's ID
/// ([`fp_core::volume`]).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardRef {
    pub id: String,
    /// What it was mounted as when the library was made, to name it while
    /// it is out.
    pub label: String,
}

impl LibraryConfig {
    /// Where its videos are: the folder's path, or its location on the
    /// card.
    pub fn root(&self) -> String {
        let folder = self.folder.to_string_lossy();
        match &self.card {
            Some(c) if folder.is_empty() => format!("{}{}", fp_core::volume::SCHEME, c.id),
            Some(c) => format!("{}{}/{folder}", fp_core::volume::SCHEME, c.id),
            None => fp_core::local::normal(&folder).into_owned(),
        }
    }
}

fn on() -> bool {
    true
}

/// An HTTP(S) autoindex server or a WebDAV share.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct HttpConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Root folder URL. WebDAV also accepts `webdav(s)://` and `dav(s)://`.
    pub url: String,
    /// HTTP Basic credentials.
    #[serde(default)]
    pub credentials: Option<Credentials>,
    /// Accept self-signed or otherwise invalid TLS certificates (common on
    /// home NAS boxes).
    #[serde(default)]
    pub insecure_tls: bool,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Scan the share for videos and show them as a library, beside its
    /// folders.
    #[serde(default)]
    pub library: bool,
}

/// A DLNA/UPnP media server.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct DlnaConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    /// Display name (usually the device's friendly name).
    pub name: String,
    /// Device description URL (the SSDP `LOCATION`).
    pub location: String,
    /// ContentDirectory control URL, when already known from discovery.
    /// Fetched from the device description when absent.
    #[serde(default)]
    pub control_url: Option<String>,
    /// ContentDirectory service type, e.g.
    /// `urn:schemas-upnp-org:service:ContentDirectory:1`.
    #[serde(default)]
    pub service_type: Option<String>,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
}

/// A DeoVR JSON feed or HereSphere JSON API endpoint.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct FeedConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Feed URL, e.g. `http://server:9999/deovr` or `http://server:9999/heresphere`.
    pub url: String,
    /// Feed login (DeoVR form login / HereSphere JSON body) and HTTP Basic auth.
    #[serde(default)]
    pub credentials: Option<Credentials>,
    /// Accept invalid TLS certificates.
    #[serde(default)]
    pub insecure_tls: bool,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Highest video height to pick among the encodings a scene offers
    /// (e.g. 2880 to skip 8K files). `None` picks the best.
    #[serde(default)]
    pub max_height: Option<u32>,
}

/// An SMB2/3 share.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SmbConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Server host name or IP address.
    pub host: String,
    /// TCP port; 445 when absent.
    #[serde(default)]
    pub port: Option<u16>,
    pub share: String,
    /// Folder inside the share shown at the root of the source
    /// (`/`-separated, empty for the share root).
    #[serde(default)]
    pub path: String,
    /// Login; guest access when absent.
    #[serde(default)]
    pub credentials: Option<Credentials>,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Scan the share for videos and show them as a library, beside its
    /// folders.
    #[serde(default)]
    pub library: bool,
}

/// A folder on an SFTP (SSH) server.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct SftpConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Server host name or IP address.
    pub host: String,
    /// TCP port; 22 when absent.
    #[serde(default)]
    pub port: Option<u16>,
    /// Folder shown at the root of the source: empty for the user's home
    /// folder, `~/Videos` for one inside it, `/srv/media` for any other.
    #[serde(default)]
    pub path: String,
    /// The user to sign in as, and the password, tried after the key file.
    pub credentials: Option<Credentials>,
    /// A private key on the headset to sign in with: OpenSSH, PKCS#8 or
    /// PuTTY (`.ppk`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_file: Option<PathBuf>,
    /// The key file's passphrase, when it has one.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key_passphrase: String,
    /// The server's public key in OpenSSH form, trusted when the source was
    /// first used; a server showing another one is refused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_key: Option<String>,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Scan the share for videos and show them as a library, beside its
    /// folders.
    #[serde(default)]
    pub library: bool,
}

impl fmt::Debug for SftpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SftpConfig")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("path", &self.path)
            .field("credentials", &self.credentials)
            .field("key_file", &self.key_file)
            .field("host_key", &self.host_key)
            .finish_non_exhaustive()
    }
}

/// An NFSv3 export, or every export of a server.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NfsConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Server host name or IP address.
    pub host: String,
    /// TCP port of the NFS service; asked of the server's portmapper when
    /// absent (usually 2049).
    #[serde(default)]
    pub port: Option<u16>,
    /// Path mounted on the server (`/volume1/videos`), which may be a folder
    /// inside an export. Empty for the whole server, whose root lists its
    /// exports.
    #[serde(default)]
    pub export: String,
    /// User ID sent with each request (AUTH_SYS); this process's when absent.
    #[serde(default)]
    pub uid: Option<u32>,
    /// Group ID sent with each request; this process's when absent.
    #[serde(default)]
    pub gid: Option<u32>,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Scan the share for videos and show them as a library, beside its
    /// folders.
    #[serde(default)]
    pub library: bool,
}

/// A Jellyfin or Emby media server (MediaBrowser API).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaBrowserConfig {
    /// Stable identifier chosen by the app.
    pub id: String,
    pub name: String,
    /// Server base URL, e.g. `http://jellyfin:8096`.
    pub url: String,
    /// User credentials (username + password).
    #[serde(default)]
    pub credentials: Option<Credentials>,
    /// Accept invalid TLS certificates.
    #[serde(default)]
    pub insecure_tls: bool,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Show a library of every library's folders, as they are on the
    /// server's disks, on the server's page.
    #[serde(default)]
    pub folders_library: bool,
    /// Highest video height to select among media sources.
    #[serde(default)]
    pub max_height: Option<u32>,
    /// Persisted access token from a previous session.
    #[serde(default)]
    pub access_token: Option<String>,
    /// Persisted user ID from a previous session.
    #[serde(default)]
    pub user_id: Option<String>,
}

/// One Plex server as one signed-in user. Locations use the source and
/// machine identifiers, so changing its network address preserves history.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct PlexConfig {
    pub id: String,
    pub name: String,
    /// The preferred connection, or a manually supplied server address.
    pub url: String,
    /// The server's stable identity; filled when a manual source is tested.
    #[serde(default)]
    pub machine_identifier: String,
    /// The selected server's credential, which may differ from the account's.
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub connections: Vec<crate::plex::auth::PlexConnection>,
    /// Account device credentials, when linked rather than entered manually.
    #[serde(default)]
    pub auth: Option<crate::plex::auth::PlexCredentials>,
    #[serde(default)]
    pub insecure_tls: bool,
    /// Read several parts of a playing video at once over separate
    /// connections: on unless turned off, as some servers get slower.
    #[serde(default = "on")]
    pub parallel_downloads: bool,
    /// Show a library of every library's folders, as they are on the
    /// server's disks, on the server's page.
    #[serde(default)]
    pub folders_library: bool,
    #[serde(default)]
    pub max_height: Option<u32>,
    #[serde(default)]
    pub local_only: bool,
    #[serde(default = "plex_relay_default")]
    pub allow_relay: bool,
}

/// A Microsoft OneDrive, signed in to with a code
/// ([`crate::onedrive::auth`]).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct OneDriveConfig {
    pub id: String,
    pub name: String,
    /// Who signed in, as Microsoft names them (an email address).
    #[serde(default)]
    pub account: String,
    /// The Azure app it signs in as; empty for the one built in
    /// ([`crate::onedrive::auth::CLIENT_ID`]).
    #[serde(default)]
    pub client_id: String,
    /// The Microsoft directory signed in to: empty for personal accounts
    /// (`consumers`); `common` or `organizations` for an app registered for
    /// work accounts too.
    #[serde(default)]
    pub tenant: String,
    pub token: crate::onedrive::auth::OneDriveToken,
    /// Download several parts of a video at once: much faster on some
    /// servers, slower on others, so it's off unless chosen.
    #[serde(default)]
    pub parallel_downloads: bool,
}

impl OneDriveConfig {
    /// The directory signed in to, `consumers` when not set.
    pub fn tenant(&self) -> &str {
        match self.tenant.trim() {
            "" => crate::onedrive::auth::DEFAULT_TENANT,
            t => t,
        }
    }
}

impl fmt::Debug for OneDriveConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OneDriveConfig")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("account", &self.account)
            .field("token", &self.token)
            .finish_non_exhaustive()
    }
}

fn plex_relay_default() -> bool {
    true
}

impl fmt::Debug for PlexConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PlexConfig")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("url", &redact(&self.url))
            .field("machine_identifier", &self.machine_identifier)
            .field("access_token", &"***")
            .field("auth", &self.auth.as_ref().map(|_| "***"))
            .finish_non_exhaustive()
    }
}

fn debug_with_url(
    f: &mut fmt::Formatter<'_>,
    ty: &str,
    id: &str,
    name: &str,
    url: &str,
    creds: &Option<Credentials>,
) -> fmt::Result {
    f.debug_struct(ty)
        .field("id", &id)
        .field("name", &name)
        .field("url", &redact(url))
        .field("credentials", creds)
        .finish_non_exhaustive()
}

impl fmt::Debug for MediaBrowserConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        debug_with_url(
            f,
            "MediaBrowserConfig",
            &self.id,
            &self.name,
            &self.url,
            &self.credentials,
        )
    }
}

impl fmt::Debug for HttpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        debug_with_url(
            f,
            "HttpConfig",
            &self.id,
            &self.name,
            &self.url,
            &self.credentials,
        )
    }
}

impl fmt::Debug for FeedConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        debug_with_url(
            f,
            "FeedConfig",
            &self.id,
            &self.name,
            &self.url,
            &self.credentials,
        )
    }
}

impl fmt::Debug for DlnaConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DlnaConfig")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("location", &redact(&self.location))
            .finish_non_exhaustive()
    }
}

/// Everything needed to rebuild a source, including credentials.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SourceConfig {
    Local(LocalConfig),
    Library(LibraryConfig),
    /// An HTTP(S) server with autoindex listings.
    Http(HttpConfig),
    #[serde(rename = "webdav")]
    WebDav(HttpConfig),
    /// A DLNA/UPnP media server.
    Dlna(DlnaConfig),
    /// A DeoVR JSON feed.
    #[serde(rename = "deovr")]
    DeoVr(FeedConfig),
    /// A HereSphere JSON API.
    #[serde(rename = "heresphere")]
    HereSphere(FeedConfig),
    /// An SMB2/3 share.
    Smb(SmbConfig),
    /// A folder on an SFTP (SSH) server.
    Sftp(SftpConfig),
    /// An NFSv3 export.
    Nfs(NfsConfig),
    /// A Jellyfin or Emby media server.
    #[serde(rename = "mediabrowser")]
    MediaBrowser(MediaBrowserConfig),
    Plex(PlexConfig),
    #[serde(rename = "onedrive")]
    OneDrive(OneDriveConfig),
}

impl SourceConfig {
    /// Identifier of the configured source.
    pub fn id(&self) -> &str {
        match self {
            SourceConfig::Local(c) => &c.id,
            SourceConfig::Library(c) => &c.id,
            SourceConfig::Http(c) | SourceConfig::WebDav(c) => &c.id,
            SourceConfig::Dlna(c) => &c.id,
            SourceConfig::DeoVr(c) | SourceConfig::HereSphere(c) => &c.id,
            SourceConfig::Smb(c) => &c.id,
            SourceConfig::Sftp(c) => &c.id,
            SourceConfig::Nfs(c) => &c.id,
            SourceConfig::MediaBrowser(c) => &c.id,
            SourceConfig::Plex(c) => &c.id,
            SourceConfig::OneDrive(c) => &c.id,
        }
    }

    /// Display name of the configured source.
    pub fn name(&self) -> &str {
        match self {
            SourceConfig::Local(c) => &c.name,
            SourceConfig::Library(c) => &c.name,
            SourceConfig::Http(c) | SourceConfig::WebDav(c) => &c.name,
            SourceConfig::Dlna(c) => &c.name,
            SourceConfig::DeoVr(c) | SourceConfig::HereSphere(c) => &c.name,
            SourceConfig::Smb(c) => &c.name,
            SourceConfig::Sftp(c) => &c.name,
            SourceConfig::Nfs(c) => &c.name,
            SourceConfig::MediaBrowser(c) => &c.name,
            SourceConfig::Plex(c) => &c.name,
            SourceConfig::OneDrive(c) => &c.name,
        }
    }

    /// Kind of source this configuration builds.
    pub fn kind(&self) -> SourceKind {
        match self {
            SourceConfig::Local(_) => SourceKind::Local,
            SourceConfig::Library(_) => SourceKind::Library,
            SourceConfig::Http(_) => SourceKind::Http,
            SourceConfig::WebDav(_) => SourceKind::WebDav,
            SourceConfig::Dlna(_) => SourceKind::Dlna,
            SourceConfig::DeoVr(_) => SourceKind::DeoVr,
            SourceConfig::HereSphere(_) => SourceKind::HereSphere,
            SourceConfig::Smb(_) => SourceKind::Smb,
            SourceConfig::Sftp(_) => SourceKind::Sftp,
            SourceConfig::Nfs(_) => SourceKind::Nfs,
            SourceConfig::MediaBrowser(_) => SourceKind::MediaBrowser,
            SourceConfig::Plex(_) => SourceKind::Plex,
            SourceConfig::OneDrive(_) => SourceKind::OneDrive,
        }
    }

    /// Whether its videos are scanned and shown as a library: always a
    /// folder's on the headset or a card, and a share's when it is set so.
    pub fn is_library(&self) -> bool {
        matches!(self, SourceConfig::Library(_)) || self.share_library() == Some(true)
    }

    /// Whether a share is shown as a library too; `None` for the kinds that
    /// can't be.
    pub fn share_library(&self) -> Option<bool> {
        match self {
            SourceConfig::Http(c) | SourceConfig::WebDav(c) => Some(c.library),
            SourceConfig::Smb(c) => Some(c.library),
            SourceConfig::Sftp(c) => Some(c.library),
            SourceConfig::Nfs(c) => Some(c.library),
            _ => None,
        }
    }

    /// Where the source is (folder, URL, share), without secrets.
    pub fn address(&self) -> String {
        match self {
            SourceConfig::Local(c) => c.root.display().to_string(),
            SourceConfig::Library(c) => match &c.card {
                Some(card) if c.folder.as_os_str().is_empty() => card.label.clone(),
                Some(card) => format!("{}/{}", card.label, c.folder.display()),
                None => c.folder.display().to_string(),
            },
            SourceConfig::Http(c) | SourceConfig::WebDav(c) => redact(&c.url),
            SourceConfig::Dlna(c) => redact(&c.location),
            SourceConfig::DeoVr(c) | SourceConfig::HereSphere(c) => redact(&c.url),
            SourceConfig::Smb(c) => crate::smb::smb_url(&c.host, c.port, &c.share, &c.path),
            SourceConfig::Sftp(c) => crate::sftp::sftp_url(&c.host, c.port, &c.path),
            SourceConfig::Nfs(c) => crate::nfs::nfs_url(&c.host, c.port, &c.export),
            SourceConfig::MediaBrowser(c) => redact(&c.url),
            SourceConfig::Plex(c) => redact(&c.url),
            SourceConfig::OneDrive(c) if c.account.is_empty() => "OneDrive".into(),
            SourceConfig::OneDrive(c) => format!("OneDrive {}", c.account),
        }
    }

    /// One-line description without secrets, for logs and the UI.
    pub fn describe(&self) -> String {
        format!(
            "{} \"{}\" ({})",
            self.kind().label(),
            self.name(),
            self.address()
        )
    }
}

/// Default path of the sources file: `$XDG_CONFIG_HOME/frameplayerx/sources.json`.
pub fn default_config_path() -> PathBuf {
    fp_core::dirs::config_dir().join("sources.json")
}

/// Writes source configurations (with credentials) as JSON readable only by
/// the user: the file gets mode 0600 and a newly created folder 0700. The
/// write is atomic (temporary file + rename). What a newer version saved
/// there that this one can't read stays.
pub fn save_configs(path: &Path, configs: &[SourceConfig]) -> Result<()> {
    let unsaved = |e| Error::Config(format!("cannot serialize sources: {e}"));
    let mut sources: Vec<Value> = configs
        .iter()
        .map(serde_json::to_value)
        .collect::<std::result::Result<_, _>>()
        .map_err(unsaved)?;
    let before = std::fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .and_then(entries)
        .unwrap_or_default();
    for (i, saved) in before.into_iter().enumerate() {
        match SourceConfig::deserialize(&saved) {
            Err(_) => sources.insert(i.min(sources.len()), saved),
            Ok(read) => {
                let same = |v: &&mut Value| v["id"] == saved["id"] && v["type"] == saved["type"];
                if let Some(now) = sources.iter_mut().find(same) {
                    Unread::new(&saved, &saved, &read).put_back(now);
                }
            }
        }
    }
    let mut json =
        serde_json::to_vec_pretty(&json!({"version": 1, "sources": sources})).map_err(unsaved)?;
    json.push(b'\n');
    write_private(path, &json)?;
    Ok(())
}

/// Writes `data` to `path` readable only by the user (mode 0600, a newly
/// created folder 0700), atomically (temporary file + rename).
pub(crate) fn write_private(path: &Path, data: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        let mut builder = std::fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        builder.mode(0o700);
        builder.create(dir)?;
    }
    let mut tmp_name = path.as_os_str().to_owned();
    tmp_name.push(".tmp");
    let tmp = PathBuf::from(tmp_name);
    let result = (|| -> std::io::Result<()> {
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options.open(&tmp)?;
        // `mode` only applies on creation; tighten a leftover temp file too.
        #[cfg(unix)]
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(data)?;
        file.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// The sources in a sources file: the versioned object's, or a bare array.
fn entries(file: Value) -> Option<Vec<Value>> {
    match file {
        Value::Array(sources) => Some(sources),
        Value::Object(mut file) => match file.remove("sources") {
            Some(Value::Array(sources)) => Some(sources),
            _ => None,
        },
        _ => None,
    }
}

/// Reads source configurations written by [`save_configs`]. A missing file
/// is an empty list, and a source this version can't read is left out of
/// it. A file readable by others is tightened to 0600.
pub fn load_configs(path: &Path) -> Result<Vec<SourceConfig>> {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    #[cfg(unix)]
    if let Ok(meta) = std::fs::metadata(path)
        && meta.permissions().mode() & 0o077 != 0
    {
        log::warn!(
            "{} was readable by other users; restricting to 0600",
            path.display()
        );
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
    let file = serde_json::from_slice(&data)
        .map_err(|e| Error::Config(format!("{}: {e}", path.display())))?;
    let sources = entries(file)
        .ok_or_else(|| Error::Config(format!("{}: no list of sources", path.display())))?;
    Ok(sources
        .iter()
        .filter_map(|saved| match SourceConfig::deserialize(saved) {
            Ok(source) => Some(source),
            // Without the error, which can quote a password.
            Err(_) => {
                log::warn!(
                    "{}: a {} source this version can't read stays in the file, unused",
                    path.display(),
                    saved["type"]
                );
                None
            }
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<SourceConfig> {
        vec![
            SourceConfig::Local(LocalConfig {
                id: "l".into(),
                name: "Videos".into(),
                root: "/home/deck/Videos".into(),
            }),
            SourceConfig::WebDav(HttpConfig {
                id: "w".into(),
                name: "NAS".into(),
                url: "webdavs://nas/vr/".into(),
                credentials: Some(Credentials::new("bob", "hunter2")),
                insecure_tls: true,
                parallel_downloads: false,
                library: false,
            }),
            SourceConfig::DeoVr(FeedConfig {
                id: "d".into(),
                name: "Feed".into(),
                url: "http://vr:9999/deovr".into(),
                credentials: None,
                insecure_tls: false,
                parallel_downloads: false,
                max_height: Some(2880),
            }),
            SourceConfig::Smb(SmbConfig {
                id: "s".into(),
                name: "Share".into(),
                host: "nas.local".into(),
                port: None,
                share: "media".into(),
                path: "vr".into(),
                credentials: Some(Credentials::new("bob", "hunter2")),
                parallel_downloads: false,
                library: false,
            }),
            SourceConfig::MediaBrowser(MediaBrowserConfig {
                id: "mb".into(),
                name: "Jellyfin".into(),
                url: "http://jellyfin:8096".into(),
                credentials: Some(Credentials::new("alice", "hunter2")),
                insecure_tls: false,
                parallel_downloads: false,
                folders_library: false,
                max_height: Some(2880),
                access_token: None,
                user_id: None,
            }),
            SourceConfig::Sftp(SftpConfig {
                id: "sf".into(),
                name: "Desktop".into(),
                host: "pc.local".into(),
                port: Some(2222),
                path: "~/Videos".into(),
                credentials: Some(Credentials::new("carol", String::new())),
                key_file: Some("/home/steamos/.ssh/desktop.ppk".into()),
                key_passphrase: "hunter2".into(),
                host_key: Some("ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIA".into()),
                parallel_downloads: false,
                library: false,
            }),
            SourceConfig::OneDrive(OneDriveConfig {
                id: "od".into(),
                name: "OneDrive".into(),
                account: "alice@outlook.com".into(),
                client_id: String::new(),
                tenant: String::new(),
                token: crate::onedrive::auth::OneDriveToken {
                    access_token: "hunter2".into(),
                    refresh_token: "hunter2-refresh".into(),
                    expires_at: 1,
                },
                parallel_downloads: false,
            }),
        ]
    }

    #[test]
    fn save_and_load_roundtrip_with_0600() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub/dir/sources.json");
        save_configs(&path, &sample()).unwrap();
        #[cfg(unix)]
        {
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
            let dmode = std::fs::metadata(path.parent().unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(dmode, 0o700);
        }
        assert_eq!(load_configs(&path).unwrap(), sample());
        // Overwrite keeps 0600 and leaves no temp file.
        save_configs(&path, &sample()[..1]).unwrap();
        assert_eq!(load_configs(&path).unwrap().len(), 1);
        assert!(!dir.path().join("sub/dir/sources.json.tmp").exists());
    }

    #[test]
    fn load_missing_is_empty_and_tightens_permissions() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("none.json");
        assert!(load_configs(&path).unwrap().is_empty());
        std::fs::write(&path, "[]").unwrap();
        #[cfg(unix)]
        {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            assert!(load_configs(&path).unwrap().is_empty());
            let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }
        std::fs::write(&path, "{nope").unwrap();
        assert!(matches!(load_configs(&path), Err(Error::Config(_))));
    }

    #[test]
    fn what_a_newer_version_saved_stays_in_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sources.json");
        let mut file = json!({"version": 1, "sources": sample()});
        let saved = file["sources"].as_array_mut().unwrap();
        saved[1]["colour"] = "red".into();
        saved.insert(1, json!({"type": "gopher", "id": "g", "key": 7}));
        std::fs::write(&path, file.to_string()).unwrap();

        let mut sources = load_configs(&path).unwrap();
        assert_eq!(sources, sample(), "all but the one it can't read");
        // One is removed here and another renamed.
        sources.remove(0);
        let SourceConfig::WebDav(nas) = &mut sources[0] else {
            unreachable!()
        };
        nas.name = "Loft".into();
        nas.credentials = None;
        save_configs(&path, &sources).unwrap();

        let file: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let ids: Vec<&str> = file["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["w", "g", "d", "s", "mb", "sf", "od"]);
        let (nas, unread) = (&file["sources"][0], &file["sources"][1]);
        assert_eq!(
            (&nas["name"], &nas["colour"]),
            (&json!("Loft"), &json!("red"))
        );
        assert!(
            nas["credentials"].is_null(),
            "what it knows is as it saved it"
        );
        assert_eq!(unread["key"], 7);
        assert_eq!(load_configs(&path).unwrap(), sources);
    }

    #[test]
    fn json_shape_is_tagged() {
        let j = serde_json::to_string(&sample()[1]).unwrap();
        assert!(j.contains("\"type\":\"webdav\""), "{j}");
        let j = serde_json::to_string(&sample()[2]).unwrap();
        assert!(j.contains("\"type\":\"deovr\""), "{j}");
        let j = serde_json::to_string(&sample()[4]).unwrap();
        assert!(j.contains("\"type\":\"mediabrowser\""), "{j}");
        let j = serde_json::to_string(&sample()[5]).unwrap();
        assert!(j.contains("\"type\":\"sftp\""), "{j}");
        let j = serde_json::to_string(&sample()[6]).unwrap();
        assert!(j.contains("\"type\":\"onedrive\""), "{j}");
        // Optional fields may be omitted.
        let c: SourceConfig =
            serde_json::from_str(r#"{"type":"http","id":"h","name":"H","url":"http://h/"}"#)
                .unwrap();
        assert_eq!(c.kind(), SourceKind::Http);
        let SourceConfig::Http(c) = c else {
            unreachable!()
        };
        assert!(
            c.parallel_downloads,
            "on for a source saved before it existed"
        );
        let smb = |more: &str| {
            let saved =
                format!(r#"{{"type":"smb","id":"s","name":"S","host":"nas","share":"v"{more}}}"#);
            match serde_json::from_str(&saved).unwrap() {
                SourceConfig::Smb(c) => c.parallel_downloads,
                other => panic!("{other:?}"),
            }
        };
        assert!(smb(""));
        assert!(!smb(r#","parallel_downloads":false"#), "turned off");
    }

    #[test]
    fn debug_and_describe_hide_passwords() {
        let mut configs = sample();
        configs.push(SourceConfig::Http(HttpConfig {
            id: "h".into(),
            name: "H".into(),
            url: "http://bob:hunter2@h/".into(),
            credentials: None,
            insecure_tls: false,
            parallel_downloads: false,
            library: false,
        }));
        for c in &configs {
            let dbg = format!("{c:?}");
            assert!(!dbg.contains("hunter2"), "{dbg}");
            assert!(!c.describe().contains("hunter2"), "{}", c.describe());
        }
        assert_eq!(configs[0].id(), "l");
        assert_eq!(configs[3].name(), "Share");
        assert!(configs[3].describe().contains("smb://nas.local/media/vr"));
    }

    #[test]
    fn a_share_is_a_library_only_once_it_is_set_so() {
        for mut config in sample() {
            let mut saved = serde_json::to_value(&config).unwrap();
            let had = saved.as_object_mut().unwrap().remove("library");
            assert_eq!(had.is_some(), config.share_library().is_some());
            // As an earlier version saved it.
            assert_eq!(SourceConfig::deserialize(&saved).unwrap(), config);
            assert!(!config.is_library() || config.kind() == SourceKind::Library);
            if let SourceConfig::Smb(c) = &mut config {
                c.library = true;
                assert!(config.is_library());
            }
        }
    }
}
