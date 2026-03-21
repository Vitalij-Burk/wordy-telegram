use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Translate {
    pub target_text: String,
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}
