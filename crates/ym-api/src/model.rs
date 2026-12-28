//! Data types returned by the Yandex Music API.
//!
//! Most fields are optional: the API returns different subsets for search,
//! playlist, album and single-track responses.

use serde::de::{self, Deserializer};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::time::Duration;

/// An entity id. The API returns some ids as numbers and others as strings,
/// so this type accepts both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct YandexId(String);

impl YandexId {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for YandexId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for YandexId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl From<u64> for YandexId {
    fn from(value: u64) -> Self {
        Self(value.to_string())
    }
}

impl From<&str> for YandexId {
    fn from(value: &str) -> Self {
        Self(value.to_string())
    }
}

impl From<String> for YandexId {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl Serialize for YandexId {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for YandexId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        match serde_json::Value::deserialize(deserializer)? {
            serde_json::Value::String(text) => Ok(Self(text)),
            serde_json::Value::Number(number) => Ok(Self(number.to_string())),
            other => Err(de::Error::custom(format!("expected an id, got {other}"))),
        }
    }
}

/// The API often sends `null` instead of an empty list.
pub(crate) fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

/// A picture reference such as `avatars.yandex.net/get-music-content/.../%%`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Cover {
    #[serde(default)]
    pub uri: String,
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
}

impl Cover {
    /// Build a public CDN link. `size` is `"400x400"`, `"1000x1000"` or
    /// `"orig"` for the largest picture.
    pub fn url(&self, size: &str) -> Option<String> {
        cover_url(&self.uri, size)
    }
}

/// Build a public CDN link from a `coverUri` value. No token is needed.
pub fn cover_url(cover_uri: &str, size: &str) -> Option<String> {
    if cover_uri.is_empty() {
        return None;
    }
    let path = cover_uri.replace("%%", size);
    if path.starts_with("http") {
        Some(path)
    } else {
        Some(format!("https://{path}"))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Artist {
    #[serde(default)]
    pub id: Option<YandexId>,
    #[serde(rename = "name", default)]
    pub name: String,
    #[serde(default)]
    pub cover: Option<Cover>,
    #[serde(default)]
    pub og_image: Option<String>,
    #[serde(default)]
    pub counts: Option<ArtistCounts>,
    #[serde(default)]
    pub genres: Vec<String>,
}

impl Artist {
    pub fn cover_url(&self, size: &str) -> Option<String> {
        self.cover.as_ref().and_then(|cover| cover.url(size))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistCounts {
    #[serde(default)]
    pub tracks: Option<u32>,
    #[serde(default)]
    pub direct_albums: Option<u32>,
    #[serde(default)]
    pub also_albums: Option<u32>,
    #[serde(default)]
    pub albums: Option<u32>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: YandexId,
    #[serde(default)]
    pub real_id: Option<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub duration_ms: Option<u64>,
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub artists: Vec<Artist>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub albums: Vec<Album>,
    #[serde(default)]
    pub cover_uri: Option<String>,
    #[serde(default)]
    pub preview_duration_ms: Option<u64>,
    #[serde(default)]
    pub lyrics_available: Option<bool>,
    #[serde(default)]
    pub number_in_set: Option<u32>,
    #[serde(default)]
    pub explicit: Option<bool>,
    #[serde(default)]
    pub genre: Option<String>,
}

impl Track {
    pub fn duration(&self) -> Option<Duration> {
        self.duration_ms.map(Duration::from_millis)
    }

    /// `"Artist 1, Artist 2"`.
    pub fn artists_line(&self) -> String {
        self.artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// Album of the track, when the response has one.
    pub fn album(&self) -> Option<&Album> {
        self.albums.first()
    }

    /// Cover of the track, or its album cover when the track has none.
    pub fn cover_url(&self, size: &str) -> Option<String> {
        self.cover_uri
            .as_deref()
            .and_then(|uri| cover_url(uri, size))
            .or_else(|| {
                self.album()
                    .and_then(|album| album.cover_uri.as_deref())
                    .and_then(|uri| cover_url(uri, size))
            })
    }

    /// Track link on the music site.
    pub fn web_url(&self) -> String {
        match self.album() {
            Some(album) => format!(
                "https://music.yandex.ru/album/{}/track/{}",
                album.id, self.id
            ),
            None => format!("https://music.yandex.ru/track/{}", self.id),
        }
    }
}

impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let artists = self.artists_line();
        if artists.is_empty() {
            write!(f, "{}", self.title)?;
        } else {
            write!(f, "{artists} – {}", self.title)?;
        }
        match self.duration_ms {
            Some(ms) => write!(f, " ({}:{:02})", ms / 60_000, (ms % 60_000) / 1000),
            None => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: YandexId,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub year: Option<u16>,
    #[serde(default)]
    pub release_date: Option<String>,
    #[serde(default)]
    pub track_count: Option<u32>,
    #[serde(default)]
    pub cover_uri: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub artists: Vec<Artist>,
    /// Present only in `album_with_tracks` responses. One inner list per disc.
    #[serde(default, deserialize_with = "null_to_default")]
    pub volumes: Vec<Vec<Track>>,
}

impl Album {
    pub fn cover_url(&self, size: &str) -> Option<String> {
        self.cover_uri
            .as_deref()
            .and_then(|uri| cover_url(uri, size))
    }

    /// All tracks of all discs, in order.
    pub fn tracks(&self) -> impl Iterator<Item = &Track> {
        self.volumes.iter().flatten()
    }

    pub fn web_url(&self) -> String {
        format!("https://music.yandex.ru/album/{}", self.id)
    }

    pub fn artists_line(&self) -> String {
        self.artists
            .iter()
            .map(|artist| artist.name.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

impl fmt::Display for Album {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.title)?;
        if let Some(year) = self.year {
            write!(f, " ({year})")?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Owner {
    #[serde(default)]
    pub uid: Option<u64>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

/// One entry of a playlist. `track` is filled only when rich tracks are asked for.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistEntry {
    #[serde(default)]
    pub id: Option<YandexId>,
    #[serde(default)]
    pub album_id: Option<YandexId>,
    #[serde(default)]
    pub original_index: Option<u32>,
    #[serde(default)]
    pub timestamp: Option<String>,
    #[serde(default)]
    pub track: Option<Track>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    #[serde(default)]
    pub kind: Option<YandexId>,
    #[serde(default)]
    pub playlist_uuid: Option<String>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub track_count: Option<u32>,
    #[serde(default)]
    pub available: Option<bool>,
    #[serde(default)]
    pub revision: Option<u32>,
    #[serde(default)]
    pub owner: Option<Owner>,
    #[serde(default)]
    pub cover: Option<Cover>,
    #[serde(default)]
    pub og_image: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub tracks: Vec<PlaylistEntry>,
}

impl Playlist {
    pub fn cover_url(&self, size: &str) -> Option<String> {
        self.cover.as_ref().and_then(|cover| cover.url(size))
    }

    /// Entries that carry full track data.
    pub fn full_tracks(&self) -> impl Iterator<Item = &Track> {
        self.tracks.iter().filter_map(|entry| entry.track.as_ref())
    }

    pub fn web_url(&self) -> Option<String> {
        let owner = self.owner.as_ref()?.login.as_ref()?;
        let kind = self.kind.as_ref()?;
        Some(format!(
            "https://music.yandex.ru/users/{owner}/playlists/{kind}"
        ))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pager {
    #[serde(default)]
    pub page: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
    #[serde(default)]
    pub total: Option<u32>,
}

/// One section of a search response.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", bound(deserialize = "T: Deserialize<'de>"))]
pub struct SearchSection<T> {
    #[serde(default)]
    pub total: Option<u32>,
    #[serde(default)]
    pub per_page: Option<u32>,
    #[serde(default)]
    pub pager: Option<Pager>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub results: Vec<T>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub tracks: Option<SearchSection<Track>>,
    #[serde(default)]
    pub albums: Option<SearchSection<Album>>,
    #[serde(default)]
    pub artists: Option<SearchSection<Artist>>,
    #[serde(default)]
    pub playlists: Option<SearchSection<Playlist>>,
    #[serde(default)]
    pub podcasts: Option<SearchSection<Album>>,
    #[serde(default, rename = "podcast_episodes")]
    pub podcast_episodes: Option<SearchSection<Track>>,
}

/// What to search for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SearchType {
    #[default]
    All,
    Track,
    Album,
    Artist,
    Playlist,
    Podcast,
    PodcastEpisode,
}

impl SearchType {
    pub fn as_str(self) -> &'static str {
        match self {
            SearchType::All => "all",
            SearchType::Track => "track",
            SearchType::Album => "album",
            SearchType::Artist => "artist",
            SearchType::Playlist => "playlist",
            SearchType::Podcast => "podcast",
            SearchType::PodcastEpisode => "podcast_episode",
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    #[serde(default)]
    pub uid: Option<u64>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub region: Option<u32>,
    #[serde(default)]
    pub verified: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountStatus {
    #[serde(default)]
    pub account: Option<Account>,
}

impl AccountStatus {
    pub fn uid(&self) -> Option<u64> {
        self.account.as_ref().and_then(|account| account.uid)
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountAbout {
    #[serde(default)]
    pub uid: Option<u64>,
    #[serde(default)]
    pub login: Option<String>,
    #[serde(default)]
    pub display_name: Option<String>,
    #[serde(default)]
    pub has_plus: Option<bool>,
    #[serde(default)]
    pub has_family: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistResult {
    #[serde(default)]
    pub artist: Option<Artist>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistTracks {
    #[serde(default, deserialize_with = "null_to_default")]
    pub tracks: Vec<Track>,
    #[serde(default)]
    pub pager: Option<Pager>,
}

/// A liked track. The likes endpoint returns ids only, not full metadata.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LikedTrack {
    pub id: YandexId,
    #[serde(default)]
    pub album_id: Option<YandexId>,
    #[serde(default)]
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LikedTracksResult {
    #[serde(default)]
    pub library: Option<LikedLibrary>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LikedLibrary {
    #[serde(default, deserialize_with = "null_to_default")]
    pub tracks: Vec<LikedTrack>,
}

/// One item of a rotor (My Wave) sequence.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RotorSequenceItem {
    #[serde(default, rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub track: Option<Track>,
    #[serde(default)]
    pub liked: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RotorTracks {
    #[serde(default)]
    pub batch_id: Option<String>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub sequence: Vec<RotorSequenceItem>,
}

impl RotorTracks {
    /// Tracks of the sequence, in order.
    pub fn tracks(&self) -> impl Iterator<Item = &Track> {
        self.sequence.iter().filter_map(|item| item.track.as_ref())
    }
}

/// Events that train the rotor station.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RotorEvent {
    RadioStarted,
    TrackStarted,
    TrackFinished,
    Skip,
}

impl RotorEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            RotorEvent::RadioStarted => "radioStarted",
            RotorEvent::TrackStarted => "trackStarted",
            RotorEvent::TrackFinished => "trackFinished",
            RotorEvent::Skip => "skip",
        }
    }
}

/// `GET /tracks/{id}/supplement`.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrackSupplement {
    pub lyrics: Option<TrackLyricsInfo>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TrackLyricsInfo {
    #[serde(rename = "fullLyrics")]
    pub full_lyrics: Option<String>,
    #[serde(rename = "textLanguage")]
    pub text_language: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LikedAlbum {
    #[serde(default)]
    pub album: Album,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LikedArtist {
    #[serde(default)]
    pub artist: Artist,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PodcastLanding {
    #[serde(default)]
    pub podcasts: Vec<YandexId>,
}
