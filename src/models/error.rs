use serde::{Deserialize, Serialize};

/// Standard error envelope returned by the Exa API for failed requests.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorResponse {
    /// Unique identifier for the request.
    pub request_id: String,

    /// Human-readable message describing the error.
    pub error: String,

    /// Machine-readable error tag identifying the failure. The set of tags is
    /// open-ended: new tags may be added at any time.
    pub tag: String,
}

/// x402 payment challenge: the standard error envelope extended with x402
/// payment metadata. Returned when payment is required to access a resource.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct X402PaymentChallenge {
    /// Unique identifier for the request.
    pub request_id: String,

    /// Human-readable message describing the payment requirement.
    pub error: String,

    /// Machine-readable error tag.
    pub tag: String,

    /// Version of the x402 protocol used.
    pub x402_version: u32,

    /// The priced resource being requested.
    pub resource: PricedResource,

    /// Payment requirements the server accepts, one per supported rail.
    pub accepts: Vec<serde_json::Value>,

    /// Optional x402 protocol extensions (e.g., Bazaar or AgentKit discovery metadata).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extensions: Option<serde_json::Value>,
}

/// Description of a priced resource in an x402 payment challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PricedResource {
    /// URL of the priced resource.
    pub url: String,

    /// Human-readable resource description.
    pub description: String,

    /// MIME type of the priced resource.
    pub mime_type: String,
}

/// Wrapper for error tag information.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorTag {
    /// The error tag string.
    pub tag: String,
}

/// Known error tag constants returned by the Exa API.
pub mod tags {
    /// A generic default error.
    pub const DEFAULT_ERROR: &str = "DEFAULT_ERROR";

    /// An internal server error occurred.
    pub const INTERNAL_ERROR: &str = "INTERNAL_ERROR";

    /// The provided API key is invalid.
    pub const INVALID_API_KEY: &str = "INVALID_API_KEY";

    /// The request is invalid.
    pub const INVALID_REQUEST: &str = "INVALID_REQUEST";

    /// The request body is invalid.
    pub const INVALID_REQUEST_BODY: &str = "INVALID_REQUEST_BODY";

    /// The query parameter is invalid.
    pub const INVALID_REQUEST_QUERY: &str = "INVALID_REQUEST_QUERY";

    /// The provided JSON schema is invalid.
    pub const INVALID_JSON_SCHEMA: &str = "INVALID_JSON_SCHEMA";

    /// The numResults parameter is invalid.
    pub const INVALID_NUM_RESULTS: &str = "INVALID_NUM_RESULTS";

    /// The requested number of results exceeds the maximum allowed.
    pub const NUM_RESULTS_EXCEEDED: &str = "NUM_RESULTS_EXCEEDED";

    /// No more credits available on the account.
    pub const NO_MORE_CREDITS: &str = "NO_MORE_CREDITS";

    /// The API key budget has been exceeded.
    pub const API_KEY_BUDGET_EXCEEDED: &str = "API_KEY_BUDGET_EXCEEDED";

    /// The team budget has been exceeded.
    pub const TEAM_BUDGET_EXCEEDED: &str = "TEAM_BUDGET_EXCEEDED";

    /// No content was found for the request.
    pub const NO_CONTENT_FOUND: &str = "NO_CONTENT_FOUND";

    /// The request contained prohibited content.
    pub const PROHIBITED_CONTENT: &str = "PROHIBITED_CONTENT";

    /// Insufficient scope for the requested operation.
    pub const INSUFFICIENT_SCOPE: &str = "INSUFFICIENT_SCOPE";

    /// Unable to generate a response for the request.
    pub const UNABLE_TO_GENERATE_RESPONSE: &str = "UNABLE_TO_GENERATE_RESPONSE";

    /// Unsupported publication include filter.
    pub const UNSUPPORTED_PUBLICATION_INCLUDE_FILTER: &str = "UNSUPPORTED_PUBLICATION_INCLUDE_FILTER";

    /// The subpages limit has been exceeded.
    pub const SUBPAGES_LIMIT_EXCEEDED: &str = "SUBPAGES_LIMIT_EXCEEDED";

    /// The requested feature is disabled.
    pub const FEATURE_DISABLED: &str = "FEATURE_DISABLED";

    /// The provided URLs are invalid.
    pub const INVALID_URLS: &str = "INVALID_URLS";

    /// Error fetching a document.
    pub const FETCH_DOCUMENT_ERROR: &str = "FETCH_DOCUMENT_ERROR";

    /// The team has been blocked.
    pub const TEAM_BLOCKED: &str = "TEAM_BLOCKED";

    /// The requested resource was not found.
    pub const NOT_FOUND: &str = "NOT_FOUND";

    /// Rate limit has been exceeded.
    pub const RATE_LIMIT_EXCEEDED: &str = "RATE_LIMIT_EXCEEDED";
}
