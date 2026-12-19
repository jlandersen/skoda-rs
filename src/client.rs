use std::fmt;
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use ureq::http::{HeaderMap, Response};
use ureq::{Agent, Body};

use crate::error::{ApiError, Error};

pub const DEFAULT_BASE_URL: &str = "https://public.api.connect.skoda-auto.cz";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Configures a [`Client`].
#[derive(Clone)]
pub struct ClientBuilder {
    api_key: String,
    base_url: String,
    timeout: Duration,
}

impl ClientBuilder {
    /// Overrides the public API base URL.
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into().trim_end_matches('/').to_owned();
        self
    }

    /// Overrides the request timeout. The default is 30 seconds.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub fn build(self) -> Result<Client, Error> {
        let api_key = self.api_key.trim();
        if api_key.is_empty() {
            return Err(Error::MissingApiKey);
        }
        if !is_absolute_http_url(&self.base_url) {
            return Err(Error::InvalidBaseUrl(self.base_url));
        }

        // Redirects are never followed. ureq would copy the X-API-Key header to
        // the redirect target, which may be another host. A 3xx is returned to
        // the caller as an ApiError instead.
        let agent: Agent = Agent::config_builder()
            .timeout_global(Some(self.timeout))
            .max_redirects(0)
            .max_redirects_will_error(false)
            .http_status_as_error(false)
            .build()
            .into();

        Ok(Client {
            agent,
            base_url: self.base_url,
            api_key: api_key.to_owned(),
        })
    }
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

fn is_absolute_http_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    match rest {
        Some(rest) => {
            let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
            !host.is_empty() && !host.contains(char::is_whitespace)
        }
        None => false,
    }
}

/// Accesses the MySkoda Public API.
#[derive(Clone)]
pub struct Client {
    agent: Agent,
    base_url: String,
    api_key: String,
}

impl Client {
    /// Creates a client using a key generated in the MySkoda app.
    pub fn new(api_key: impl Into<String>) -> Result<Self, Error> {
        Self::builder(api_key).build()
    }

    pub fn builder(api_key: impl Into<String>) -> ClientBuilder {
        ClientBuilder {
            api_key: api_key.into(),
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: DEFAULT_TIMEOUT,
        }
    }

    pub(crate) fn get<T: DeserializeOwned>(
        &self,
        path: &str,
    ) -> Result<(T, ResponseMetadata), Error> {
        let url = format!("{}{}", self.base_url, path);
        let response = self
            .agent
            .get(&url)
            .header("Accept", ACCEPT)
            .header("X-API-Key", &self.api_key)
            .call()?;

        let (body, metadata) = finish(response, url, 200)?;
        let value = serde_json::from_str(&body).map_err(Error::Decode)?;
        Ok((value, metadata))
    }

    /// Sends `body` as JSON. Command endpoints answer 202 Accepted with no body:
    /// the vehicle has been asked to apply the change, not confirmed it.
    pub(crate) fn put<B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<ResponseMetadata, Error> {
        let url = format!("{}{}", self.base_url, path);
        let json = serde_json::to_string(body).map_err(Error::Encode)?;
        let response = self
            .agent
            .put(&url)
            .header("Accept", ACCEPT)
            .header("Content-Type", "application/json")
            .header("X-API-Key", &self.api_key)
            .send(json)?;

        let (_, metadata) = finish(response, url, 202)?;
        Ok(metadata)
    }
}

const ACCEPT: &str = "application/json, application/problem+json";

/// Reads the response and turns any status other than `expected` into an ApiError.
fn finish(
    mut response: Response<Body>,
    url: String,
    expected: u16,
) -> Result<(String, ResponseMetadata), Error> {
    let metadata = ResponseMetadata::from_headers(response.headers());
    let status = response.status().as_u16();
    let body = response.body_mut().read_to_string()?;

    if status != expected {
        return Err(Error::Api(Box::new(ApiError {
            status,
            problem: serde_json::from_str(&body).ok(),
            body,
            url,
            metadata,
        })));
    }
    Ok((body, metadata))
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

/// API-key and rate-limit response headers.
///
/// The API currently allows 20 requests per hour per key. Read the `rate_limit_*`
/// values rather than assuming that limit.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ResponseMetadata {
    pub api_key_expires_at: Option<String>,
    pub rate_limit_limit: Option<String>,
    pub rate_limit_remaining: Option<String>,
    pub rate_limit_reset: Option<String>,
    pub retry_after: Option<String>,
}

impl ResponseMetadata {
    fn from_headers(headers: &HeaderMap) -> Self {
        let header = |name: &str| {
            headers
                .get(name)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned)
        };
        ResponseMetadata {
            api_key_expires_at: header("X-API-Key-Expires-At"),
            rate_limit_limit: header("RateLimit-Limit"),
            rate_limit_remaining: header("RateLimit-Remaining"),
            rate_limit_reset: header("RateLimit-Reset"),
            retry_after: header("Retry-After"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_base_url() {
        assert!(is_absolute_http_url(
            "https://public.api.connect.skoda-auto.cz"
        ));
        assert!(is_absolute_http_url("http://127.0.0.1:8080"));
        assert!(!is_absolute_http_url("public.api.connect.skoda-auto.cz"));
        assert!(!is_absolute_http_url("https://"));
        assert!(!is_absolute_http_url("ftp://example.com"));
    }

    #[test]
    fn debug_does_not_print_api_key() {
        let client = Client::new("secret-api-key").unwrap();
        assert!(!format!("{client:?}").contains("secret-api-key"));
        assert!(!format!("{:?}", Client::builder("secret-api-key")).contains("secret-api-key"));
    }
}
