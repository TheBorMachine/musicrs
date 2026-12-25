//! Async Rust client for the Yandex Music API.
//!
//! This crate is the API layer of a desktop Yandex Music client. It has no GUI
//! and no platform code, so a later desktop app can reuse it as is.
//!
//! ```no_run
//! # async fn example() -> Result<(), ym_api::Error> {
//! use ym_api::{SearchType, YandexMusicClient};
//!
//! let client = YandexMusicClient::anonymous();
//! let result = client.search("metallica", SearchType::Track, 0).await?;
//! for track in result.tracks.iter().flat_map(|section| &section.results) {
//!     println!("{track}");
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Auth
//!
//! The API takes an OAuth token in the `Authorization: OAuth <token>` header.
//! Use [`auth::DeviceAuth`] to get a token with the OAuth Device Flow, or the
//! accept the token from your own sign-in screen. Without a token the catalog
//! works, but audio streams are 30 second previews.

pub mod auth;
pub mod client;
pub mod download;
pub mod error;
pub mod model;
pub mod sign;

pub use auth::{DeviceAuth, DeviceCode, OAuthToken, MUSIC_CLIENT_ID, OAUTH_BASE_URL};
pub use client::{YandexMusicClient, DEFAULT_BASE_URL};
pub use download::{
    DownloadInfoXml, DownloadQuality, StreamDownloadInfo, TrackDownloadInfo, DEFAULT_CODECS,
    LOSSLESS_CODECS,
};
pub use error::{ApiError, Error, OAuthError};
pub use model::{
    cover_url, Account, AccountAbout, AccountStatus, Album, Artist, ArtistCounts, ArtistResult,
    ArtistTracks, Cover, LikedLibrary, LikedTrack, LikedTracksResult, Owner, Pager, Playlist,
    PlaylistEntry, RotorEvent, RotorSequenceItem, RotorTracks, SearchResult, SearchSection,
    SearchType, Track, YandexId,
};
