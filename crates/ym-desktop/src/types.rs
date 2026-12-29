use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use ym_api::{Album, Artist, Playlist, Track};

pub(crate) enum BgMsg {
    Account(String),
    Library {
        liked: Vec<Track>,
        playlists: Vec<Playlist>,
        albums: Vec<Album>,
        artists: Vec<Artist>,
        podcasts: Vec<Album>,
    },
    List {
        title: String,
        tracks: Vec<Track>,
    },
    /// First batch of the My Wave rotor station.
    Wave {
        tracks: Vec<Track>,
    },
    /// Next My Wave batch, requested with the last track id as `queue`.
    WaveAppend {
        queue: String,
        tracks: Vec<Track>,
    },
    WaveError {
        queue: String,
        error: String,
    },
    /// One page of grouped search results (`page == 0` replaces, higher pages append).
    SearchPage {
        query: String,
        page: u32,
        result: Box<ym_api::SearchResult>,
    },
    SearchError {
        query: String,
        error: String,
    },
    Lyrics {
        track_id: String,
        text: String,
    },
    Audio {
        bytes: Vec<u8>,
        codec: String,
    },
    AuthCode {
        gen: u64,
        user_code: String,
        url: String,
        expires_in: u64,
    },
    SignedIn {
        gen: u64,
        token: String,
        name: Option<String>,
    },
    AuthFailed {
        gen: u64,
        msg: String,
    },
    Error(String),
}

/// What the display panel draws. All modes use real audio data.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum VisMode {
    Bars,
    Wave,
    Mirror,
    Ambience,
}

impl VisMode {
    pub(crate) const ALL: [VisMode; 4] = [
        VisMode::Bars,
        VisMode::Wave,
        VisMode::Mirror,
        VisMode::Ambience,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            VisMode::Bars => "BARS",
            VisMode::Wave => "WAVE",
            VisMode::Mirror => "MIRROR",
            VisMode::Ambience => "AMB",
        }
    }

    pub(crate) fn next(self) -> Self {
        let index = Self::ALL.iter().position(|mode| *mode == self).unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }

    pub(crate) fn parse(text: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|mode| mode.label().eq_ignore_ascii_case(text))
    }
}

/// Repeat mode for the player.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum RepeatMode {
    Off,
    Playlist,
    Track,
}

impl RepeatMode {
    pub(crate) fn next(self) -> Self {
        match self {
            RepeatMode::Off => RepeatMode::Playlist,
            RepeatMode::Playlist => RepeatMode::Track,
            RepeatMode::Track => RepeatMode::Off,
        }
    }
}

/// Selected place in the library tree. Folder rows are not selectable.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Node {
    MyWave,
    Liked,
    Playlist { kind: String, title: String },
    Album { id: String, title: String },
    Artist { id: String, name: String },
    Podcast { id: String, title: String },
    SearchTracks,
    SearchEpisodes,
}

/// Grouped search results shown as folders in the library tree.
#[derive(Default)]
pub(crate) struct SearchResults {
    pub(crate) query: String,
    pub(crate) page: u32,
    pub(crate) has_more: bool,
    pub(crate) loading_more: bool,
    pub(crate) tracks: Vec<Track>,
    pub(crate) episodes: Vec<Track>,
    pub(crate) artists: Vec<Artist>,
    pub(crate) albums: Vec<Album>,
    pub(crate) playlists: Vec<Playlist>,
    pub(crate) podcasts: Vec<Album>,
    pub(crate) open: bool,
    pub(crate) open_artists: bool,
    pub(crate) open_albums: bool,
    pub(crate) open_playlists: bool,
    pub(crate) open_podcasts: bool,
}

pub(crate) enum Action {
    Toggle,
    Stop,
    Next,
    Prev,
    SignIn,
    SignOut,
}

/// Startup options parsed from the command line and environment.
pub(crate) struct LaunchOptions {
    pub(crate) screenshot: Option<String>,
    pub(crate) autoplay: bool,
    pub(crate) initial_mode: VisMode,
    pub(crate) start_signin: bool,
    pub(crate) token_from_env: bool,
    pub(crate) wave_prefetch: usize,
}

/// Severity of a transient in-window notification.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoticeKind {
    Error,
    Warning,
    Info,
}

impl NoticeKind {
    pub(crate) fn label(self) -> &'static str {
        match self {
            NoticeKind::Error => "ERROR",
            NoticeKind::Warning => "WARNING",
            NoticeKind::Info => "NOTICE",
        }
    }

    pub(crate) fn lifetime(self) -> Duration {
        match self {
            NoticeKind::Error => Duration::from_secs(10),
            NoticeKind::Warning => Duration::from_secs(7),
            NoticeKind::Info => Duration::from_secs(4),
        }
    }
}

/// One auto-dismissing notification shown over the player.
pub(crate) struct Notice {
    pub(crate) id: u64,
    pub(crate) kind: NoticeKind,
    pub(crate) message: String,
    pub(crate) created: Instant,
}

/// A device-flow sign-in in progress. The dialog shows the code.
pub(crate) struct SignIn {
    pub(crate) gen: u64,
    pub(crate) user_code: Option<String>,
    pub(crate) url: Option<String>,
    pub(crate) deadline: Option<Instant>,
    pub(crate) error: Option<String>,
    pub(crate) cancel: Arc<AtomicBool>,
}
