use thiserror::Error;

/// Error returned by the API itself, for example `{"name":"not-allowed", ...}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub name: Option<String>,
    pub message: Option<String>,
}

impl std::error::Error for ApiError {}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Yandex Music API error {}: ", self.status)?;
        match (&self.name, &self.message) {
            (Some(name), Some(message)) => write!(f, "{name}: {message}"),
            (Some(name), None) => write!(f, "{name}"),
            (None, Some(message)) => write!(f, "{message}"),
            (None, None) => write!(f, "unknown error"),
        }
    }
}

/// Error from the Yandex OAuth server, not from the Music API.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OAuthError {
    /// Short code, for example `authorization_pending` or `invalid_client`.
    pub error: String,
    pub description: Option<String>,
}

impl OAuthError {
    /// The user has not confirmed the code yet. Poll again later.
    pub fn is_pending(&self) -> bool {
        self.error == "authorization_pending" || self.error == "slow_down"
    }
}

impl std::error::Error for OAuthError {}

impl std::fmt::Display for OAuthError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.description {
            Some(description) => write!(f, "Yandex OAuth error {}: {description}", self.error),
            None => write!(f, "Yandex OAuth error {}", self.error),
        }
    }
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),

    #[error("{0}")]
    Api(#[from] ApiError),

    #[error("{0}")]
    OAuth(#[from] OAuthError),

    #[error("could not decode the response body: {source} (body starts with: {body})")]
    Decode {
        source: serde_json::Error,
        body: String,
    },

    #[error("the response has no `result` field")]
    MissingResult,

    #[error("the API returned no download options for this track")]
    NoDownloadOptions,

    #[error("the download info has an unexpected format")]
    BadDownloadInfo,
}

impl Error {
    pub fn is_unauthorized(&self) -> bool {
        matches!(self, Error::Api(api) if api.status == 401)
    }

    pub fn is_forbidden(&self) -> bool {
        matches!(self, Error::Api(api) if api.status == 403)
    }

    /// The token works for Yandex, but it has no Yandex Music scopes.
    pub fn is_missing_scopes(&self) -> bool {
        matches!(self, Error::Api(api) if api.name.as_deref() == Some("missing-required-scopes"))
    }
}
