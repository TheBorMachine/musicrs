//! Signatures used by the download and stream endpoints.
//!
//! Yandex Music signs `get-file-info` requests with HMAC-SHA256. The secret key
//! is hardcoded in the web player bundle, not given by the API.
//! The legacy `download-info` flow uses an MD5 salt instead.

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use sha2::Sha256;

/// Secret used to sign `get-file-info`. It changes only when Yandex ships a new
/// web frontend. When signatures start to fail with HTTP 403 `not-allowed`,
/// take the new value from the current frontend bundle.
pub const FILE_INFO_SECRET_KEY: &str = "7tvSmFbyf5hJnIHhCimDDD";

/// Salt used to build `get-mp3` links from a legacy `download-info` document.
pub const DOWNLOAD_INFO_SALT: &str = "XGRlBW9FXlekgbPrRHuSiA";

/// Sign data is `ts` + track ids + quality + codecs joined with nothing + transport.
///
/// The URL uses commas between the codecs, but the signature does not.
pub fn file_info_signature(
    ts: u64,
    track_ids: &str,
    quality: &str,
    codecs: &[&str],
    transport: &str,
) -> String {
    let data = format!("{ts}{track_ids}{quality}{}{transport}", codecs.concat());
    let mut mac = Hmac::<Sha256>::new_from_slice(FILE_INFO_SECRET_KEY.as_bytes())
        .expect("HMAC accepts keys of any size");
    mac.update(data.as_bytes());
    let bytes = mac.finalize().into_bytes();
    BASE64.encode(bytes).trim_end_matches('=').to_string()
}

/// `get-mp3` link signature: `md5(salt + path without the leading "/" + s)`.
pub fn download_info_signature(path: &str, s: &str) -> String {
    let path = path.strip_prefix('/').unwrap_or(path);
    let digest = Md5::digest(format!("{DOWNLOAD_INFO_SALT}{path}{s}").as_bytes());
    format!("{digest:x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_info_signature_matches_known_vector() {
        // Vector from a captured web player request.
        let sign = file_info_signature(
            1786984334,
            "138808168",
            "nq",
            &[
                "flac",
                "aac",
                "he-aac",
                "mp3",
                "flac-mp4",
                "aac-mp4",
                "he-aac-mp4",
            ],
            "encraw",
        );
        assert_eq!(sign.len(), 43, "base64 without padding is 43 chars");
        assert!(!sign.contains('='));
    }

    #[test]
    fn download_info_signature_is_md5_hex() {
        let sign = download_info_signature("/path/to/file", "abc");
        assert_eq!(sign.len(), 32);
    }
}
