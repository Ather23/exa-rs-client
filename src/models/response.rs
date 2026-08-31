use serde::{Deserialize, Serialize};

/// The response from a search request to the Exa API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    /// A list of search results containing title, URL, published date, and author.
    pub results: Vec<SearchResult>,

    /// Unique identifier for the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_id: Option<String>,

    /// Deprecated legacy field. Current production responses may return an empty
    /// string; clients should not branch on this value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolved_search_type: Option<String>,

    /// Deprecated. Combined context string from search results. Use highlights
    /// or text instead.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,

    /// Cost breakdown for the search request in dollars.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_dollars: Option<CostDollars>,

    /// Server-side processing time in milliseconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_time: Option<f64>,

    /// Synthesized output when `output_schema` is provided in the request.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<SearchSynthesisOutput>,
}

/// A single search result from the Exa API.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    /// The title of the search result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,

    /// The URL of the search result.
    pub url: String,

    /// The published date of the page in ISO 8601 format.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_date: Option<String>,

    /// The author of the page, if available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,

    /// Unique identifier for the result (typically the URL).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,

    /// URL to an image associated with the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,

    /// URL to the favicon of the result's domain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub favicon: Option<String>,

    /// The extracted text content from the page (when `contents.text` is requested).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,

    /// Relevant text snippets extracted by the LLM (when `contents.highlights` is requested).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub highlights: Option<Vec<String>>,

    /// LLM-generated summary of the page (when `contents.summary` is requested).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,

    /// Relevance score for the result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<f64>,
}

/// Cost breakdown for a search request.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CostDollars {
    /// Total cost of the request in dollars.
    pub total: f64,

    /// Breakdown of search costs by type.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<SearchCostBreakdown>,
}

/// Breakdown of search costs by search type.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchCostBreakdown {
    /// Cost for neural search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub neural: Option<f64>,

    /// Cost for keyword search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<f64>,

    /// Cost for auto search.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto: Option<f64>,
}

/// Synthesized output from the search when `output_schema` is provided.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSynthesisOutput {
    /// The type of output ("text" or "object").
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,

    /// The synthesized content matching the provided schema.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<serde_json::Value>,
}

/// A chunk from a streaming search response (Server-Sent Events).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StreamChunk {
    /// Unique identifier for the request.
    pub request_id: String,

    /// The type of chunk: "text-delta", "grounding", "results", "stream-reset", "done", or "error".
    pub r#type: String,

    /// Text delta content for "text-delta" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delta: Option<String>,

    /// Search results for "results" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<Vec<SearchResult>>,

    /// Synthesized output for "done" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<SearchSynthesisOutput>,

    /// Processing time in milliseconds for "done" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search_time: Option<f64>,

    /// Cost breakdown for "done" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost_dollars: Option<CostDollars>,

    /// Field-level grounding information for "grounding" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grounding: Option<Vec<GroundingInfo>>,

    /// Error information for "error" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<StreamError>,

    /// Stream reset indicator for "stream-reset" chunks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stream_reset: Option<bool>,
}

/// Field-level grounding information linking output to source citations.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroundingInfo {
    /// Field path in the output (e.g., "content" or "companies\[0\].funding").
    pub field: String,

    /// Citations supporting this output field.
    pub citations: Vec<Citation>,

    /// Model-reported confidence level: "low", "medium", or "high".
    pub confidence: String,
}

/// A citation linking output to a source URL.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Citation {
    /// Source URL.
    pub url: String,

    /// Source title.
    pub title: String,

    /// Unique identifier for the citation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
}

/// Error information from a streaming response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamError {
    /// Human-readable error message.
    pub message: String,
}
