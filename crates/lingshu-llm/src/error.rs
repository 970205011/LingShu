use thiserror::Error;

#[derive(Debug, Error, Clone)]
pub enum LlmError {
    #[error("API error: {0}")]
    ApiError(String),
    #[error("Invalid request: {0}")]
    InvalidRequest(String),
    #[error("Network error: {0}")]
    NetworkError(String),
    #[error("Rate limited: {0}")]
    RateLimited(String),
    #[error("Authentication error: {0}")]
    AuthError(String),
    #[error("Provider error: {0}")]
    ProviderError(String),
    #[error("Not supported: {0}")]
    NotSupported(String),
    #[error("Timeout")]
    Timeout,
    #[error("Cancelled")]
    Cancelled,
    #[error("Missing configuration: {0}")]
    MissingConfig(String),
    #[error("Serialization error: {0}")]
    Serialization(String),
    #[error("Stream error: {0}")]
    StreamError(String),
}

impl LlmError {
    pub fn from_async_openai(err: async_openai::error::OpenAIError) -> Self {
        match err {
            async_openai::error::OpenAIError::ApiError(api) => {
                let status = api.code.as_ref().map(|c| c.to_string()).unwrap_or_default();
                match status.as_str() {
                    "401" => LlmError::AuthError(api.message),
                    "429" => LlmError::RateLimited(api.message),
                    "408" | "504" => LlmError::Timeout,
                    _ => LlmError::ApiError(format!("{} {}", status, api.message)),
                }
            }
            async_openai::error::OpenAIError::Reqwest(e) => {
                if e.is_timeout() {
                    LlmError::Timeout
                } else if e.is_connect() {
                    LlmError::NetworkError(e.to_string())
                } else {
                    LlmError::NetworkError(e.to_string())
                }
            }
            async_openai::error::OpenAIError::JSONDeserialize(e) => {
                LlmError::Serialization(e.to_string())
            }
            async_openai::error::OpenAIError::StreamError(e) => LlmError::StreamError(e),
            async_openai::error::OpenAIError::FileSaveError(e) => LlmError::ProviderError(e),
            async_openai::error::OpenAIError::FileReadError(e) => LlmError::ProviderError(e),
            _ => LlmError::ProviderError(err.to_string()),
        }
    }
}

impl serde::Serialize for LlmError {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> serde::Deserialize<'de> for LlmError {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Ok(LlmError::ProviderError(s))
    }
}

impl<T> From<std::sync::mpsc::SendError<T>> for LlmError {
    fn from(err: std::sync::mpsc::SendError<T>) -> Self {
        LlmError::StreamError(err.to_string())
    }
}

impl From<anyhow::Error> for LlmError {
    fn from(err: anyhow::Error) -> Self {
        LlmError::ProviderError(err.to_string())
    }
}

impl From<serde_json::Error> for LlmError {
    fn from(err: serde_json::Error) -> Self {
        LlmError::Serialization(err.to_string())
    }
}

impl From<reqwest::Error> for LlmError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            LlmError::Timeout
        } else if err.is_connect() {
            LlmError::NetworkError(err.to_string())
        } else {
            LlmError::NetworkError(err.to_string())
        }
    }
}

impl From<std::io::Error> for LlmError {
    fn from(err: std::io::Error) -> Self {
        LlmError::NetworkError(err.to_string())
    }
}
