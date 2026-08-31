use crate::models::ErrorResponse;

/// Errors that can occur when using the Exa client.
#[derive(Debug, thiserror::Error)]
pub enum ExaError {
    /// Returned when no API key is configured on the client.
    #[error("API key not configured")]
    MissingApiKey,

    /// HTTP-level error from the underlying HTTP client (e.g., connection failure).
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// API-level error returned by the Exa API for non-success responses.
    #[error("API error ({status}): {message}")]
    Api {
        /// HTTP status code of the error response.
        status: u16,

        /// Human-readable error message from the API.
        message: String,

        /// Machine-readable error tag identifying the failure type.
        tag: String,

        /// Unique request identifier for debugging.
        request_id: String,
    },

    /// Error during JSON serialization or deserialization.
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

impl ExaError {
    /// Create an `Api` error from an HTTP status and parsed error response body.
    pub fn from_api_error(status: u16, error: ErrorResponse) -> Self {
        ExaError::Api {
            status,
            message: error.error,
            tag: error.tag,
            request_id: error.request_id,
        }
    }
}
