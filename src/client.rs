use crate::error::ExaError;
use crate::models::{SearchRequest, SearchResponse};

const DEFAULT_BASE_URL: &str = "https://api.exa.ai";

/// The Exa API client for making search requests.
///
/// Use the builder pattern to create a client instance:
///
/// ```rust
/// use exa_client::ExaClient;
///
/// let client = ExaClient::builder()
///     .api_key("your-api-key")
///     .build();
/// ```
pub struct ExaClient {
    http: reqwest::Client,
    api_key: Option<String>,
    base_url: String,
}

/// Builder for constructing an `ExaClient` instance.
///
/// ```rust
/// use exa_client::ExaClient;
///
/// let client = ExaClient::builder()
///     .api_key("your-api-key")
///     .base_url("https://api.exa.ai")
///     .build();
/// ```
pub struct ExaClientBuilder {
    api_key: Option<String>,
    base_url: String,
}

impl ExaClientBuilder {
    /// Create a new builder with default settings.
    pub fn new() -> Self {
        Self {
            api_key: None,
            base_url: DEFAULT_BASE_URL.to_string(),
        }
    }

    /// Set the API key for authentication.
    ///
    /// The API key is sent in the `x-api-key` header with each request.
    /// You can obtain an API key from <https://dashboard.exa.ai/api-keys>
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Set a custom base URL for the API.
    ///
    /// Defaults to `https://api.exa.ai`. Useful for testing or using
    /// a proxy endpoint.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Build the `ExaClient` instance.
    ///
    /// Note: This does not validate the API key. If no API key is set,
    /// requests will fail with `ExaError::MissingApiKey`.
    pub fn build(self) -> ExaClient {
        ExaClient {
            http: reqwest::Client::new(),
            api_key: self.api_key,
            base_url: self.base_url,
        }
    }
}

impl Default for ExaClientBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl ExaClient {
    /// Create a new builder for constructing an `ExaClient`.
    pub fn builder() -> ExaClientBuilder {
        ExaClientBuilder::new()
    }

    /// Perform a search request against the Exa API.
    ///
    /// # Arguments
    ///
    /// * `request` - The search request containing query and options.
    ///
    /// # Returns
    ///
    /// A `SearchResponse` containing the search results on success,
    /// or an `ExaError` on failure.
    ///
    /// # Errors
    ///
    /// Returns `ExaError::MissingApiKey` if no API key is configured.
    /// Returns `ExaError::Api` if the API returns an error response.
    /// Returns `ExaError::Http` for network-level errors.
    pub async fn search(&self, request: &SearchRequest) -> Result<SearchResponse, ExaError> {
        let api_key = self.api_key.as_ref().ok_or(ExaError::MissingApiKey)?;

        let response = self
            .http
            .post(format!("{}/search", self.base_url))
            .header("x-api-key", api_key)
            .header("Content-Type", "application/json")
            .json(request)
            .send()
            .await?;

        let status = response.status();

        if !status.is_success() {
            let error_body: crate::models::ErrorResponse = response.json().await?;
            return Err(ExaError::from_api_error(status.as_u16(), error_body));
        }

        let search_response: SearchResponse = response.json().await?;
        Ok(search_response)
    }
}
