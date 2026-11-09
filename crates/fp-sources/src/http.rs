//! HTTP(S) client with retries, and [`HttpFile`]: a random-access
//! [`ByteSource`] over HTTP Range requests.
//!
//! - Ranges are fetched in blocks through the shared block cache, with
//!   background read-ahead when reading sequentially: one block at a time at
//!   first, then one growing request cut into blocks as it arrives.
//! - One `ureq` agent per client keeps connections alive between requests.
//! - Transient failures (connection errors, timeouts, 408/429/5xx) are
//!   retried with exponential backoff.
//! - Servers without range support fall back to one sequential stream:
//!   forward seeks skip data, backward seeks outside the cache fail with
//!   [`std::io::ErrorKind::Unsupported`].
//! - A server that stops sending fails the read after the read timeout,
//!   however long a stream has been running.
//! - TLS is rustls with the ring provider, checking certificates against
//!   the ones the system trusts.

use crate::cache::{CacheOptions, CacheStats, CachedSource, RangeBody, RangeFetch};
use crate::config::Credentials;
use crate::converted::Converted;
use crate::error::{Error, Result};
use crate::hls::{self, HlsStream};
use crate::media_identity::REGION;
use crate::sign_in::SignIn;
use crate::transcode::Streamed;
use crate::urlutil::{basic_auth_value, redact, same_origin, split_credentials};
use fp_core::ByteSource;
use fp_core::sync::lock;
use std::io::{self, Read};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use ureq::ResponseExt;
use ureq::http;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{Buffers, ConnectionDetails, Connector, NextTimeout, Transport};

/// How long the server of a web video may take to answer at all: one on the
/// same network that hasn't by then is off, or behind a firewall.
const REACH: Duration = Duration::from_secs(5);

/// Connection, retry and caching settings.
#[derive(Clone, Debug)]
pub struct HttpOptions {
    /// Time allowed to open a TCP/TLS connection.
    pub connect_timeout: Duration,
    /// Time allowed for response headers, for the body of a bounded request
    /// (one cache block, a listing, a feed), and between any two reads of a
    /// body: a stream with no overall deadline still fails once its server
    /// stops sending.
    pub read_timeout: Duration,
    /// Extra attempts after a transient failure.
    pub max_retries: u32,
    /// Fail at once with [`Error::Unreachable`] when no connection can be
    /// made, or [`Error::Silent`] when no answer comes, rather than try again.
    pub reach_once: bool,
    /// Delay before the first retry; doubles on each attempt (max 5 s).
    pub retry_delay: Duration,
    /// Accept invalid TLS certificates (self-signed NAS certificates).
    pub insecure_tls: bool,
    /// `User-Agent` header.
    pub user_agent: String,
    /// Block cache used by [`HttpFile`].
    pub cache: CacheOptions,
    /// Furthest a forward seek may skip by reading and discarding data when
    /// the server does not support ranges.
    pub max_forward_skip: u64,
}

impl Default for HttpOptions {
    fn default() -> Self {
        HttpOptions {
            connect_timeout: Duration::from_secs(10),
            read_timeout: Duration::from_secs(30),
            max_retries: 3,
            reach_once: false,
            retry_delay: Duration::from_millis(250),
            insecure_tls: false,
            user_agent: concat!("FramePlayerX/", env!("CARGO_PKG_VERSION")).to_string(),
            cache: CacheOptions::default(),
            max_forward_skip: 256 << 20,
        }
    }
}

/// A complete HTTP response with a bounded body.
#[derive(Clone, Debug)]
pub struct HttpReply {
    pub status: u16,
    /// Headers with lower-case names.
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl HttpReply {
    /// First value of a header (name compared case-insensitively).
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }

    /// Body as text (invalid UTF-8 replaced).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// Turns a non-2xx status into the matching [`Error`].
    pub fn error_for_status(self, url: &str) -> Result<HttpReply> {
        status_error(self.status, url).map_or(Ok(self), Err)
    }
}

/// Maps a status to an error; `None` for 2xx.
fn status_error(status: u16, url: &str) -> Option<Error> {
    match status {
        200..=299 => None,
        401 | 403 => Some(Error::Auth(redact(url))),
        404 | 410 => Some(Error::NotFound(redact(url))),
        _ => Some(Error::HttpStatus {
            status,
            url: redact(url),
        }),
    }
}

fn is_transient_status(status: u16) -> bool {
    matches!(status, 408 | 425 | 429 | 500 | 502 | 503 | 504)
}

fn is_transient_error(e: &ureq::Error) -> bool {
    matches!(
        e,
        ureq::Error::Io(_)
            | ureq::Error::Timeout(_)
            | ureq::Error::ConnectionFailed
            | ureq::Error::HostNotFound
            | ureq::Error::Protocol(_)
    )
}

/// Whether `e` came before there was a connection.
fn is_connect_error(e: &ureq::Error) -> bool {
    use io::ErrorKind as K;
    match e {
        ureq::Error::Timeout(t) => matches!(t, ureq::Timeout::Resolve | ureq::Timeout::Connect),
        ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => true,
        ureq::Error::Io(e) => matches!(
            e.kind(),
            K::ConnectionRefused | K::HostUnreachable | K::NetworkUnreachable
        ),
        _ => false,
    }
}

/// Outcome of one attempt.
enum Failure {
    /// Worth retrying, optionally after a server-requested delay.
    Retry(Error, Option<Duration>),
    /// Give up.
    Fatal(Error),
}

impl From<Error> for Failure {
    fn from(e: Error) -> Self {
        Failure::Fatal(e)
    }
}

type Response = http::Response<ureq::Body>;

/// The agent's connections, each wait for the network capped at the read
/// timeout: ureq's body deadline covers a whole body, which a video stream
/// can't have, and without one a stalled server blocks its reader forever.
fn agent(opts: &HttpOptions) -> ureq::Agent {
    agent_redirects(opts, true)
}

fn agent_redirects(opts: &HttpOptions, follow_redirects: bool) -> ureq::Agent {
    let config = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .allow_non_standard_methods(true)
        .timeout_connect(Some(opts.connect_timeout))
        .timeout_recv_response(Some(opts.read_timeout))
        .timeout_recv_body(Some(opts.read_timeout))
        .max_idle_connections_per_host(4)
        .user_agent(opts.user_agent.as_str());
    let config = if follow_redirects {
        config
    } else {
        config.max_redirects(0)
    }
    .build();
    let connector = crate::tls::connector(opts.insecure_tls).chain(StallLimit(opts.read_timeout));
    ureq::Agent::with_parts(config, connector, DefaultResolver::default())
}

/// One scoped socket alternative. The request URI remains the source of
/// the HTTP Host header and TLS server name.
#[derive(Clone, Debug)]
struct AddressFallback {
    scheme: String,
    host: String,
    port: u16,
    address: SocketAddr,
}

impl AddressFallback {
    fn applies(&self, uri: &http::Uri, config: &ureq::config::Config) -> bool {
        let port = uri.port_u16().or_else(|| match uri.scheme_str() {
            Some("http") => Some(80),
            Some("https") => Some(443),
            _ => None,
        });
        uri.scheme_str() == Some(self.scheme.as_str())
            && uri
                .host()
                .is_some_and(|host| host.eq_ignore_ascii_case(&self.host))
            && port == Some(self.port)
            && config.proxy().is_none_or(|proxy| proxy.is_no_proxy(uri))
    }

    fn addresses(&self) -> ResolvedSocketAddrs {
        let mut addresses = DefaultResolver::default().empty();
        addresses.push(self.address);
        addresses
    }

    fn connect_error(&self, error: ureq::Error) -> ureq::Error {
        let kind = match &error {
            ureq::Error::Io(error) => error.kind(),
            ureq::Error::Timeout(_) => io::ErrorKind::TimedOut,
            _ => return error,
        };
        ureq::Error::Io(io::Error::new(
            kind,
            format!("advertised address {} failed: {error}", self.address),
        ))
    }
}

/// Whether reading a body failed because nothing came in time.
fn timed_out(e: &io::Error) -> bool {
    let inner = e.get_ref().and_then(|e| e.downcast_ref::<ureq::Error>());
    e.kind() == io::ErrorKind::TimedOut || matches!(inner, Some(ureq::Error::Timeout(_)))
}

#[derive(Debug)]
struct AddressFallbackResolver {
    resolver: DefaultResolver,
    fallback: AddressFallback,
}

impl Resolver for AddressFallbackResolver {
    fn resolve(
        &self,
        uri: &http::Uri,
        config: &ureq::config::Config,
        timeout: NextTimeout,
    ) -> std::result::Result<ResolvedSocketAddrs, ureq::Error> {
        let result = self.resolver.resolve(uri, config, timeout);
        if !self.fallback.applies(uri, config) {
            return result;
        }
        match result {
            Ok(addresses) if !addresses.is_empty() => Ok(addresses),
            Ok(_)
            | Err(ureq::Error::HostNotFound | ureq::Error::Io(_) | ureq::Error::Timeout(_)) => {
                log::debug!(
                    "DNS lookup for {}:{} failed; using advertised address {}",
                    self.fallback.host,
                    self.fallback.port,
                    self.fallback.address
                );
                Ok(self.fallback.addresses())
            }
            Err(error) => Err(error),
        }
    }
}

/// Retry connection establishment, including TLS, before any HTTP request
/// can be sent. A successful DNS lookup need not mean a reachable socket.
#[derive(Debug)]
struct AddressFallbackConnector<C> {
    inner: C,
    fallback: AddressFallback,
}

fn retryable_connect_error(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::Timeout(ureq::Timeout::Connect) | ureq::Error::ConnectionFailed => true,
        ureq::Error::Io(error) => matches!(
            error.kind(),
            io::ErrorKind::ConnectionRefused
                | io::ErrorKind::ConnectionReset
                | io::ErrorKind::ConnectionAborted
                | io::ErrorKind::HostUnreachable
                | io::ErrorKind::NetworkUnreachable
                | io::ErrorKind::AddrNotAvailable
                | io::ErrorKind::TimedOut
                | io::ErrorKind::UnexpectedEof
                | io::ErrorKind::BrokenPipe
        ),
        // Certificate, TLS protocol and global deadline errors are final.
        _ => false,
    }
}

impl<C: Connector<(), Out = Box<dyn Transport>>> Connector<()> for AddressFallbackConnector<C> {
    type Out = Box<dyn Transport>;

    fn connect(
        &self,
        details: &ConnectionDetails,
        chained: Option<()>,
    ) -> std::result::Result<Option<Self::Out>, ureq::Error> {
        if !self.fallback.applies(details.uri, details.config) {
            return self.inner.connect(details, chained);
        }
        if details.timeout.after.is_zero() {
            return Err(ureq::Error::Timeout(details.timeout.reason));
        }
        // Keep the advertised socket for one explicit attempt, even when it
        // appeared after another DNS address whose TLS handshake can stall.
        let mut normal = details.resolver.empty();
        for address in &details.addrs {
            if *address != self.fallback.address {
                normal.push(*address);
            }
        }
        if normal.is_empty() {
            log::info!(
                "Connecting to {}:{} using advertised address {}",
                self.fallback.host,
                self.fallback.port,
                self.fallback.address
            );
            return self
                .inner
                .connect(details, chained)
                .map_err(|error| self.fallback.connect_error(error));
        }
        let now = (details.current_time)();
        let mut attempt = ConnectionDetails {
            uri: details.uri,
            addrs: normal,
            config: details.config,
            request_level: details.request_level,
            resolver: details.resolver,
            now,
            timeout: NextTimeout {
                // Reserve time for the advertised socket rather than letting
                // an unreachable DNS address consume the whole deadline.
                after: if details.timeout.reason == ureq::Timeout::Connect {
                    details.timeout.after / 2
                } else {
                    details.timeout.after
                },
                ..details.timeout
            },
            current_time: details.current_time.clone(),
            run_connector: details.run_connector.clone(),
            register_shutdown: details.register_shutdown.clone(),
        };
        match self.inner.connect(&attempt, chained) {
            Err(error) if retryable_connect_error(&error) => {
                let now = (details.current_time)();
                let remaining = if details.timeout.after.is_not_happening() {
                    details.timeout.after
                } else {
                    use ureq::unversioned::transport::time::Instant;
                    let elapsed = match (details.now, now) {
                        (Instant::Exact(start), Instant::Exact(now)) => {
                            now.saturating_duration_since(start)
                        }
                        _ => Duration::ZERO,
                    };
                    let remaining = (*details.timeout.after).saturating_sub(elapsed);
                    if remaining.is_zero() {
                        return Err(error);
                    }
                    remaining.into()
                };
                log::info!(
                    "Connection to {}:{} failed ({error}); trying advertised address {}",
                    self.fallback.host,
                    self.fallback.port,
                    self.fallback.address
                );
                attempt.addrs = self.fallback.addresses();
                attempt.now = now;
                attempt.timeout.after = remaining;
                self.inner
                    .connect(&attempt, chained)
                    .map_err(|error| self.fallback.connect_error(error))
            }
            result => result,
        }
    }
}

/// Wraps each connection in a [`Stalling`] transport.
#[derive(Debug)]
struct StallLimit(Duration);

impl Connector<Box<dyn Transport>> for StallLimit {
    type Out = Stalling;

    fn connect(
        &self,
        _: &ConnectionDetails,
        chained: Option<Box<dyn Transport>>,
    ) -> std::result::Result<Option<Stalling>, ureq::Error> {
        Ok(chained.map(|inner| Stalling {
            inner,
            limit: self.0,
        }))
    }
}

/// A connection whose every send and receive gives up after `limit`
/// without progress.
#[derive(Debug)]
struct Stalling {
    inner: Box<dyn Transport>,
    limit: Duration,
}

impl Stalling {
    fn capped(&self, t: NextTimeout) -> NextTimeout {
        // The rest (a newer ureq's per-read and per-write limits) is for
        // the transport doing the I/O to apply, so it passes through.
        NextTimeout {
            after: (*t.after).min(self.limit).into(),
            ..t
        }
    }
}

impl Transport for Stalling {
    fn buffers(&mut self) -> &mut dyn Buffers {
        self.inner.buffers()
    }

    fn transmit_output(
        &mut self,
        amount: usize,
        timeout: NextTimeout,
    ) -> std::result::Result<(), ureq::Error> {
        let timeout = self.capped(timeout);
        self.inner.transmit_output(amount, timeout)
    }

    fn await_input(&mut self, timeout: NextTimeout) -> std::result::Result<bool, ureq::Error> {
        let timeout = self.capped(timeout);
        self.inner.await_input(timeout)
    }

    fn is_open(&mut self) -> bool {
        self.inner.is_open()
    }

    fn is_tls(&self) -> bool {
        self.inner.is_tls()
    }
}

/// HTTP client shared by the HTTP, WebDAV, DLNA and feed sources.
///
/// Cloning is cheap and shares the connection pool.
#[derive(Clone)]
pub struct HttpClient {
    agent: ureq::Agent,
    auth: Option<String>,
    /// The server `auth` is for: other origins a server links to (a CDN,
    /// another host's media or scripts) get no credentials.
    scope: Option<String>,
    /// Named credentials are not delegated to the HTTP library's redirect
    /// handling: an arbitrary custom token header might otherwise follow.
    headers: Vec<(String, String)>,
    /// How `auth` fares, when it is a user name and password.
    sign_in: Option<Arc<SignIn>>,
    opts: HttpOptions,
}

impl std::fmt::Debug for HttpClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpClient")
            .field("auth", &self.auth.as_ref().map(|_| "***"))
            .field("opts", &self.opts)
            .finish_non_exhaustive()
    }
}

impl HttpClient {
    /// Creates a client. `credentials` are sent as HTTP Basic auth with
    /// every request; credentials embedded in a URL are used when none are
    /// given here.
    pub fn new(opts: HttpOptions, credentials: Option<&Credentials>) -> HttpClient {
        HttpClient {
            agent: agent(&opts),
            auth: credentials.map(basic_auth_value),
            scope: None,
            headers: Vec::new(),
            sign_in: credentials.map(|_| Arc::default()),
            opts,
        }
    }

    /// The viewer opens the source: a password the server refused may be
    /// tried once more.
    pub(crate) fn ask_again(&self) {
        if let Some(sign_in) = &self.sign_in {
            sign_in.ask_again();
        }
    }

    /// Leaves redirects for the caller to validate before following them.
    pub(crate) fn without_redirects(mut self) -> Self {
        self.agent = agent_redirects(&self.opts, false);
        self
    }

    /// Sends the configured credentials only to `url`'s origin (scheme,
    /// host and port).
    pub fn scoped_to(mut self, url: &str) -> HttpClient {
        self.scope = Some(url.to_string());
        self
    }

    /// Creates a client with a custom `Authorization` header value sent with
    /// every request to `scope`'s origin. Used by sources that need a
    /// non-Basic auth scheme (e.g. the MediaBrowser `Authorization:
    /// MediaBrowser ...` header).
    pub fn new_with_header(
        opts: HttpOptions,
        auth_header: impl Into<String>,
        scope: &str,
    ) -> HttpClient {
        HttpClient {
            agent: agent(&opts),
            auth: Some(auth_header.into()),
            scope: Some(scope.to_string()),
            headers: Vec::new(),
            sign_in: None,
            opts,
        }
    }

    /// Sends named headers only to `scope`'s origin, including every range
    /// request. Same-origin redirects keep them; cross-origin redirects
    /// are refused rather than forwarding credentials or request bodies.
    pub fn new_with_headers(
        opts: HttpOptions,
        headers: Vec<(String, String)>,
        scope: &str,
    ) -> HttpClient {
        HttpClient {
            agent: agent_redirects(&opts, false),
            auth: None,
            scope: Some(scope.to_string()),
            headers,
            sign_in: None,
            opts,
        }
    }

    /// Uses an advertised socket address if DNS fails or the ordinary
    /// connection cannot be established, including its TLS handshake.
    /// Other origins still use ordinary DNS, including other ports on the
    /// same host. HTTPS keeps the original hostname and certificate checks.
    /// A client without a valid HTTP(S) scope is returned unchanged.
    pub fn with_address_fallback(mut self, address: SocketAddr) -> Self {
        let Some(scope) = self
            .scope
            .as_deref()
            .and_then(|scope| url::Url::parse(scope).ok())
        else {
            return self;
        };
        if !matches!(scope.scheme(), "http" | "https") {
            return self;
        }
        let (Some(host), Some(port)) = (scope.host_str(), scope.port_or_known_default()) else {
            return self;
        };
        let fallback = AddressFallback {
            scheme: scope.scheme().into(),
            host: host.into(),
            port,
            address,
        };
        let resolver = AddressFallbackResolver {
            resolver: DefaultResolver::default(),
            fallback: fallback.clone(),
        };
        let connector = AddressFallbackConnector {
            inner: crate::tls::connector(self.opts.insecure_tls),
            fallback,
        }
        .chain(StallLimit(self.opts.read_timeout));
        // Reuse the complete configuration, including redirect policy and
        // TLS verification, rather than constructing alternate TLS options.
        self.agent = ureq::Agent::with_parts(self.agent.config().clone(), connector, resolver);
        self
    }

    /// The options this client was created with.
    pub fn options(&self) -> &HttpOptions {
        &self.opts
    }

    fn retrying<T>(
        &self,
        url: &str,
        mut op: impl FnMut() -> std::result::Result<T, Failure>,
    ) -> Result<T> {
        let mut attempt = 0;
        loop {
            match op() {
                Ok(v) => return Ok(v),
                Err(Failure::Fatal(e)) => return Err(e),
                Err(Failure::Retry(e, after)) => {
                    if attempt >= self.opts.max_retries {
                        return Err(e);
                    }
                    let backoff = self
                        .opts
                        .retry_delay
                        .saturating_mul(1 << attempt.min(8))
                        .min(Duration::from_secs(5));
                    let delay = after.unwrap_or(backoff).min(Duration::from_secs(10));
                    log::debug!("retrying {} in {delay:?} after: {e}", redact(url));
                    std::thread::sleep(delay);
                    attempt += 1;
                }
            }
        }
    }

    /// Sends one request. Transient transport errors become `Retry`.
    fn send_once(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        unbounded_body: bool,
    ) -> std::result::Result<Response, Failure> {
        self.send_redirects(method, url, headers, body, unbounded_body, None, 0)
    }

    #[allow(clippy::too_many_arguments)]
    fn send_redirects(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        unbounded_body: bool,
        deadline: Option<Instant>,
        redirects: u8,
    ) -> std::result::Result<Response, Failure> {
        let (clean_url, url_creds) = split_credentials(url)?;
        let auth = self.auth.clone().filter(|_| {
            self.scope
                .as_deref()
                .is_none_or(|s| same_origin(s, &clean_url))
        });
        let sign_in = self.sign_in.as_deref().filter(|_| auth.is_some());
        let turn = match sign_in {
            Some(s) => s.begin(&redact(&clean_url)).map_err(Failure::Fatal)?,
            None => None,
        };
        let auth = auth.or_else(|| url_creds.as_ref().map(basic_auth_value));
        let mut builder = http::Request::builder().method(method).uri(&clean_url);
        for (k, v) in headers {
            builder = builder.header(*k, *v);
        }
        if self
            .scope
            .as_deref()
            .is_some_and(|s| same_origin(s, &clean_url))
        {
            for (k, v) in &self.headers {
                builder = builder.header(k.as_str(), v.as_str());
            }
        }
        if let Some(a) = &auth {
            builder = builder.header("Authorization", a.as_str());
            if a.starts_with("MediaBrowser ") {
                builder = builder.header("X-Emby-Authorization", a.as_str());
                if let Some(tok) = a.split("Token=\"").nth(1).and_then(|t| t.split('"').next()) {
                    builder = builder.header("X-Emby-Token", tok);
                }
            }
        }
        let build_err = |e: http::Error| Failure::Fatal(Error::invalid(url, e.to_string()));
        let result = match body {
            Some(b) => {
                let req = builder.body(b.to_vec()).map_err(build_err)?;
                self.agent.run(req)
            }
            None => {
                let req = builder.body(()).map_err(build_err)?;
                if let Some(deadline) = deadline {
                    let timeout = deadline.saturating_duration_since(Instant::now());
                    if timeout.is_zero() {
                        return Err(Error::Io(io::ErrorKind::TimedOut.into()).into());
                    }
                    let req = self
                        .agent
                        .configure_request(req)
                        .timeout_global(Some(timeout))
                        .build();
                    self.agent.run(req)
                } else if unbounded_body {
                    let req = self
                        .agent
                        .configure_request(req)
                        .timeout_recv_body(None)
                        .build();
                    self.agent.run(req)
                } else {
                    self.agent.run(req)
                }
            }
        };
        let response = result.map_err(|e| {
            if self.opts.reach_once && is_connect_error(&e) {
                log::warn!("no connection: {e}");
                return Failure::Fatal(Error::Unreachable(origin(&clean_url)));
            }
            if self.opts.reach_once && matches!(e, ureq::Error::Timeout(_)) {
                return Failure::Fatal(self.silent(&clean_url));
            }
            let err = Error::Http {
                url: redact(&clean_url),
                message: e.to_string(),
            };
            if is_transient_error(&e) {
                Failure::Retry(err, None)
            } else {
                Failure::Fatal(err)
            }
        })?;
        // An answer from elsewhere, after a redirect, never saw the password.
        if let Some(s) =
            sign_in.filter(|_| same_origin(&clean_url, &response.get_uri().to_string()))
        {
            if response.status().as_u16() != 401 {
                s.accepted();
            } else if s.refused() {
                return Err(Failure::Fatal(Error::SignInRefused(redact(&clean_url))));
            }
        }
        drop(turn);
        if !self.headers.is_empty()
            && matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308)
        {
            let Some(location) = response
                .headers()
                .get("location")
                .and_then(|h| h.to_str().ok())
            else {
                return Ok(response);
            };
            let next = url::Url::parse(&clean_url)
                .and_then(|base| base.join(location))
                .map_err(|_| Failure::Fatal(Error::invalid(url, "invalid HTTP redirect")))?;
            if !same_origin(&clean_url, next.as_str()) {
                return Err(Failure::Fatal(Error::invalid(
                    url,
                    "authenticated redirect changed origin",
                )));
            }
            if !next.username().is_empty() || next.password().is_some() {
                return Err(Failure::Fatal(Error::invalid(
                    url,
                    "HTTP redirect contains credentials",
                )));
            }
            if redirects >= 10 {
                return Err(Failure::Fatal(Error::invalid(
                    url,
                    "too many HTTP redirects",
                )));
            }
            let (method, body) = if response.status().as_u16() == 303
                || (matches!(response.status().as_u16(), 301 | 302) && method == "POST")
            {
                ("GET", None)
            } else {
                (method, body)
            };
            drop(response);
            return self.send_redirects(
                method,
                next.as_str(),
                headers,
                body,
                unbounded_body,
                deadline,
                redirects + 1,
            );
        }
        Ok(response)
    }

    /// Sends a request and reads the whole response body (at most `limit`
    /// bytes). Transient failures (including 408/429/5xx statuses) are
    /// retried; every other status is returned as is.
    pub fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        limit: u64,
    ) -> Result<HttpReply> {
        self.request_inner(method, url, headers, body, limit, true, |_| true)
            .map(|r| r.0)
    }

    /// Like [`HttpClient::request`], but a 5xx status is returned instead of
    /// retried: SOAP reports faults as `500` with a meaningful body.
    pub fn request_no_status_retry(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        limit: u64,
    ) -> Result<HttpReply> {
        self.request_inner(method, url, headers, body, limit, false, |_| true)
            .map(|r| r.0)
    }

    /// Like [`HttpClient::request`], but the body is only read when
    /// `want_body` accepts the response headers (lower-case names).
    /// Otherwise the reply comes back with an empty body and `false`, and
    /// the connection is dropped without downloading anything. Used to tell
    /// a JSON document from a media stream at an unknown URL.
    pub fn request_if(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        limit: u64,
        want_body: impl Fn(&HttpReply) -> bool,
    ) -> Result<(HttpReply, bool)> {
        self.request_inner(method, url, headers, body, limit, true, want_body)
    }

    #[allow(clippy::too_many_arguments)]
    fn request_inner(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        limit: u64,
        retry_status: bool,
        want_body: impl Fn(&HttpReply) -> bool,
    ) -> Result<(HttpReply, bool)> {
        self.retrying(url, || {
            let resp = self.send_once(method, url, headers, body, false)?;
            let status = resp.status().as_u16();
            let retry_after = retry_after(&resp);
            let headers = resp
                .headers()
                .iter()
                .map(|(k, v)| {
                    (
                        k.as_str().to_ascii_lowercase(),
                        String::from_utf8_lossy(v.as_bytes()).into_owned(),
                    )
                })
                .collect();
            let mut reply = HttpReply {
                status,
                headers,
                body: Vec::new(),
            };
            if retry_status && is_transient_status(status) {
                return Err(Failure::Retry(
                    Error::HttpStatus {
                        status,
                        url: redact(url),
                    },
                    retry_after,
                ));
            }
            if !want_body(&reply) {
                return Ok((reply, false));
            }
            reply.body = read_body(resp.into_body().into_reader(), limit).map_err(|e| {
                Failure::Retry(
                    Error::Http {
                        url: redact(url),
                        message: format!("reading body: {e}"),
                    },
                    None,
                )
            })?;
            Ok((reply, true))
        })
    }

    /// GETs a URL and returns its body (at most `limit` bytes); non-2xx
    /// statuses are errors.
    pub fn get_bytes(&self, url: &str, limit: u64) -> Result<Vec<u8>> {
        Ok(self
            .request("GET", url, &[], None, limit)?
            .error_for_status(url)?
            .body)
    }

    /// GETs a URL as text (at most 32 MiB).
    pub fn get_text(&self, url: &str) -> Result<String> {
        let body = self.get_bytes(url, 32 << 20)?;
        Ok(String::from_utf8_lossy(&body).into_owned())
    }

    /// A seek preview has a short deadline and never retries once abandoned.
    /// Return only a complete, bounded sheet for the image decoder.
    pub(crate) fn get_trickplay_sheet(
        &self,
        url: &str,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>> {
        self.get_trickplay_bytes(url, None, cancelled)
    }

    /// Bytes `start..end` of a file of seek previews (a picture inside a
    /// BIF file, or its index). A server that would send the whole file
    /// instead is refused, as that could be a long download.
    pub(crate) fn get_trickplay_range(
        &self,
        url: &str,
        (start, end): (u64, u64),
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>> {
        let bytes = self.get_trickplay_bytes(url, Some((start, end)), cancelled)?;
        if bytes.len() as u64 != end - start {
            return Err(Error::parse(
                "seek preview",
                "the server sent another length",
            ));
        }
        Ok(bytes)
    }

    fn get_trickplay_bytes(
        &self,
        url: &str,
        range: Option<(u64, u64)>,
        cancelled: &dyn Fn() -> bool,
    ) -> Result<Vec<u8>> {
        let check = || {
            if cancelled() {
                Err(io::Error::from(io::ErrorKind::Interrupted))
            } else {
                Ok(())
            }
        };
        check()?;
        if range
            .is_some_and(|(start, end)| end <= start || end - start > crate::TRICKPLAY_SHEET_BYTES)
        {
            return Err(Error::parse("seek preview", "a range out of bounds"));
        }
        let deadline = Instant::now() + Duration::from_secs(8);
        let bytes = range.map(|(start, end)| format!("bytes={start}-{}", end - 1));
        let mut headers = vec![("Accept", "image/jpeg, image/png, image/webp, */*")];
        if let Some(bytes) = &bytes {
            headers.push(("Range", bytes.as_str()));
            headers.push(("Accept-Encoding", "identity"));
        }
        let response = self.get_with_deadline(url, &headers, deadline)?;
        let status = response.status().as_u16();
        if let Some(error) = status_error(status, url) {
            return Err(error);
        }
        if range.is_some() && status != 206 {
            return Err(Error::parse(
                "seek preview",
                "the server doesn't send parts of files",
            ));
        }
        let too_large = || Error::parse("seek preview sheet", "compressed image exceeds the limit");
        let limit = crate::TRICKPLAY_SHEET_BYTES;
        if response
            .headers()
            .get(http::header::CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok())
            .is_some_and(|size| size > limit)
        {
            return Err(too_large());
        }
        let mut reader = response.into_body().into_reader();
        let mut bytes = Vec::new();
        let mut chunk = [0; 32 * 1024];
        loop {
            check()?;
            let read = reader.read(&mut chunk)?;
            if read == 0 {
                return Ok(bytes);
            }
            if bytes.len() as u64 + read as u64 > limit {
                return Err(too_large());
            }
            bytes.extend_from_slice(&chunk[..read]);
        }
    }

    /// Opens a URL for random access.
    pub fn open(&self, url: &str) -> Result<HttpFile> {
        HttpFile::open(self, url)
    }

    /// Opens the video at a web address: a file, a stream of no known length,
    /// or one in pieces, whose playlist it is (HLS).
    pub fn open_video(&self, url: &str) -> Result<Arc<dyn ByteSource>> {
        let first = HttpClient::new(
            HttpOptions {
                connect_timeout: REACH,
                reach_once: true,
                ..self.opts.clone()
            },
            None,
        );
        let (probe, at, converted) = ask(&first, url, self.block(), true)?;
        let (size, mut body) = match probe {
            Probe::Ranged(_, ref first) if hls::is_playlist(first) => {
                let (at, text) = self.get_page(url, hls::MAX_PLAYLIST)?;
                return HlsStream::open(self, &at, &String::from_utf8_lossy(&text));
            }
            Probe::Plain(Some(size), body) if converted => {
                log::info!("{}: converted as it is sent", redact(url));
                return Ok(Arc::new(Converted::new(self, url, size, body)));
            }
            Probe::Plain(size, body) => (size, body),
            probe => return Ok(Arc::new(HttpFile::probed(self, url, probe)?)),
        };
        // No more than that, as a live stream takes long to fill a block.
        let mut start = Vec::new();
        body.by_ref()
            .take(16)
            .read_to_end(&mut start)
            .map_err(|e| match timed_out(&e) {
                true => self.silent(url),
                false => e.into(),
            })?;
        let mut body = Box::new(io::Cursor::new(start.clone()).chain(body));
        if hls::is_playlist(&start) {
            let text = read_body(&mut body, hls::MAX_PLAYLIST)?;
            return HlsStream::open(self, &at, &String::from_utf8_lossy(&text));
        }
        if size.is_some() {
            let probe = Probe::Plain(size, body);
            return Ok(Arc::new(HttpFile::probed(self, url, probe)?));
        }
        log::info!("{}: a stream of unknown length", redact(url));
        Ok(Streamed::web(body, redact(url)))
    }

    fn silent(&self, url: &str) -> Error {
        Error::Silent {
            server: origin(url),
            seconds: self.opts.read_timeout.as_secs(),
        }
    }

    /// The first block a file is opened with.
    fn block(&self) -> u64 {
        self.opts.cache.block_size.max(4096) as u64
    }

    /// The body at `url` (at most `limit` bytes), and the address it came
    /// from after redirects.
    pub(crate) fn get_page(&self, url: &str, limit: u64) -> Result<(String, Vec<u8>)> {
        self.retrying(url, || {
            let resp = self.send_once("GET", url, &[], None, false)?;
            let resp = answered(resp, url)?;
            let at = resp.get_uri().to_string();
            let body = read_body(resp.into_body().into_reader(), limit).map_err(|e| {
                Failure::Retry(
                    Error::Http {
                        url: redact(url),
                        message: format!("reading body: {e}"),
                    },
                    None,
                )
            })?;
            Ok((at, body))
        })
    }

    /// GETs the file at `url` from byte `start` on, all of it or `len` bytes,
    /// to read as it arrives, and how many bytes come if the server says.
    pub(crate) fn get_part(
        &self,
        url: &str,
        start: u64,
        len: Option<u64>,
    ) -> Result<(Box<dyn Read + Send>, Option<u64>)> {
        let range = match len {
            Some(len) => Some(format!(
                "bytes={start}-{}",
                start.saturating_add(len.max(1) - 1)
            )),
            None => (start > 0).then(|| format!("bytes={start}-")),
        };
        let headers: Vec<_> = range.iter().map(|r| ("Range", r.as_str())).collect();
        let resp = self.retrying(url, || {
            answered(self.send_once("GET", url, &headers, None, true)?, url)
        })?;
        let header = |name: &str| resp.headers().get(name).and_then(|v| v.to_str().ok());
        let mut size: Option<u64> = header("content-length").and_then(|v| v.trim().parse().ok());
        let from = match header("content-range").and_then(parse_content_range) {
            Some(ContentRange {
                range: Some((from, _)),
                ..
            }) if resp.status().as_u16() == 206 => from,
            // The whole file, whatever was asked.
            _ => 0,
        };
        let Some(before) = start.checked_sub(from) else {
            return Err(Error::Http {
                url: redact(url),
                message: format!("asked for byte {start}, server sent bytes from {from}"),
            });
        };
        let mut body = resp.into_body().into_reader();
        io::copy(&mut body.by_ref().take(before), &mut io::sink())?;
        size = size.map(|s| s.saturating_sub(before));
        Ok(match len {
            Some(len) => (Box::new(body.take(len)), Some(len)),
            None => (Box::new(body), size),
        })
    }

    /// Opens `url` to read it whole, in order, for a download: pieces
    /// fetched well ahead over several connections, whatever the source's
    /// parallel downloads switch says (that is for playback).
    pub(crate) fn open_bulk(&self, url: &str) -> Result<Arc<dyn ByteSource>> {
        let piece = crate::bulk::PIECE;
        let (fetcher, first) = probe(self, url, piece)?;
        let first = whole_start(&fetcher, &first, piece).then_some(first);
        Ok(Arc::new(crate::bulk::BulkSource::new(fetcher, first)))
    }

    /// Reads a bounded metadata response without retrying or renewing an
    /// authenticated session, for the original-file identification path.
    pub(crate) fn get_before(
        &self,
        url: &str,
        deadline: Instant,
        limit: u64,
    ) -> Result<Option<Vec<u8>>> {
        let response = self.get_with_deadline(url, &[("Accept", "application/json")], deadline)?;
        if !response.status().is_success() {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        response
            .into_body()
            .into_reader()
            .take(limit + 1)
            .read_to_end(&mut bytes)?;
        Ok((bytes.len() as u64 <= limit).then_some(bytes))
    }

    fn get_with_deadline(
        &self,
        url: &str,
        headers: &[(&str, &str)],
        deadline: Instant,
    ) -> Result<Response> {
        self.send_redirects("GET", url, headers, None, false, Some(deadline), 0)
            .map_err(|e| match e {
                Failure::Retry(e, _) | Failure::Fatal(e) => e,
            })
    }

    /// Opens an already identified original file for bounded fingerprinting.
    /// The first range is kept for reuse. No sequential fallback, read-ahead
    /// or retry may turn a fingerprint into a video download.
    pub(crate) fn open_original(
        &self,
        url: &str,
        deadline: Instant,
    ) -> Result<Option<Arc<dyn ByteSource>>> {
        let Some(first) = self.original_range(url, deadline, 0, REGION)? else {
            return Ok(None);
        };
        Ok(Some(Arc::new(OriginalHttpFile {
            client: self.clone(),
            url: url.to_owned(),
            deadline,
            first,
            requests_left: AtomicUsize::new(7),
        })))
    }

    fn original_range(
        &self,
        url: &str,
        deadline: Instant,
        start: u64,
        len: usize,
    ) -> Result<Option<OriginalRange>> {
        let end = start + len as u64 - 1;
        let range = format!("bytes={start}-{end}");
        let response = self.get_with_deadline(
            url,
            &[("Range", &range), ("Accept-Encoding", "identity")],
            deadline,
        )?;
        if response.status().as_u16() != 206 {
            return Ok(None);
        }
        let header = |key: &str| {
            response
                .headers()
                .get(key)
                .and_then(|value| value.to_str().ok())
        };
        let Some(ContentRange {
            range: Some((from, to)),
            total: Some(size),
        }) = header("content-range").and_then(parse_content_range)
        else {
            return Ok(None);
        };
        if from != start
            || to > end
            || to >= size
            || size < 2 * REGION as u64
            || header("content-encoding").is_some_and(|v| !v.eq_ignore_ascii_case("identity"))
        {
            return Ok(None);
        }
        let modified = header("last-modified").and_then(crate::timeutil::parse_http_date);
        let etag = header("etag").map(str::to_owned);
        let mut bytes = vec![0; (to - from + 1) as usize];
        response.into_body().into_reader().read_exact(&mut bytes)?;
        Ok(Some(OriginalRange {
            size,
            modified,
            etag,
            bytes,
        }))
    }
}

struct OriginalRange {
    size: u64,
    modified: Option<i64>,
    etag: Option<String>,
    bytes: Vec<u8>,
}

struct OriginalHttpFile {
    client: HttpClient,
    url: String,
    deadline: Instant,
    first: OriginalRange,
    requests_left: AtomicUsize,
}

impl ByteSource for OriginalHttpFile {
    fn size(&self) -> Option<u64> {
        Some(self.first.size)
    }

    fn modified(&self) -> Option<i64> {
        self.first.modified
    }

    fn efficient_random_access(&self) -> bool {
        true
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        if offset >= self.first.size || buf.is_empty() {
            return Ok(0);
        }
        if offset < self.first.bytes.len() as u64 {
            let cached = &self.first.bytes[offset as usize..];
            let len = cached.len().min(buf.len());
            buf[..len].copy_from_slice(&cached[..len]);
            return Ok(len);
        }
        self.requests_left
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |left| {
                left.checked_sub(1)
            })
            .map_err(|_| io::Error::other("fingerprint range request budget exhausted"))?;
        let len = buf
            .len()
            .min(REGION)
            .min((self.first.size - offset).try_into().unwrap_or(usize::MAX));
        let range = self
            .client
            .original_range(&self.url, self.deadline, offset, len)?
            .filter(|range| {
                (range.size, range.modified, &range.etag)
                    == (self.first.size, self.first.modified, &self.first.etag)
            })
            .ok_or(io::ErrorKind::InvalidData)?;
        buf[..range.bytes.len()].copy_from_slice(&range.bytes);
        Ok(range.bytes.len())
    }

    fn describe(&self) -> String {
        redact(&self.url)
    }

    fn remote(&self) -> bool {
        true
    }
}

impl HttpClient {
    /// GETs `url` to read its body as it arrives, with no ranges and no
    /// cache: a server's live transcode, which sends no faster than it
    /// encodes. A read waits only for the next bytes the server sends.
    pub fn get_stream(&self, url: &str) -> Result<Box<dyn Read + Send>> {
        let resp = self.retrying(url, || {
            answered(self.send_once("GET", url, &[], None, true)?, url)
        })?;
        Ok(Box::new(resp.into_body().into_reader()))
    }
}

/// The server of `url`, without the rest of the address.
fn origin(url: &str) -> String {
    match url::Url::parse(url) {
        Ok(u) => u.origin().ascii_serialization(),
        Err(_) => redact(url),
    }
}

/// `resp`, unless its status means failure.
fn answered(resp: Response, url: &str) -> std::result::Result<Response, Failure> {
    let status = resp.status().as_u16();
    if is_transient_status(status) {
        return Err(Failure::Retry(
            Error::HttpStatus {
                status,
                url: redact(url),
            },
            retry_after(&resp),
        ));
    }
    status_error(status, url).map_or(Ok(resp), |e| Err(Failure::Fatal(e)))
}

fn retry_after(resp: &Response) -> Option<Duration> {
    resp.headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

/// Reads a body to its end, keeping at most `limit` bytes. Reading to EOF
/// lets the agent return the connection to its pool; when the body is
/// longer than `limit` the rest is abandoned (and the connection closed).
fn read_body(mut reader: impl Read, limit: u64) -> io::Result<Vec<u8>> {
    let mut out = Vec::new();
    (&mut reader).take(limit).read_to_end(&mut out)?;
    if out.len() as u64 == limit {
        // Probe for EOF so a body of exactly `limit` bytes is fully consumed.
        let mut probe = [0u8; 1];
        let _ = reader.read(&mut probe);
    }
    Ok(out)
}

/// Parsed `Content-Range` header.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContentRange {
    /// First and last byte, `None` for `bytes */total`.
    pub range: Option<(u64, u64)>,
    /// Complete length, `None` for `*`.
    pub total: Option<u64>,
}

pub(crate) fn parse_content_range(v: &str) -> Option<ContentRange> {
    let v = v.trim();
    let rest = v.strip_prefix("bytes")?.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest).trim();
    let (range, total) = rest.split_once('/')?;
    let total = match total.trim() {
        "*" => None,
        t => Some(t.parse().ok()?),
    };
    let range = match range.trim() {
        "*" => None,
        r => {
            let (a, b) = r.split_once('-')?;
            let (a, b) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
            if b < a {
                return None;
            }
            Some((a, b))
        }
    };
    Some(ContentRange { range, total })
}

struct Stream {
    reader: Box<dyn Read + Send>,
    pos: u64,
}

/// Range fetcher behind [`HttpFile`].
struct HttpFetcher {
    client: HttpClient,
    url: String,
    size: Option<u64>,
    ranges: bool,
    stream: Mutex<Option<Stream>>,
}

impl HttpFetcher {
    fn display(&self) -> String {
        redact(&self.url)
    }

    /// `len` bytes from `offset`, fewer only at the end of the file. A server
    /// that serves smaller ranges than asked is asked again for the rest.
    fn fetch_range(&self, offset: u64, len: usize) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        while out.len() < len {
            let (part, capped) =
                self.fetch_range_once(offset + out.len() as u64, len - out.len())?;
            out.extend_from_slice(&part);
            if !capped || part.is_empty() {
                break;
            }
        }
        Ok(out)
    }

    /// One range request: the bytes, and whether the server sent a smaller
    /// range than asked for (and has more).
    fn fetch_range_once(&self, offset: u64, len: usize) -> Result<(Vec<u8>, bool)> {
        let mut end = offset + len as u64 - 1;
        if let Some(size) = self.size {
            if offset >= size {
                return Ok((Vec::new(), false));
            }
            end = end.min(size - 1);
        }
        let range = format!("bytes={offset}-{end}");
        let want = (end - offset + 1) as usize;
        self.client.retrying(&self.url, || {
            let resp = self.client.send_once(
                "GET",
                &self.url,
                &[("Range", range.as_str())],
                None,
                false,
            )?;
            let status = resp.status().as_u16();
            let cr = resp
                .headers()
                .get("content-range")
                .and_then(|v| v.to_str().ok())
                .and_then(parse_content_range);
            let after = retry_after(&resp);
            let io_retry = |e: io::Error| {
                Failure::Retry(
                    Error::Http {
                        url: self.display(),
                        message: format!("reading range {range}: {e}"),
                    },
                    None,
                )
            };
            match status {
                206 => {
                    let served = cr.and_then(|c| c.range);
                    if let Some((start, _)) = served
                        && start != offset
                    {
                        return Err(Failure::Fatal(Error::Http {
                            url: self.display(),
                            message: format!("asked for {range}, server sent bytes from {start}"),
                        }));
                    }
                    // Some servers cap the size of a range.
                    let capped = served
                        .filter(|&(_, last)| last < end)
                        .map(|(_, last)| (last + 1 - offset) as usize);
                    let expect = capped.unwrap_or(want);
                    let data = read_body(resp.into_body().into_reader(), expect as u64)
                        .map_err(io_retry)?;
                    let at_eof = self.size.is_some_and(|s| offset + data.len() as u64 >= s);
                    if data.len() < expect && !at_eof && (self.size.is_some() || capped.is_some()) {
                        return Err(Failure::Retry(
                            Error::Http {
                                url: self.display(),
                                message: format!(
                                    "short range response: {} of {expect} bytes",
                                    data.len()
                                ),
                            },
                            None,
                        ));
                    }
                    Ok((data, capped.is_some()))
                }
                416 => {
                    let _ = read_body(resp.into_body().into_reader(), 64 << 10);
                    Ok((Vec::new(), false))
                }
                200 if offset == 0 => {
                    // Range ignored for this request; the start of the
                    // body is still the data we asked for.
                    read_body(resp.into_body().into_reader(), want as u64)
                        .map(|d| (d, false))
                        .map_err(io_retry)
                }
                s => Err(self.refused(s, after)),
            }
        })
    }

    /// What a range request's status means when it isn't the data asked for.
    fn refused(&self, status: u16, after: Option<Duration>) -> Failure {
        match status {
            200 => Failure::Fatal(Error::Unsupported(format!(
                "{} stopped honouring range requests",
                self.display()
            ))),
            s if is_transient_status(s) => Failure::Retry(
                Error::HttpStatus {
                    status: s,
                    url: self.display(),
                },
                after,
            ),
            s => Failure::Fatal(status_error(s, &self.url).unwrap_or(Error::HttpStatus {
                status: s,
                url: self.display(),
            })),
        }
    }

    /// Starts one request for `len` bytes at `offset`, with no overall
    /// deadline on its body: it can run long, or sit unread while the cache
    /// is full. A server that stops sending still fails it at the read
    /// timeout.
    fn open_long_range(&self, offset: u64, len: u64) -> Result<RangeBody> {
        let size = self
            .size
            .ok_or_else(|| Error::Unsupported(format!("{}: size unknown", self.display())))?;
        let end = (offset + len - 1).min(size.saturating_sub(1));
        let range = format!("bytes={offset}-{end}");
        self.client.retrying(&self.url, || {
            let resp = self.client.send_once(
                "GET",
                &self.url,
                &[("Range", range.as_str())],
                None,
                true,
            )?;
            let status = resp.status().as_u16();
            if status != 206 {
                return Err(self.refused(status, retry_after(&resp)));
            }
            let served = resp
                .headers()
                .get("content-range")
                .and_then(|v| v.to_str().ok())
                .and_then(parse_content_range)
                .and_then(|c| c.range);
            if let Some((start, _)) = served
                && start != offset
            {
                return Err(Failure::Fatal(Error::Http {
                    url: self.display(),
                    message: format!("asked for {range}, server sent bytes from {start}"),
                }));
            }
            let last = served.map_or(end, |(_, last)| last.min(end));
            Ok(RangeBody {
                reader: Box::new(resp.into_body().into_reader()),
                len: last + 1 - offset,
            })
        })
    }

    fn fetch_streaming(&self, offset: u64, len: usize) -> Result<Vec<u8>> {
        let mut guard = lock(&self.stream);
        let max_skip = self.client.opts.max_forward_skip;
        let reopen = match guard.as_ref() {
            Some(s) => offset < s.pos,
            None => true,
        };
        if reopen {
            // Without ranges the only way back is to restart the download
            // from byte 0, which is only reasonable near the start.
            if offset > max_skip {
                return Err(Error::Unsupported(match guard.as_ref() {
                    Some(s) => format!(
                        "{} does not support range requests: cannot seek backward from byte {} to {offset}",
                        self.display(),
                        s.pos
                    ),
                    None => format!(
                        "{} does not support range requests: cannot seek to byte {offset}",
                        self.display()
                    ),
                }));
            }
            log::debug!(
                "{}: no range support, restarting stream to reach byte {offset}",
                self.display()
            );
            let resp = self.client.retrying(&self.url, || {
                let resp = self.client.send_once("GET", &self.url, &[], None, true)?;
                let status = resp.status().as_u16();
                if is_transient_status(status) {
                    return Err(Failure::Retry(
                        Error::HttpStatus {
                            status,
                            url: self.display(),
                        },
                        retry_after(&resp),
                    ));
                }
                if let Some(e) = status_error(status, &self.url) {
                    return Err(Failure::Fatal(e));
                }
                Ok(resp)
            })?;
            *guard = Some(Stream {
                reader: Box::new(resp.into_body().into_reader()),
                pos: 0,
            });
        }
        let Some(stream) = guard.as_mut() else {
            return Err(Error::Unsupported("stream unavailable".into()));
        };
        if offset - stream.pos > max_skip {
            return Err(Error::Unsupported(format!(
                "{} does not support range requests; refusing to skip {} bytes",
                self.display(),
                offset - stream.pos
            )));
        }
        let skip = offset - stream.pos;
        let skipped = io::copy(&mut (&mut stream.reader).take(skip), &mut io::sink());
        let result = skipped.and_then(|n| {
            stream.pos += n;
            if n < skip {
                return Ok(Vec::new());
            }
            let mut out = Vec::with_capacity(len);
            (&mut stream.reader)
                .take(len as u64)
                .read_to_end(&mut out)?;
            stream.pos += out.len() as u64;
            Ok(out)
        });
        result.map_err(|e| {
            // The stream is unusable after an error; a later read reopens it.
            *guard = None;
            Error::Http {
                url: self.display(),
                message: format!("stream read failed: {e}"),
            }
        })
    }
}

impl RangeFetch for HttpFetcher {
    fn fetch(&self, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        let r = if self.ranges {
            self.fetch_range(offset, len)
        } else {
            self.fetch_streaming(offset, len)
        };
        r.map_err(io::Error::from)
    }

    fn size(&self) -> Option<u64> {
        self.size
    }

    fn describe(&self) -> String {
        self.display()
    }

    fn sequential_only(&self) -> bool {
        !self.ranges
    }

    fn long_ranges(&self) -> bool {
        self.ranges && self.size.is_some()
    }

    fn open_range(&self, offset: u64, len: u64) -> io::Result<RangeBody> {
        self.open_long_range(offset, len).map_err(io::Error::from)
    }
}

/// A file read over HTTP(S) with Range requests, a block cache and
/// read-ahead. See the [module documentation](self).
pub struct HttpFile {
    src: CachedSource<HttpFetcher>,
}

/// How a server answered the first request for a file.
enum Probe {
    /// It sends parts of files: the size, and the first part.
    Ranged(Option<u64>, Vec<u8>),
    /// It sends the file from the start, with its size if it says so.
    Plain(Option<u64>, Box<dyn Read + Send>),
}

/// Opens `url` with one request (`Range: bytes=0-<bs>`) that learns the
/// size and whether ranges work, and reads the first `bs` bytes: the fetcher
/// for the rest, and those bytes.
fn probe(client: &HttpClient, url: &str, bs: u64) -> Result<(HttpFetcher, Vec<u8>)> {
    let (probe, ..) = ask(client, url, bs, false)?;
    probed(client, url, bs, probe)
}

/// The first request of [`probe`]: the answer, the address it came from after
/// redirects, and whether it is converted as it is sent.
///
/// `whole` asks for all of the file, as DLNA players do: the answer to that
/// can be read on, where a second request would start a second conversion.
fn ask(client: &HttpClient, url: &str, bs: u64, whole: bool) -> Result<(Probe, String, bool)> {
    // Embedded `user:pass@` stays in the URL: `send_once` strips it into
    // an Authorization header on every request.
    let range = match whole {
        true => "bytes=0-".to_owned(),
        false => format!("bytes=0-{}", bs - 1),
    };
    let mut headers = vec![("Range", range.as_str())];
    if whole {
        headers.push(("getcontentFeatures.dlna.org", "1"));
    }
    let display = redact(url);
    client.retrying(url, || {
        let resp = client.send_once("GET", url, &headers, None, true)?;
        let at = resp.get_uri().to_string();
        let status = resp.status().as_u16();
        let cr = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .and_then(parse_content_range);
        match status {
            206 => {
                let total = cr.and_then(|c| c.total);
                let converted = resp
                    .headers()
                    .get("contentfeatures.dlna.org")
                    .and_then(|v| v.to_str().ok())
                    .is_some_and(|v| v.contains("DLNA.ORG_CI=1"));
                if whole && converted && total.is_some() {
                    let body = Box::new(resp.into_body().into_reader());
                    return Ok((Probe::Plain(total, body), at, true));
                }
                let want = total.map_or(bs, |t| t.min(bs));
                let data = read_body(resp.into_body().into_reader(), want).map_err(|e| {
                    Failure::Retry(
                        Error::Http {
                            url: display.clone(),
                            message: e.to_string(),
                        },
                        None,
                    )
                })?;
                Ok((Probe::Ranged(total, data), at, false))
            }
            416 => {
                let total = cr.and_then(|c| c.total).unwrap_or(0);
                let _ = read_body(resp.into_body().into_reader(), 64 << 10);
                Ok((Probe::Ranged(Some(total), Vec::new()), at, false))
            }
            200 => {
                let len = resp
                    .headers()
                    .get("content-length")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.trim().parse().ok());
                let body = Box::new(resp.into_body().into_reader());
                Ok((Probe::Plain(len, body), at, false))
            }
            s if is_transient_status(s) => Err(Failure::Retry(
                Error::HttpStatus {
                    status: s,
                    url: display.clone(),
                },
                retry_after(&resp),
            )),
            s => Err(Failure::Fatal(status_error(s, url).unwrap_or(
                Error::HttpStatus {
                    status: s,
                    url: display.clone(),
                },
            ))),
        }
    })
}

/// The rest of [`probe`].
fn probed(client: &HttpClient, url: &str, bs: u64, probe: Probe) -> Result<(HttpFetcher, Vec<u8>)> {
    let url = url.to_string();
    let display = redact(&url);
    Ok(match probe {
        Probe::Ranged(size, first) => (
            HttpFetcher {
                client: client.clone(),
                url,
                size,
                ranges: true,
                stream: Mutex::new(None),
            },
            first,
        ),
        Probe::Plain(size, mut reader) => {
            log::info!("{display}: server ignores range requests; streaming sequentially");
            let mut first = Vec::new();
            (&mut reader)
                .take(bs)
                .read_to_end(&mut first)
                .map_err(|e| Error::Http {
                    url: display.clone(),
                    message: e.to_string(),
                })?;
            // A short first block means we already have the whole file.
            let size = if (first.len() as u64) < bs {
                Some(first.len() as u64)
            } else {
                size
            };
            let pos = first.len() as u64;
            (
                HttpFetcher {
                    client: client.clone(),
                    url,
                    size,
                    ranges: false,
                    stream: Mutex::new(Some(Stream { reader, pos })),
                },
                first,
            )
        }
    })
}

/// Whether `first`, read by [`probe`] for `bs` bytes, may stand for the
/// start of the file: all of it there, as a server that caps its ranges or
/// broke off sends less. Without ranges it is all there is.
fn whole_start(fetcher: &HttpFetcher, first: &[u8], bs: u64) -> bool {
    if !fetcher.ranges {
        return !first.is_empty();
    }
    first.len() as u64 == fetcher.size.map_or(bs, |s| s.min(bs))
}

impl HttpFile {
    /// Opens `url` with one probe request (`Range: bytes=0-<block>`) that
    /// learns the size, whether ranges work, and fills the first block.
    pub fn open(client: &HttpClient, url: &str) -> Result<HttpFile> {
        let (probe, ..) = ask(client, url, client.block(), false)?;
        HttpFile::probed(client, url, probe)
    }

    fn probed(client: &HttpClient, url: &str, probe: Probe) -> Result<HttpFile> {
        let bs = client.block();
        let (fetcher, first) = probed(client, url, bs, probe)?;
        let whole = whole_start(&fetcher, &first, bs);
        let src = CachedSource::new(fetcher, &client.opts.cache);
        if whole {
            src.seed(0, first);
        }
        Ok(HttpFile { src })
    }

    /// True when the server honours Range requests (random access works).
    pub fn supports_ranges(&self) -> bool {
        self.src.fetcher().ranges
    }

    /// Cache counters for this file.
    pub fn stats(&self) -> CacheStats {
        self.src.stats()
    }

    /// Bytes per cache block.
    pub fn block_size(&self) -> u64 {
        self.src.block_size()
    }
}

impl ByteSource for HttpFile {
    fn remote(&self) -> bool {
        true
    }

    fn efficient_random_access(&self) -> bool {
        self.supports_ranges()
    }

    fn net(&self) -> Option<Arc<fp_core::NetCounters>> {
        self.src.net()
    }

    fn size(&self) -> Option<u64> {
        self.src.size()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.src.read_at(offset, buf)
    }

    fn describe(&self) -> String {
        self.src.describe()
    }
}

impl std::fmt::Debug for HttpFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpFile")
            .field("url", &self.src.describe())
            .field("size", &self.src.size())
            .field("ranges", &self.supports_ranges())
            .finish()
    }
}

/// Gives a new address for a file whose download links expire.
pub type Renew = Arc<dyn Fn() -> Result<String> + Send + Sync>;

impl HttpFile {
    /// Opens `url` like [`HttpFile::open`], for a link that expires (a cloud
    /// drive's download link): once it is `max_age` old, or the server turns
    /// it away (401, 403, 404, 410), `renew` gives a new one and the read is
    /// asked again there. A server without ranges reads as [`HttpFile::open`]
    /// does, from the one link.
    pub fn open_renewing(
        client: &HttpClient,
        url: &str,
        renew: Renew,
        max_age: Duration,
    ) -> Result<Arc<dyn ByteSource>> {
        let bs = client.block();
        let (fetcher, first) = probe(client, url, bs)?;
        let whole = whole_start(&fetcher, &first, bs);
        if !fetcher.ranges {
            let src = CachedSource::new(fetcher, &client.opts.cache);
            if whole {
                src.seed(0, first);
            }
            return Ok(Arc::new(HttpFile { src }));
        }
        let fetcher = RenewingFetcher {
            client: client.clone(),
            size: fetcher.size,
            current: Mutex::new((Arc::new(fetcher), Instant::now())),
            renew,
            max_age,
        };
        let src = CachedSource::new(fetcher, &client.opts.cache);
        if whole {
            src.seed(0, first);
        }
        Ok(Arc::new(RenewingFile { src }))
    }
}

/// The fetcher for a link that honours ranges.
fn ranged(client: &HttpClient, url: String, size: Option<u64>) -> HttpFetcher {
    HttpFetcher {
        client: client.clone(),
        url,
        size,
        ranges: true,
        stream: Mutex::new(None),
    }
}

/// Range fetcher behind [`HttpFile::open_renewing`].
struct RenewingFetcher {
    client: HttpClient,
    size: Option<u64>,
    /// The link read from, and when it was got.
    current: Mutex<(Arc<HttpFetcher>, Instant)>,
    renew: Renew,
    max_age: Duration,
}

impl RenewingFetcher {
    /// The link to read from: a new one first once it is old. A link that
    /// can't be renewed then is read until the server turns it away.
    fn current(&self) -> Arc<HttpFetcher> {
        let (fetcher, at) = lock(&self.current).clone();
        if at.elapsed() < self.max_age {
            return fetcher;
        }
        self.renewed(&fetcher).unwrap_or_else(|e| {
            log::debug!("{}: renewing its link: {e}", fetcher.display());
            let mut current = lock(&self.current);
            if Arc::ptr_eq(&current.0, &fetcher) {
                current.1 = Instant::now();
            }
            fetcher
        })
    }

    /// A new link in place of `stale`, unless another read already got one.
    fn renewed(&self, stale: &Arc<HttpFetcher>) -> io::Result<Arc<HttpFetcher>> {
        let mut current = lock(&self.current);
        if !Arc::ptr_eq(&current.0, stale) {
            return Ok(current.0.clone());
        }
        let url = (self.renew)()?;
        let fetcher = Arc::new(ranged(&self.client, url, self.size));
        log::debug!("{}: download link renewed", fetcher.display());
        *current = (fetcher.clone(), Instant::now());
        Ok(fetcher)
    }

    /// Runs `op` on the current link, and once more on a new one when the
    /// server turned that away.
    fn with<T>(&self, op: impl Fn(&HttpFetcher) -> Result<T>) -> io::Result<T> {
        let fetcher = self.current();
        match op(&fetcher) {
            Err(Error::Auth(_) | Error::NotFound(_)) => {
                let renewed = self.renewed(&fetcher)?;
                Ok(op(&renewed)?)
            }
            r => Ok(r?),
        }
    }
}

impl RangeFetch for RenewingFetcher {
    fn fetch(&self, offset: u64, len: usize) -> io::Result<Vec<u8>> {
        if len == 0 {
            return Ok(Vec::new());
        }
        self.with(|f| f.fetch_range(offset, len))
    }

    fn size(&self) -> Option<u64> {
        self.size
    }

    fn describe(&self) -> String {
        lock(&self.current).0.display()
    }

    fn long_ranges(&self) -> bool {
        self.size.is_some()
    }

    fn open_range(&self, offset: u64, len: u64) -> io::Result<RangeBody> {
        self.with(|f| f.open_long_range(offset, len))
    }
}

/// A file read like [`HttpFile`] from links that expire.
struct RenewingFile {
    src: CachedSource<RenewingFetcher>,
}

impl ByteSource for RenewingFile {
    fn remote(&self) -> bool {
        true
    }

    fn efficient_random_access(&self) -> bool {
        true
    }

    fn net(&self) -> Option<Arc<fp_core::NetCounters>> {
        self.src.net()
    }

    fn size(&self) -> Option<u64> {
        self.src.size()
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.src.read_at(offset, buf)
    }

    fn describe(&self) -> String {
        self.src.describe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::media_identity::movie_hash;
    use crate::test_server::{TestServer, serve_bytes};
    use std::collections::VecDeque;
    use std::time::Instant;

    #[test]
    fn fingerprints_only_two_ranges_and_skips_sequential_http() {
        let server = TestServer::start(|request| {
            serve_bytes(request, &vec![0; 200_000], request.path() == "/ranged")
        });
        let client = HttpClient::new(HttpOptions::default(), None);
        let deadline = Instant::now() + Duration::from_secs(2);
        let ranged = client
            .open_original(&server.url("/ranged"), deadline)
            .unwrap()
            .unwrap();
        let hash = movie_hash(&*ranged, deadline, || false).unwrap().unwrap();
        assert_eq!(hash.hash, "0000000000030d40");
        assert!(
            client
                .open_original(&server.url("/sequential"), deadline)
                .unwrap()
                .is_none()
        );
        let requests = server.requests();
        assert_eq!(requests.len(), 3);
        assert_eq!(requests[0].header("Range"), Some("bytes=0-65535"));
        assert_eq!(requests[1].header("Range"), Some("bytes=134464-199999"));
        assert_eq!(requests[2].header("Range"), Some("bytes=0-65535"));
    }

    #[derive(Debug)]
    struct ConnectAttempt {
        uri: http::Uri,
        addresses: Vec<SocketAddr>,
        timeout: Duration,
    }

    #[derive(Debug)]
    struct ScriptedConnector {
        clock: Arc<Mutex<Instant>>,
        steps: Mutex<VecDeque<(Duration, std::result::Result<(), ureq::Error>)>>,
        attempts: Mutex<Vec<ConnectAttempt>>,
    }

    type ConnectResult = std::result::Result<Option<Box<dyn Transport>>, ureq::Error>;

    impl Connector<()> for ScriptedConnector {
        type Out = Box<dyn Transport>;

        fn connect(
            &self,
            details: &ConnectionDetails,
            _: Option<()>,
        ) -> std::result::Result<Option<Self::Out>, ureq::Error> {
            lock(&self.attempts).push(ConnectAttempt {
                uri: details.uri.clone(),
                addresses: details.addrs.iter().copied().collect(),
                timeout: *details.timeout.after,
            });
            let (elapsed, result) = lock(&self.steps).pop_front().expect("planned connect");
            *lock(&self.clock) += elapsed;
            result.map(|()| None)
        }
    }

    fn scripted_address_fallback(
        uri: &str,
        config: &ureq::config::Config,
        addresses: &[SocketAddr],
        steps: Vec<(Duration, std::result::Result<(), ureq::Error>)>,
    ) -> (ConnectResult, Vec<ConnectAttempt>) {
        use ureq::unversioned::transport::time::Instant as ConnectInstant;

        let now = Instant::now();
        let clock = Arc::new(Mutex::new(now));
        let connector = AddressFallbackConnector {
            inner: ScriptedConnector {
                clock: clock.clone(),
                steps: Mutex::new(steps.into()),
                attempts: Mutex::new(Vec::new()),
            },
            fallback: AddressFallback {
                scheme: "https".into(),
                host: "server.plex.direct".into(),
                port: 32400,
                address: "192.168.1.10:32400".parse().unwrap(),
            },
        };
        let resolver = DefaultResolver::default();
        let mut addrs = resolver.empty();
        for address in addresses {
            addrs.push(*address);
        }
        let uri = uri.parse().unwrap();
        let details = ConnectionDetails {
            uri: &uri,
            addrs,
            config,
            request_level: false,
            resolver: &resolver,
            now: ConnectInstant::Exact(now),
            timeout: NextTimeout {
                after: Duration::from_secs(10).into(),
                reason: ureq::Timeout::Connect,
                ..NextTimeout::default()
            },
            current_time: Arc::new(move || ConnectInstant::Exact(*lock(&clock))),
            run_connector: Arc::new(|_| Err(ureq::Error::ConnectionFailed)),
            register_shutdown: Arc::new(|_| Ok(())),
        };
        let result = connector.connect(&details, None);
        let attempts = std::mem::take(&mut *lock(&connector.inner.attempts));
        (result, attempts)
    }

    #[test]
    fn an_advertised_address_gets_the_remaining_connect_budget_after_a_timeout() {
        let dns = "192.0.2.1:32400".parse().unwrap();
        let advertised = "192.168.1.10:32400".parse().unwrap();
        let config = ureq::Agent::config_builder().proxy(None).build();
        let uri = "https://server.plex.direct:32400/identity";
        // This also models a TCP connection that succeeded before its TLS
        // handshake timed out: the wrapper retries the complete connector.
        let (result, attempts) = scripted_address_fallback(
            uri,
            &config,
            &[dns, advertised],
            vec![
                (
                    Duration::from_secs(5),
                    Err(ureq::Error::Timeout(ureq::Timeout::Connect)),
                ),
                (Duration::ZERO, Ok(())),
            ],
        );
        assert!(result.is_ok());
        assert_eq!(attempts.len(), 2);
        assert_eq!(attempts[0].addresses, [dns]);
        assert_eq!(attempts[1].addresses, [advertised]);
        assert_eq!(attempts[0].timeout, Duration::from_secs(5));
        assert_eq!(attempts[1].timeout, Duration::from_secs(5));
        assert!(attempts.iter().all(|attempt| attempt.uri == uri));
    }

    #[test]
    fn address_fallback_preserves_failures_and_never_retries_certificate_errors() {
        let dns = "192.0.2.1:32400".parse().unwrap();
        let advertised: SocketAddr = "192.168.1.10:32400".parse().unwrap();
        let config = ureq::Agent::config_builder().proxy(None).build();
        let uri = "https://server.plex.direct:32400/identity";
        let (result, attempts) = scripted_address_fallback(
            uri,
            &config,
            &[dns],
            vec![
                (
                    Duration::from_secs(2),
                    Err(io::Error::from(io::ErrorKind::ConnectionRefused).into()),
                ),
                (
                    Duration::ZERO,
                    Err(ureq::Error::Timeout(ureq::Timeout::Connect)),
                ),
            ],
        );
        assert_eq!(attempts[1].timeout, Duration::from_secs(8));
        let error = result.unwrap_err().to_string();
        assert!(error.contains(&advertised.to_string()), "{error}");
        assert!(error.contains("timeout: connect"), "{error}");

        for error in [
            ureq::Error::Tls("invalid certificate"),
            io::Error::new(io::ErrorKind::InvalidData, "invalid certificate").into(),
            ureq::Error::Timeout(ureq::Timeout::Global),
        ] {
            let (result, attempts) =
                scripted_address_fallback(uri, &config, &[dns], vec![(Duration::ZERO, Err(error))]);
            assert!(result.is_err());
            assert_eq!(attempts.len(), 1);
        }
    }

    #[test]
    fn address_fallback_is_scoped_respects_proxies_and_does_not_repeat_an_address() {
        let advertised: SocketAddr = "192.168.1.10:32400".parse().unwrap();
        let config = ureq::Agent::config_builder().proxy(None).build();
        let (result, attempts) = scripted_address_fallback(
            "https://server.plex.direct:32400/identity",
            &config,
            &[advertised],
            vec![(Duration::ZERO, Err(ureq::Error::ConnectionFailed))],
        );
        assert!(result.is_err());
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0].timeout, Duration::from_secs(10));
        for uri in [
            "http://server.plex.direct:32400/identity",
            "https://server.plex.direct:32401/identity",
            "https://other.plex.direct:32400/identity",
        ] {
            let (result, attempts) = scripted_address_fallback(
                uri,
                &config,
                &["192.0.2.1:32400".parse().unwrap()],
                vec![(Duration::ZERO, Err(ureq::Error::ConnectionFailed))],
            );
            assert!(result.is_err());
            assert_eq!(attempts.len(), 1);
            assert_eq!(attempts[0].timeout, Duration::from_secs(10));
        }
        let config = ureq::Agent::config_builder()
            .proxy(Some(ureq::Proxy::new("http://127.0.0.1:8888").unwrap()))
            .build();
        let (result, attempts) = scripted_address_fallback(
            "https://server.plex.direct:32400/identity",
            &config,
            &["192.0.2.1:32400".parse().unwrap()],
            vec![(Duration::ZERO, Err(ureq::Error::ConnectionFailed))],
        );
        assert!(result.is_err());
        assert_eq!(attempts.len(), 1);
        assert_eq!(attempts[0].timeout, Duration::from_secs(10));
    }

    #[test]
    fn content_range_parsing() {
        assert_eq!(
            parse_content_range("bytes 0-1023/4096"),
            Some(ContentRange {
                range: Some((0, 1023)),
                total: Some(4096)
            })
        );
        assert_eq!(
            parse_content_range("bytes 10-19/*"),
            Some(ContentRange {
                range: Some((10, 19)),
                total: None
            })
        );
        assert_eq!(
            parse_content_range("bytes */77"),
            Some(ContentRange {
                range: None,
                total: Some(77)
            })
        );
        assert_eq!(parse_content_range("bytes 5-1/10"), None);
        assert_eq!(parse_content_range("items 0-1/2"), None);
    }

    #[test]
    fn statuses() {
        assert!(status_error(204, "u").is_none());
        assert!(matches!(status_error(401, "u"), Some(Error::Auth(_))));
        assert!(matches!(status_error(404, "u"), Some(Error::NotFound(_))));
        assert!(matches!(
            status_error(500, "u"),
            Some(Error::HttpStatus { status: 500, .. })
        ));
        assert!(is_transient_status(503));
        assert!(!is_transient_status(404));
    }

    #[test]
    fn debug_hides_auth() {
        let c = HttpClient::new(
            HttpOptions::default(),
            Some(&Credentials::new("bob", "hunter2")),
        );
        let s = format!("{c:?}");
        assert!(!s.contains("hunter2") && !s.contains("Ym9i"), "{s}");
    }
}
