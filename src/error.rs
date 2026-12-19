use std::fmt;

use crate::client::ResponseMetadata;
use crate::models::{ProblemDetail, VehicleError};
use crate::vehicle::Include;

/// Errors returned by [`Client`](crate::Client).
#[derive(Debug)]
#[non_exhaustive]
pub enum Error {
    /// The API key was empty.
    MissingApiKey,
    /// The base URL was not an absolute `http` or `https` URL.
    InvalidBaseUrl(String),
    /// The VIN did not contain exactly 17 characters.
    InvalidVin,
    /// A request argument was rejected before anything was sent.
    InvalidRequest(String),
    /// The request could not be sent or the response could not be read.
    Transport(Box<ureq::Error>),
    /// The response body was not the expected JSON.
    Decode(serde_json::Error),
    /// The request body could not be encoded as JSON.
    Encode(serde_json::Error),
    /// The API responded with an unexpected status.
    Api(Box<ApiError>),
    /// A requested response section was omitted.
    VehicleData(VehicleDataError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::MissingApiKey => f.write_str("API key is required"),
            Error::InvalidBaseUrl(url) => write!(f, "invalid base URL {url:?}"),
            Error::InvalidVin => f.write_str("VIN must contain exactly 17 characters"),
            Error::Transport(err) => write!(f, "sending request: {err}"),
            Error::InvalidRequest(message) => f.write_str(message),
            Error::Decode(err) => write!(f, "decoding response: {err}"),
            Error::Encode(err) => write!(f, "encoding request: {err}"),
            Error::Api(err) => err.fmt(f),
            Error::VehicleData(err) => err.fmt(f),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Transport(err) => Some(err.as_ref()),
            Error::Decode(err) | Error::Encode(err) => Some(err),
            Error::Api(err) => Some(err.as_ref()),
            Error::VehicleData(err) => Some(err),
            _ => None,
        }
    }
}

impl From<ureq::Error> for Error {
    fn from(err: ureq::Error) -> Self {
        Error::Transport(Box::new(err))
    }
}

/// An unexpected response status from the public API.
#[derive(Debug, Clone)]
pub struct ApiError {
    pub status: u16,
    pub body: String,
    pub url: String,
    /// The decoded RFC 9457 body, if the response carried one.
    pub problem: Option<ProblemDetail>,
    pub metadata: ResponseMetadata,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self
            .problem
            .as_ref()
            .and_then(|problem| problem.detail.as_deref().or(problem.title.as_deref()))
            .filter(|message| !message.is_empty())
            .unwrap_or(&self.body);
        write!(
            f,
            "skoda public API: {} returned {}: {}",
            self.url, self.status, message
        )
    }
}

impl std::error::Error for ApiError {}

/// A requested response section was omitted. `errors` holds the partial-data
/// errors the API returned, which usually say why.
#[derive(Debug, Clone, PartialEq)]
pub struct VehicleDataError {
    pub include: Include,
    pub errors: Vec<VehicleError>,
}

impl fmt::Display for VehicleDataError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "skoda public API: {} data was omitted", self.include)?;
        if let Some(first) = self.errors.first() {
            write!(f, ": {}", first.r#type)?;
        }
        Ok(())
    }
}

impl std::error::Error for VehicleDataError {}
