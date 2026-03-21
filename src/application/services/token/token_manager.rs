use redis::{RedisError, aio::MultiplexedConnection};
use uuid::Uuid;

use crate::{
    domain::models::claims::ClientClaims,
    infrastructure::{
        external_api::auth::auth_requests::{AuthRequestsBroker, RefreshTokenRequest},
        storage::redis::io::redis_io::RedisIO,
    },
};

#[derive(Debug, Clone)]
pub struct TokenManager {
    pub redis_io: RedisIO<MultiplexedConnection>,
    pub broker: AuthRequestsBroker,
}

impl TokenManager {
    pub async fn init_tokens(
        &mut self,
        claims: ClientClaims,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let token_data = self.broker.get_token_pair(&claims).await?;

        self.redis_io
            .setex(
                &format!("tokens:{}_access", &claims.sub),
                &token_data.0,
                60 * 15,
            )
            .await?;
        self.redis_io
            .setex(
                &format!("tokens:{}_refresh", &claims.sub),
                &format!("{},{}", token_data.1.0, token_data.1.1),
                60 * 60 * 24 * 7,
            )
            .await?;

        Ok(())
    }

    pub async fn get_access(&mut self, user_id: Uuid) -> Result<String, RedisError> {
        let access = self
            .redis_io
            .get(&format!("tokens:{}_access", &user_id))
            .await?;

        Ok(access)
    }

    pub async fn refresh(&mut self, user_id: Uuid) -> Result<(), Box<dyn std::error::Error>> {
        let encrypted_refresh_with_nonce = self
            .redis_io
            .get(&format!("tokens:{}_refresh", &user_id))
            .await?;
        let access = self
            .redis_io
            .get(&format!("tokens:{}_access", &user_id))
            .await?;

        let split = encrypted_refresh_with_nonce.split(",");
        let encrypted_refresh_with_nonce_vec: Vec<&str> = split.collect();

        let encrypted_refresh = encrypted_refresh_with_nonce_vec[0].to_string();
        let nonce = encrypted_refresh_with_nonce_vec[1].to_string();

        let request = RefreshTokenRequest((encrypted_refresh, nonce), access);

        let token_data = self.broker.refresh_token(&request).await?;

        self.redis_io
            .setex(
                &format!("tokens:{}_access", &user_id),
                &token_data.0,
                60 * 15,
            )
            .await?;
        self.redis_io
            .setex(
                &format!("tokens:{}_refresh", &user_id),
                &format!("{},{}", token_data.1.0, token_data.1.1),
                60 * 60 * 24 * 7,
            )
            .await?;

        Ok(())
    }
}
