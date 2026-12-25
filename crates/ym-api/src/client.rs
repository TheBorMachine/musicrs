//! The HTTP client. One type covers catalog, account, playlists, rotor and download.

use std::time::{SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT, AUTHORIZATION, USER_AGENT};
use reqwest::{Client, Response};
use serde::de::DeserializeOwned;
use serde::Deserialize;

use crate::download::{
    DownloadInfoXml, DownloadQuality, FileInfoResponse, StreamDownloadInfo, TrackDownloadInfo,
    DEFAULT_CODECS, LOSSLESS_CODECS, RAW_TRANSPORT,
};
use crate::error::{ApiError, Error};
use crate::model::{
    AccountAbout, AccountStatus, Album, Artist, ArtistResult, ArtistTracks, LikedAlbum, LikedArtist, LikedTracksResult, PodcastLanding,
    Playlist, RotorEvent, RotorTracks, SearchResult, SearchType, Track, TrackSupplement, YandexId,
};
use crate::sign::file_info_signature;

/// The JSON API that the official apps use.
pub const DEFAULT_BASE_URL: &str = "https://api.music.yandex.net";

/// The official apps send a client name. Some endpoints behave better with it.
const CLIENT_HEADER: &str = "YandexMusicWebNext/1.0.0";
const USER_AGENT_VALUE: &str =
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36";

/// Async client for the Yandex Music API.
///
/// Without a token the client works in anonymous mode: search, tracks, albums
/// and artist pages work, but streams are 30 second previews.
/// With a token of an account that has Plus, full quality becomes available.
///
/// ```no_run
/// # async fn example() -> Result<(), ym_api::Error> {
/// let client = ym_api::YandexMusicClient::with_token("your-oauth-token");
/// let found = client.search("metallica", ym_api::SearchType::Track, 0).await?;
/// for track in found.tracks.iter().flat_map(|s| &s.results) {
///     println!("{track} -> {}", track.id);
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct YandexMusicClient {
    http: Client,
    base_url: String,
    token: Option<String>,
}

impl Default for YandexMusicClient {
    fn default() -> Self {
        Self::anonymous()
    }
}

impl YandexMusicClient {
    /// A client without a token.
    pub fn anonymous() -> Self {
        Self {
            http: default_http_client(),
            base_url: DEFAULT_BASE_URL.to_string(),
            token: None,
        }
    }

    /// A client with an OAuth token, sent as `Authorization: OAuth <token>`.
    pub fn with_token(token: impl Into<String>) -> Self {
        let mut client = Self::anonymous();
        client.token = Some(token.into());
        client
    }

    /// Use your own HTTP client. On mobile and in a browser the platform needs
    /// its own transport setup, so pass a ready `reqwest::Client` here.
    pub fn with_http_client(http: Client) -> Self {
        Self {
            http,
            base_url: DEFAULT_BASE_URL.to_string(),
            token: None,
        }
    }

    /// Point the client at another host, for example a proxy.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_string();
        self
    }

    pub fn token(&self) -> Option<&str> {
        self.token.as_deref()
    }

    pub fn set_token(&mut self, token: Option<String>) {
        self.token = token;
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    // ---------------------------------------------------------------- account

    /// `GET /account/status`. Makes a good token check.
    pub async fn account_status(&self) -> Result<AccountStatus, Error> {
        self.get_result("/account/status", &[]).await
    }

    /// `GET /account/about`. Tells you if the account has Plus.
    pub async fn account_about(&self) -> Result<AccountAbout, Error> {
        self.get_result("/account/about", &[]).await
    }

    /// Uid of the current account, or `None` in anonymous mode.
    pub async fn uid(&self) -> Result<Option<u64>, Error> {
        Ok(self.account_status().await?.uid())
    }

    // ---------------------------------------------------------------- catalog

    /// `GET /search`. Anonymous calls work.
    pub async fn search(
        &self,
        text: &str,
        kind: SearchType,
        page: u32,
    ) -> Result<SearchResult, Error> {
        let query = [
            ("text", text.to_string()),
            ("type", kind.as_str().to_string()),
            ("page", page.to_string()),
            ("nocorrect", "false".to_string()),
        ];
        self.get_result("/search", &query).await
    }

    /// `GET /tracks?track-ids=...`. Use it to get metadata for ids from likes
    /// or from a playlist without rich tracks.
    pub async fn tracks(&self, ids: &[YandexId]) -> Result<Vec<Track>, Error> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let joined = join_ids(ids);
        self.get_result("/tracks", &[("track-ids", joined)]).await
    }

    /// `GET /tracks/{id}`.
    pub async fn track(&self, id: impl AsRef<str>) -> Result<Track, Error> {
        let path = format!("/tracks/{}", id.as_ref());
        let tracks: Vec<Track> = self.get_result(&path, &[]).await?;
        tracks.into_iter().next().ok_or(Error::MissingResult)
    }

    /// `GET /tracks/{id}/supplement`, includes full lyrics when available.
    pub async fn track_supplement(&self, id: impl AsRef<str>) -> Result<TrackSupplement, Error> {
        let path = format!("/tracks/{}/supplement", id.as_ref());
        self.get_result(&path, &[]).await
    }

    /// `GET /tracks/{id}/similar`.
    pub async fn similar_tracks(&self, id: impl AsRef<str>) -> Result<Vec<Track>, Error> {
        let path = format!("/tracks/{}/similar", id.as_ref());
        let result: SimilarResult = self.get_result(&path, &[]).await?;
        Ok(result.similar_tracks)
    }

    /// `GET /albums/{id}`. Returns metadata only, with no tracks.
    pub async fn album(&self, id: impl AsRef<str>) -> Result<Album, Error> {
        let path = format!("/albums/{}", id.as_ref());
        self.get_result(&path, &[]).await
    }

    /// `GET /albums/{id}/with-tracks`. Tracks are in `album.volumes`.
    pub async fn album_with_tracks(&self, id: impl AsRef<str>) -> Result<Album, Error> {
        let path = format!("/albums/{}/with-tracks", id.as_ref());
        self.get_result(&path, &[]).await
    }

    /// `GET /artists/{id}`.
    pub async fn artist(&self, id: impl AsRef<str>) -> Result<Artist, Error> {
        let path = format!("/artists/{}", id.as_ref());
        let result: ArtistResult = self.get_result(&path, &[]).await?;
        result.artist.ok_or(Error::MissingResult)
    }

    /// `GET /artists/{id}/tracks?page=...`. The API returns 20 tracks per page.
    pub async fn artist_tracks(
        &self,
        id: impl AsRef<str>,
        page: u32,
    ) -> Result<ArtistTracks, Error> {
        let path = format!("/artists/{}/tracks", id.as_ref());
        self.get_result(&path, &[("page", page.to_string())]).await
    }

    /// `GET /artists/{id}/direct-albums`, the albums the artist made.
    pub async fn artist_direct_albums(&self, id: impl AsRef<str>) -> Result<Vec<Album>, Error> {
        let path = format!("/artists/{}/direct-albums", id.as_ref());
        let result: AlbumList = self.get_result(&path, &[]).await?;
        Ok(result.into_vec())
    }

    // -------------------------------------------------------------- playlists

    /// `GET /users/{uid}/playlists/list`. Short playlist data, without tracks.
    pub async fn user_playlists(&self, uid: u64) -> Result<Vec<Playlist>, Error> {
        let path = format!("/users/{uid}/playlists/list");
        self.get_result(&path, &[]).await
    }

    /// `GET /users/{uid}/playlists/{kind}`. Returns the playlist with tracks.
    pub async fn user_playlist(&self, uid: u64, kind: impl AsRef<str>) -> Result<Playlist, Error> {
        let path = format!("/users/{uid}/playlists/{}", kind.as_ref());
        let query = [
            ("resumeStream", "false".to_string()),
            ("richTracks", "true".to_string()),
        ];
        // The API may answer with one playlist or with a list of one.
        let result: PlaylistOrList = self.get_result(&path, &query).await?;
        result.into_one().ok_or(Error::MissingResult)
    }

    /// `GET /playlist/{uuid}`. Works for shared playlists and charts.
    /// Private playlists need the owner's token.
    pub async fn playlist_by_uuid(&self, uuid: impl AsRef<str>) -> Result<Playlist, Error> {
        let path = format!("/playlist/{}", uuid.as_ref());
        let query = [
            ("resumeStream", "false".to_string()),
            ("richTracks", "true".to_string()),
        ];
        self.get_result(&path, &query).await
    }

    /// `GET /users/{uid}/likes/tracks`. Returns ids, not full tracks.
    pub async fn liked_tracks(&self, uid: u64) -> Result<Vec<YandexId>, Error> {
        let path = format!("/users/{uid}/likes/tracks");
        let result: LikedTracksResult = self.get_result(&path, &[]).await?;
        let library = result.library.unwrap_or_default();
        Ok(library.tracks.into_iter().map(|liked| liked.id).collect())
    }

    /// `GET /users/{uid}/likes/albums`.
    pub async fn user_liked_albums(&self, uid: u64) -> Result<Vec<Album>, Error> {
        let path = format!("/users/{uid}/likes/albums");
        let items: Vec<LikedAlbum> = self.get_result(&path, &[("rich", "true".to_string())]).await?;
        Ok(items.into_iter().map(|item| item.album).collect())
    }

    /// `GET /users/{uid}/likes/artists`.
    pub async fn user_liked_artists(&self, uid: u64) -> Result<Vec<Artist>, Error> {
        let path = format!("/users/{uid}/likes/artists");
        let items: Vec<LikedArtist> = self.get_result(&path, &[("with-timestamps", "true".to_string())]).await?;
        Ok(items.into_iter().map(|item| item.artist).collect())
    }

    /// `GET /landing3/podcasts`.
    pub async fn landing_podcasts(&self) -> Result<Vec<YandexId>, Error> {
        let result: PodcastLanding = self.get_result("/landing3/podcasts", &[]).await?;
        Ok(result.podcasts)
    }

    // ------------------------------------------------------------------ rotor

    /// `GET /rotor/station/{station}/tracks`. Pass the last track id as `queue`
    /// to get the next part of the wave. Needs a token for personal stations.
    pub async fn rotor_tracks(
        &self,
        station: &str,
        queue: Option<&str>,
    ) -> Result<RotorTracks, Error> {
        let path = format!("/rotor/station/{station}/tracks");
        let mut query = vec![("settings2", "true".to_string())];
        if let Some(queue) = queue {
            query.push(("queue", queue.to_string()));
        }
        self.get_result(&path, &query).await
    }

    /// `POST /rotor/station/{station}/feedback`. Trains the station.
    pub async fn rotor_feedback(
        &self,
        station: &str,
        event: RotorEvent,
        track_id: impl AsRef<str>,
        batch_id: Option<&str>,
        total_played_seconds: Option<u32>,
    ) -> Result<(), Error> {
        let path = format!("/rotor/station/{station}/feedback");
        let mut body = serde_json::json!({
            "event": event.as_str(),
            "trackId": track_id.as_ref(),
        });
        if let Some(batch_id) = batch_id {
            body["batchId"] = serde_json::json!(batch_id);
        }
        if let Some(seconds) = total_played_seconds {
            body["totalPlayedSeconds"] = serde_json::json!(seconds);
        }
        self.post_json(&path, &body).await?;
        Ok(())
    }

    // --------------------------------------------------------------- download

    /// `GET /tracks/{id}/download-info`. Lists available variants.
    pub async fn download_info(
        &self,
        track_id: impl AsRef<str>,
    ) -> Result<Vec<TrackDownloadInfo>, Error> {
        let path = format!("/tracks/{}/download-info", track_id.as_ref());
        self.get_list(&path, &[]).await
    }

    /// Direct link from the legacy MP3 flow. The link lives for about a minute.
    ///
    /// Without Plus this gives a preview. Prefer [`Self::file_info`], which also
    /// knows about lossless.
    pub async fn direct_link(&self, track_id: impl AsRef<str>) -> Result<String, Error> {
        let variants = self.download_info(&track_id).await?;
        let best = variants
            .iter()
            .filter(|variant| !variant.preview && variant.codec.as_deref() == Some("mp3"))
            .max_by_key(|variant| variant.bitrate_in_kbps.unwrap_or(0))
            .or_else(|| {
                variants
                    .iter()
                    .filter(|variant| !variant.preview)
                    .max_by_key(|variant| variant.bitrate_in_kbps.unwrap_or(0))
            })
            .ok_or(Error::NoDownloadOptions)?;
        let info_url = best
            .download_info_url
            .as_deref()
            .ok_or(Error::NoDownloadOptions)?;
        let xml = self.get_text(info_url).await?;
        let parsed = DownloadInfoXml::parse(&xml).ok_or(Error::BadDownloadInfo)?;
        Ok(parsed.direct_link())
    }

    /// `GET /get-file-info` with a computed signature. Gives lossless when the
    /// account and the track have it.
    pub async fn file_info(
        &self,
        track_id: impl AsRef<str>,
        quality: DownloadQuality,
    ) -> Result<StreamDownloadInfo, Error> {
        let info = self
            .file_info_request(
                "/get-file-info",
                "trackId",
                track_id.as_ref(),
                quality,
                codecs_for(quality),
                RAW_TRANSPORT,
            )
            .await?;
        Ok(info)
    }

    /// `GET /get-file-info/batch`. Signed over the comma-joined id list.
    pub async fn file_info_batch(
        &self,
        track_ids: &[YandexId],
        quality: DownloadQuality,
    ) -> Result<Vec<StreamDownloadInfo>, Error> {
        if track_ids.is_empty() {
            return Ok(Vec::new());
        }
        let joined = join_ids(track_ids);
        let response: FileInfoResponse = self
            .file_info_request_raw(
                "/get-file-info/batch",
                "trackIds",
                &joined,
                quality,
                codecs_for(quality),
                RAW_TRANSPORT,
            )
            .await?;
        let body = response.into_body();
        if !body.download_infos.is_empty() {
            return Ok(body.download_infos);
        }
        Ok(body.download_info.into_iter().collect())
    }

    /// Stream URL for a track. Plain bytes, no cookies needed.
    pub async fn stream_url(
        &self,
        track_id: impl AsRef<str>,
        quality: DownloadQuality,
    ) -> Result<String, Error> {
        let info = self.file_info(track_id, quality).await?;
        info.stream_url()
            .map(str::to_string)
            .ok_or(Error::NoDownloadOptions)
    }

    /// Get the audio bytes of a track.
    pub async fn download(
        &self,
        track_id: impl AsRef<str>,
        quality: DownloadQuality,
    ) -> Result<Vec<u8>, Error> {
        let url = self.stream_url(track_id, quality).await?;
        self.get_bytes(&url).await
    }

    async fn file_info_request(
        &self,
        path: &str,
        id_param: &str,
        ids: &str,
        quality: DownloadQuality,
        codecs: &[&str],
        transport: &str,
    ) -> Result<StreamDownloadInfo, Error> {
        let response: FileInfoResponse = self
            .file_info_request_raw(path, id_param, ids, quality, codecs, transport)
            .await?;
        response
            .into_body()
            .download_info
            .ok_or(Error::NoDownloadOptions)
    }

    async fn file_info_request_raw<T: DeserializeOwned>(
        &self,
        path: &str,
        id_param: &str,
        ids: &str,
        quality: DownloadQuality,
        codecs: &[&str],
        transport: &str,
    ) -> Result<T, Error> {
        let ts = unix_seconds();
        let sign = file_info_signature(ts, ids, quality.as_str(), codecs, transport);
        let query = [
            ("ts", ts.to_string()),
            (id_param, ids.to_string()),
            ("quality", quality.as_str().to_string()),
            ("codecs", codecs.join(",")),
            ("transports", transport.to_string()),
            ("sign", sign),
        ];
        self.get_json(path, &query).await
    }

    // ------------------------------------------------------------ raw access

    /// Any GET endpoint, as raw JSON. Use it for endpoints this crate does not
    /// cover yet.
    pub async fn get_json_endpoint(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<serde_json::Value, Error> {
        self.get_json(path, query).await
    }

    /// Any GET endpoint that returns `{"result": ...}`.
    pub async fn get_result_endpoint(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<serde_json::Value, Error> {
        self.get_result(path, query).await
    }

    // --------------------------------------------------------------- helpers

    async fn get_result<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, Error> {
        let envelope: Envelope<T> = self.get_json(path, query).await?;
        envelope.result.ok_or(Error::MissingResult)
    }

    async fn get_list<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Vec<T>, Error> {
        self.get_json(path, query).await
    }

    async fn get_json<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T, Error> {
        let response = self
            .request(self.http.get(self.url(path)).query(query))
            .await?;
        let bytes = response.bytes().await?;
        // Parse to a value first: the API sends some keys twice, for example
        // `albums` in track objects, and serde rejects a repeated field.
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|source| Error::Decode {
                source,
                body: snippet(&bytes),
            })?;
        serde_json::from_value(value).map_err(|source| Error::Decode {
            source,
            body: snippet(&bytes),
        })
    }

    async fn get_text(&self, url: &str) -> Result<String, Error> {
        let response = self.request(self.http.get(url)).await?;
        Ok(response.text().await?)
    }

    async fn get_bytes(&self, url: &str) -> Result<Vec<u8>, Error> {
        let response = self.request(self.http.get(url)).await?;
        Ok(response.bytes().await?.to_vec())
    }

    async fn post_json(
        &self,
        path: &str,
        body: &serde_json::Value,
    ) -> Result<serde_json::Value, Error> {
        let response = self
            .request(self.http.post(self.url(path)).json(body))
            .await?;
        let bytes = response.bytes().await?;
        if bytes.is_empty() {
            return Ok(serde_json::Value::Null);
        }
        Ok(serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
    }

    /// Add headers, send, and turn an error status into `Error::Api`.
    async fn request(&self, builder: reqwest::RequestBuilder) -> Result<Response, Error> {
        let mut builder = builder
            .header(ACCEPT, "application/json")
            .header(USER_AGENT, USER_AGENT_VALUE)
            .header("X-Yandex-Music-Client", CLIENT_HEADER);
        if let Some(token) = &self.token {
            builder = builder.header(AUTHORIZATION, format!("OAuth {token}"));
        }
        let response = builder.send().await?;
        let status = response.status();
        if status.is_success() {
            return Ok(response);
        }
        let bytes = response.bytes().await?;
        let body: ApiErrorBody = serde_json::from_slice(&bytes).unwrap_or_default();
        let detail = body.error.unwrap_or_default();
        Err(Error::Api(ApiError {
            status: status.as_u16(),
            name: body.name.or(detail.name),
            message: body.message.or(detail.message),
        }))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn default_http_client() -> Client {
    Client::builder()
        .build()
        .expect("the default HTTP client config is valid")
}

/// Codecs to ask for. The server refuses a list with no fallback codec:
/// `flac` alone gives HTTP 403, and `mp3` alone also gives 403.
fn codecs_for(quality: DownloadQuality) -> &'static [&'static str] {
    match quality {
        DownloadQuality::Lossless => &LOSSLESS_CODECS,
        _ => &DEFAULT_CODECS,
    }
}

fn join_ids(ids: &[YandexId]) -> String {
    ids.iter()
        .map(YandexId::as_str)
        .collect::<Vec<_>>()
        .join(",")
}

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0)
}

fn snippet(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).chars().take(300).collect()
}

#[derive(Deserialize)]
struct Envelope<T> {
    result: Option<T>,
}

#[derive(Deserialize, Default)]
struct ApiErrorBody {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    message: Option<String>,
    /// Some endpoints wrap the error as `{"error": {"name", "message"}}`.
    #[serde(default)]
    error: Option<ApiErrorDetail>,
}

#[derive(Deserialize, Default)]
struct ApiErrorDetail {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Deserialize, Default)]
struct SimilarResult {
    #[serde(default, rename = "similarTracks")]
    similar_tracks: Vec<Track>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PlaylistOrList {
    One(Box<Playlist>),
    List(Vec<Playlist>),
}

impl PlaylistOrList {
    fn into_one(self) -> Option<Playlist> {
        match self {
            PlaylistOrList::One(playlist) => Some(*playlist),
            PlaylistOrList::List(mut list) => {
                if list.is_empty() {
                    None
                } else {
                    Some(list.remove(0))
                }
            }
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum AlbumList {
    List(Vec<Album>),
    Wrapped { albums: Vec<Album> },
}

impl AlbumList {
    fn into_vec(self) -> Vec<Album> {
        match self {
            AlbumList::List(list) => list,
            AlbumList::Wrapped { albums } => albums,
        }
    }
}
