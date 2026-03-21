use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WordPair {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,

    pub target_text: String,
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}
