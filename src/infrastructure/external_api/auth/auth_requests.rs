use serde::{Deserialize, Serialize};

use crate::domain::models::claims::ClientClaims;

#[derive(Debug, Clone)]
pub struct AuthRequestsBroker {
    http_client: reqwest::Client,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokensResponse(pub String, pub (String, String));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshTokenRequest(pub (String, String), pub String);

impl AuthRequestsBroker {
    pub fn new() -> Self {
        let http_client = reqwest::Client::new();

        Self { http_client }
    }
    pub async fn get_token_pair(
        &self,
        claims: &ClientClaims,
    ) -> Result<TokensResponse, Box<dyn std::error::Error>> {
        let resp = self
            .http_client
            .post(format!("{}/generate", std::env::var("AUTH_ADDRESS")?))
            .json(&claims)
            .send()
            .await?;

        let tokens_response: TokensResponse = resp.json().await?;

        Ok(tokens_response)
    }

    pub async fn refresh_token(
        &self,
        request: &RefreshTokenRequest,
    ) -> Result<TokensResponse, Box<dyn std::error::Error>> {
        let resp = self
            .http_client
            .post(format!("{}/refresh", std::env::var("AUTH_ADDRESS")?))
            .json(&request)
            .send()
            .await?;

        let tokens_response: TokensResponse = resp.json().await?;

        Ok(tokens_response)
    }
}
