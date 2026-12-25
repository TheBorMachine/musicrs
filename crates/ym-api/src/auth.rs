//! OAuth Device Flow. Gets a Yandex token without a redirect URL.
//!
//! Flow:
//! 1. `request_code` gives a `user_code` and a `verification_url`.
//! 2. The user opens the URL and enters the code.
//! 3. `poll_token` returns `Ok(None)` while the user has not confirmed, and
//!    `Ok(Some(token))` after that.
//!
//! The credentials below belong to the official Yandex Music app. Yandex does
//! not give new developers a Music OAuth app, so the flow uses these.

use reqwest::header::{ACCEPT, USER_AGENT};
use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{Error, OAuthError};

pub const OAUTH_BASE_URL: &str = "https://oauth.yandex.ru";

/// Client id of the official Android Yandex Music app.
pub const MUSIC_CLIENT_ID: &str = "23cabbbdc6cd418abb4b39c32c41195d";

/// Client secret of the same app. It is public in the app binary.
pub const MUSIC_CLIENT_SECRET: &str = "53bc75238f0c4d08a118e51fe9203300";

const DEVICE_NAME: &str = "musicrs";
const DEVICE_GRANT: &str = "device_code";

/// Answer of `POST /device/code`.
#[derive(Debug, Clone, Deserialize)]
pub struct DeviceCode {
    pub device_code: String,
    /// The short code the user types on the page.
    pub user_code: String,
    /// Page where the user enters the code.
    pub verification_url: String,
    /// Seconds until the code stops working.
    #[serde(default)]
    pub expires_in: u64,
    /// Seconds to wait between two polls.
    #[serde(default = "default_interval")]
    pub interval: u64,
}

fn default_interval() -> u64 {
    5
}

impl DeviceCode {
    /// Wait time between two polls.
    pub fn poll_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(self.interval.max(1))
    }
}

/// Answer of `POST /token`.
#[derive(Debug, Clone, Deserialize)]
pub struct OAuthToken {
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: Option<String>,
    #[serde(default)]
    pub expires_in: Option<u64>,
    #[serde(default)]
    pub token_type: Option<String>,
}

/// Client for the Yandex OAuth device flow. It needs no token of its own.
#[derive(Debug, Clone)]
pub struct DeviceAuth {
    http: Client,
    base_url: String,
}

impl Default for DeviceAuth {
    fn default() -> Self {
        Self::new()
    }
}

impl DeviceAuth {
    pub fn new() -> Self {
        Self {
            http: Client::builder()
                .build()
                .expect("the default HTTP client config is valid"),
            base_url: OAUTH_BASE_URL.to_string(),
        }
    }

    pub fn with_http_client(http: Client) -> Self {
        Self {
            http,
            base_url: OAUTH_BASE_URL.to_string(),
        }
    }

    /// Ask Yandex for a device code. Show `user_code` and `verification_url`
    /// to the user, then poll with [`Self::poll_token`].
    pub async fn request_code(&self) -> Result<DeviceCode, Error> {
        let device_id = random_device_id();
        let form = [
            ("client_id", MUSIC_CLIENT_ID),
            ("device_id", device_id.as_str()),
            ("device_name", DEVICE_NAME),
        ];
        self.post("/device/code", &form).await
    }

    /// One poll. `Ok(None)` means the user has not confirmed yet.
    pub async fn poll_token(&self, device_code: &str) -> Result<Option<OAuthToken>, Error> {
        let form = [
            ("grant_type", DEVICE_GRANT),
            ("code", device_code),
            ("client_id", MUSIC_CLIENT_ID),
            ("client_secret", MUSIC_CLIENT_SECRET),
        ];
        match self.post::<OAuthToken>("/token", &form).await {
            Ok(token) => Ok(Some(token)),
            Err(Error::OAuth(oauth)) if oauth.is_pending() => Ok(None),
            Err(other) => Err(other),
        }
    }

    async fn post<T: DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<T, Error> {
        let response = self
            .http
            .post(format!("{}{}", self.base_url, path))
            .header(ACCEPT, "application/json")
            .header(USER_AGENT, "musicrs")
            .form(form)
            .send()
            .await?;
        let status = response.status();
        let bytes = response.bytes().await?;
        if !status.is_success() {
            let body: OAuthErrorBody = serde_json::from_slice(&bytes).unwrap_or_default();
            return Err(Error::OAuth(OAuthError {
                error: body
                    .error
                    .unwrap_or_else(|| format!("http-{}", status.as_u16())),
                description: body.error_description,
            }));
        }
        serde_json::from_slice(&bytes).map_err(|source| Error::Decode {
            source,
            body: String::from_utf8_lossy(&bytes).chars().take(300).collect(),
        })
    }
}

#[derive(Deserialize, Default)]
struct OAuthErrorBody {
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    error_description: Option<String>,
}

/// Ten letters and digits, as the device flow expects for `device_id`.
fn random_device_id() -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos() as u64)
        .unwrap_or(0)
        ^ (std::process::id() as u64) << 32;
    let mut id = String::with_capacity(10);
    for _ in 0..10 {
        // xorshift: enough for a device id.
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        id.push(ALPHABET[(seed % ALPHABET.len() as u64) as usize] as char);
    }
    id
}
