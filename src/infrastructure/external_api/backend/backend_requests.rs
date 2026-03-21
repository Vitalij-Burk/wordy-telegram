use reqwest::header;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{domain::models::{translate::Translate, user::User, word_pair::WordPair}, infrastructure::external_api::auth::auth_requests::TokensResponse};

#[derive(Debug, Clone)]
pub struct BackendRequestsBroker {
    http_client: reqwest::Client,
    server_addr: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserRequest {
    pub key: String,
    pub name: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginByKeyRequest {
    pub key: String,
    pub plain_password: String
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetWordPairsRequest {
    pub user_id: Uuid,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslateRequest {
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveWordPairRequest {
    pub target_text: String,
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}

impl BackendRequestsBroker {
    pub fn new(server_addr: &str) -> Self {
        let http_client = reqwest::Client::new();
        let server_addr = server_addr.to_string();

        Self {
            http_client,
            server_addr,
        }
    }

    pub async fn register(&self, params: &CreateUserRequest) -> Result<TokensResponse, reqwest::Error> {
        let resp = self
            .http_client
            .post(format!("{}/register", self.server_addr))
            .json(&params)
            .send()
            .await?;
        let tokens_response: TokensResponse = resp.json::<TokensResponse>().await?;

        Ok(tokens_response)
    }

    pub async fn login_by_key(&self, params: &LoginByKeyRequest) -> Result<TokensResponse, reqwest::Error> {
        let resp = self
            .http_client
            .post(format!("{}/login_by_key", self.server_addr))
            .json(&params)
            .send()
            .await?;
        let tokens_response = resp.json::<TokensResponse>().await?;

        Ok(tokens_response)
    }

    pub async fn create_user(&self, params: &CreateUserRequest) -> Result<User, reqwest::Error> {
        let resp = self
            .http_client
            .post(format!("{}/user/create/", self.server_addr))
            .json(&params)
            .send()
            .await?;
        let user = resp.json::<User>().await?;

        Ok(user)
    }

    pub async fn get_word_pairs_by_user_key(
        &self,
        key: &str,
        token: &str
    ) -> Result<Vec<WordPair>, reqwest::Error> {
        let resp = self
            .http_client
            .get(format!(
                "{}/user/key/{}/wordpairs/",
                self.server_addr,
                key.to_string()
            ))
            .header(header::AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        let word_pairs = resp.json::<Vec<WordPair>>().await?;

        Ok(word_pairs)
    }

    pub async fn get_translate(
        &self,
        params: &TranslateRequest,
        token: &str
    ) -> Result<Translate, reqwest::Error> {
        let resp = self
            .http_client
            .post(format!("{}/translate/", self.server_addr))
            .json(&params)
            .header(header::AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        let translate = resp.json::<Translate>().await?;

        Ok(translate)
    }

    pub async fn save_word_pair_by_user_key(
        &self,
        key: &str,
        params: &SaveWordPairRequest,
        token: &str
    ) -> Result<WordPair, reqwest::Error> {
        let resp = self
            .http_client
            .post(format!(
                "{}/user/key/{}/wordpair/create/",
                self.server_addr,
                key.to_string()
            ))
            .json(&params)
            .header(header::AUTHORIZATION, format!("Bearer {}", token))
            .send()
            .await?;
        let word_pair = resp.json::<WordPair>().await?;

        Ok(word_pair)
    }
}
