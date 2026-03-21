use std::str::FromStr;

use redis::aio::MultiplexedConnection;
use teloxide::types::ChatId;
use thiserror::Error;
use uuid::Uuid;

use crate::{
    application::services::token::token_manager::TokenManager, domain::models::{user::User, word_pair::WordPair}, infrastructure::{
        external_api::{auth::auth_requests::{AuthRequestsBroker, TokensResponse}, backend::backend_requests::{
            BackendRequestsBroker, CreateUserRequest, LoginByKeyRequest, SaveWordPairRequest, TranslateRequest
        }},
        storage::redis::io::redis_io::RedisIO,
    }
};

#[derive(Debug, Clone)]
pub struct ChatManager {
    pub user_id: Option<Uuid>,
    pub token_manager: TokenManager,
    pub storage: RedisIO<MultiplexedConnection>,
    pub chat_key: String,
    pub backend_broker: BackendRequestsBroker,
}

#[derive(Debug, Error)]
pub enum ChatManagerError {}

impl ChatManager {
    pub fn new(
        chat_id: &ChatId,
        storage: RedisIO<MultiplexedConnection>,
        server_addr: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let chat_id = chat_id;
        let chat_key = chat_id.to_string().parse::<i64>()? / 1000;
        let chat_key = i32::try_from(chat_key)?.to_string();
        let backend_broker = BackendRequestsBroker::new(server_addr);
        let auth_requests_broker = AuthRequestsBroker::new();

        let token_manager = TokenManager {
            redis_io: storage.clone(),
            broker: auth_requests_broker
        };

        let user_id = None;

        Ok(Self {
            storage,
            chat_key,
            backend_broker,
            token_manager,
            user_id
        })
    }

    pub async fn register_cmd(
        &mut self,
        params: &CreateUserRequest,
    ) -> Result<TokensResponse, Box<dyn std::error::Error>> {
        let tokens_response = self.backend_broker.register(&params).await?;

        Ok(tokens_response)
    }

    pub async fn login_cmd(
        &mut self,
        params: &LoginByKeyRequest,
    ) -> Result<TokensResponse, Box<dyn std::error::Error>> {
        let tokens_response = self.backend_broker.login_by_key(&params).await?;

        Ok(tokens_response)
    }

    pub async fn start_cmd(
        &mut self,
        params: &CreateUserRequest,
    ) -> Result<User, Box<dyn std::error::Error>> {
        let user = self.backend_broker.create_user(&params).await?;

        self.storage
            .set(
                &format!("user:{}:id", self.chat_key),
                &format!("{}", user.id),
            )
            .await?;

        self.user_id = Some(user.id);

        Ok(user)
    }

    pub async fn translate_cmd(
        &mut self,
        params: &TranslateRequest,
    ) -> Result<WordPair, Box<dyn std::error::Error>> {
        let user_id: Uuid;

        if let Some(uid) = self.user_id {
            user_id = uid
        } else {
            let storage_uid = self.storage.get(&format!("user:{}:id", self.chat_key)).await?;
            user_id = Uuid::from_str(&storage_uid).unwrap();

            self.user_id = Some(user_id);
        }

        let token = self.token_manager.get_access(user_id).await?;

        let translate = self.backend_broker.get_translate(&params, &token).await?;

        let save_request = SaveWordPairRequest {
            target_text: translate.target_text,
            source_text: translate.source_text,
            target_language: translate.target_language,
            source_language: translate.source_language,
        };

        let word_pair = self
            .backend_broker
            .save_word_pair_by_user_key(&self.chat_key, &save_request, &token)
            .await?;

        Ok(word_pair)
    }

    pub async fn get_cmd(&mut self) -> Result<Vec<WordPair>, Box<dyn std::error::Error>> {
        let user_id: Uuid;

        if let Some(uid) = self.user_id {
            user_id = uid
        } else {
            let storage_uid = self.storage.get(&format!("user:{}:id", self.chat_key)).await?;
            user_id = Uuid::from_str(&storage_uid).unwrap();

            self.user_id = Some(user_id);
        }

        let token = self.token_manager.get_access(user_id).await?;

        let word_pairs = self
            .backend_broker
            .get_word_pairs_by_user_key(&self.chat_key, &token)
            .await?;

        Ok(word_pairs)
    }
}
