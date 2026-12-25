//! Download and stream types, plus the legacy `get-mp3` link builder.

use serde::Deserialize;

use crate::model::YandexId;
use crate::sign::download_info_signature;

/// Codecs asked for by default, best first. The server picks the best one it has.
pub const DEFAULT_CODECS: [&str; 7] = [
    "flac",
    "aac",
    "he-aac",
    "mp3",
    "flac-mp4",
    "aac-mp4",
    "he-aac-mp4",
];

/// Codecs to ask for when you want lossless. Keep `mp3` in the list: the
/// server refuses a list with no fallback codec (HTTP 403 `not-allowed`) and
/// falls back to MP3 320 when the track has no FLAC.
pub const LOSSLESS_CODECS: [&str; 2] = ["flac", "mp3"];

/// `raw` gives an unencrypted, self-signed stream URL. `encraw` gives encrypted
/// bytes and a per-request key, and you must decrypt them yourself.
pub const RAW_TRANSPORT: &str = "raw";
pub const ENCRYPTED_TRANSPORT: &str = "encraw";

/// Quality level of a stream. Anything else returns HTTP 400 `illegal-argument`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DownloadQuality {
    /// FLAC when the track has it.
    Lossless,
    /// About 192–320 kbps. This is the normal level.
    #[default]
    High,
    Low,
    /// A 30 second clip. Works without a subscription.
    Preview,
}

impl DownloadQuality {
    pub fn as_str(self) -> &'static str {
        match self {
            DownloadQuality::Lossless => "lossless",
            DownloadQuality::High => "nq",
            DownloadQuality::Low => "lq",
            DownloadQuality::Preview => "preview",
        }
    }
}

/// One variant from `GET /tracks/{id}/download-info`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackDownloadInfo {
    #[serde(default)]
    pub bitrate_in_kbps: Option<u32>,
    #[serde(default)]
    pub codec: Option<String>,
    #[serde(default)]
    pub direct: bool,
    #[serde(default)]
    pub download_info_url: Option<String>,
    #[serde(default)]
    pub preview: bool,
    #[serde(default)]
    pub quality: Option<String>,
}

/// The XML document behind a `download_info_url`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadInfoXml {
    pub host: String,
    /// Starts with `/`.
    pub path: String,
    pub ts: String,
    pub s: String,
}

impl DownloadInfoXml {
    /// Read `<host>`, `<path>`, `<ts>` and `<s>` from the document.
    pub fn parse(xml: &str) -> Option<Self> {
        Some(Self {
            host: tag(xml, "host")?,
            path: tag(xml, "path")?,
            ts: tag(xml, "ts")?,
            s: tag(xml, "s")?,
        })
    }

    /// Build the `get-mp3` link. The link works for about one minute.
    pub fn direct_link(&self) -> String {
        let sign = download_info_signature(&self.path, &self.s);
        format!(
            "https://{}/get-mp3/{}/{}{}",
            self.host, sign, self.ts, self.path
        )
    }
}

fn tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find(&close)? + start;
    let value = xml[start..end].trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// `downloadInfo` object of `GET /get-file-info`.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamDownloadInfo {
    #[serde(default)]
    pub track_id: Option<YandexId>,
    #[serde(default)]
    pub quality: Option<String>,
    #[serde(default)]
    pub codec: Option<String>,
    #[serde(default)]
    pub bitrate: Option<u32>,
    #[serde(default)]
    pub transport: Option<String>,
    /// Decryption key. Only set when more than one track is encrypted.
    #[serde(default)]
    pub key: Option<String>,
    #[serde(default)]
    pub urls: Vec<String>,
    #[serde(default)]
    pub url: Option<String>,
}

impl StreamDownloadInfo {
    /// True when the served file is FLAC.
    pub fn is_lossless(&self) -> bool {
        matches!(self.codec.as_deref(), Some("flac") | Some("flac-mp4"))
    }

    /// True when the served stream is a short clip, not the full track.
    pub fn is_preview(&self) -> bool {
        matches!(
            self.quality.as_deref(),
            Some("preview") | Some("smart_preview")
        )
    }

    /// The stream link to use.
    pub fn stream_url(&self) -> Option<&str> {
        self.url
            .as_deref()
            .or_else(|| self.urls.first().map(String::as_str))
    }

    /// File name suffix for the codec, for example `mp3` or `flac`.
    pub fn extension(&self) -> &str {
        match self.codec.as_deref().unwrap_or("mp3") {
            "flac" | "flac-mp4" => "flac",
            "aac-mp4" | "he-aac-mp4" => "m4a",
            "aac" | "he-aac" => "aac",
            other => other,
        }
    }
}

/// Body of a `get-file-info` reply, with or without the `result` wrapper.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfoBody {
    #[serde(default)]
    pub download_info: Option<StreamDownloadInfo>,
    /// Only the batch endpoint can send several options.
    #[serde(default)]
    pub download_infos: Vec<StreamDownloadInfo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum FileInfoResponse {
    Enveloped { result: FileInfoBody },
    Flat(FileInfoBody),
}

impl FileInfoResponse {
    pub fn into_body(self) -> FileInfoBody {
        match self {
            FileInfoResponse::Enveloped { result } => result,
            FileInfoResponse::Flat(body) => body,
        }
    }
}
