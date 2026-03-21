use std::{collections::HashMap, sync::{Arc, Mutex}};

use teloxide::{ApiError, RequestError, prelude::*, utils::command::BotCommands};

use crate::{
    application::services::chat::chat_manager::ChatManager,
    infrastructure::{
        external_api::backend::backend_requests::{CreateUserRequest, LoginByKeyRequest, TranslateRequest},
        storage::redis::io::redis_io::RedisIO,
        utils::convert::parse_to_translate_data,
    },
};

mod application;
mod domain;
mod infrastructure;

#[derive(Debug, Clone)]
struct AppState {
    chat_managers: HashMap<ChatId, ChatManager>
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt().init();

    log::info!("Starting bot");

    let bot = Bot::from_env();

    let redis_client = redis::Client::open(std::env::var("BOT_REDIS_URL")?)?;
    let redis_io = RedisIO::new(redis_client.get_multiplexed_async_connection().await?);
    let server_addr = std::env::var("SERVER_ADDRESS")?;
    let chat_managers = HashMap::new();

    let state = Arc::new(Mutex::new(AppState {
        chat_managers
    }));

    Command::repl(bot, move |bot: Bot, msg: Message, cmd: Command| {
        let mut state = state.lock().unwrap();
        let local_redis_io = redis_io.clone();
        let chat_manager: ChatManager;
        if state.chat_managers.contains_key(&msg.chat.id) {
            chat_manager = state.chat_managers[&msg.chat.id].clone();
        } else {
            let new_chat_manager = ChatManager::new(&msg.chat.id, local_redis_io, &server_addr).unwrap();
            chat_manager = new_chat_manager;
            state.chat_managers.insert(msg.chat.id, chat_manager.clone());
        }
        answer(bot, msg, cmd, chat_manager)
    }).await;

    Ok(())
}

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "These commands are supported:"
)]
enum Command {
    #[command(description = "display this text.")]
    Help,
    #[command(description = "Register.", parse_with = "split")]
    Register { name: String, password: String },
    #[command(description = "Login.", parse_with = "split")]
    Login { password: String },
    #[command(description = "Make translate.", parse_with = parse_to_translate_data)]
    Translate {
        source_text: String,
        target_language: String,
        source_language: String,
    },
    #[command(description = "Get translates.", parse_with = "split")]
    Get {},
}

async fn answer(bot: Bot, msg: Message, cmd: Command, mut chat_manager: ChatManager) -> ResponseResult<()> {
    match cmd {
        Command::Help => {
            bot.send_message(msg.chat.id, Command::descriptions().to_string())
                .await?
        }
        Command::Register { name, password } => {
            let create_user_req = CreateUserRequest {
                key: chat_manager.chat_key.clone(),
                name: name,
                password: password,
            };
            chat_manager
                .register_cmd(&create_user_req)
                .await
                .map_err(|error| match error {
                    _ => RequestError::Api(ApiError::Unknown(error.to_string())),
                })?;

            bot.send_message(msg.chat.id, "You registered successfully!").await?
        }
        Command::Login { password } => {
            let create_user_req = LoginByKeyRequest {
                key: chat_manager.chat_key.clone(),
                plain_password: password,
            };
            chat_manager
                .login_cmd(&create_user_req)
                .await
                .map_err(|error| match error {
                    _ => RequestError::Api(ApiError::Unknown(error.to_string())),
                })?;

            bot.send_message(msg.chat.id, "You registered successfully!").await?
        }
        Command::Translate {
            source_text,
            target_language,
            source_language,
        } => {
            let translate_request = TranslateRequest {
                source_text,
                target_language,
                source_language,
            };
            let resp = chat_manager
                .translate_cmd(&translate_request)
                .await
                .map_err(|error| match error {
                    _ => RequestError::Api(ApiError::Unknown(error.to_string())),
                })?;

            bot.send_message(
                msg.chat.id,
                format!(
                    "{} [{}] - {} [{}]",
                    &resp.source_text,
                    &resp.source_language,
                    &resp.target_text,
                    &resp.target_language,
                ),
            )
            .await?
        }
        Command::Get {} => {
            chat_manager.get_cmd().await.map_err(|error| match error {
                _ => RequestError::Api(ApiError::Unknown(error.to_string())),
            })?;

            bot.send_message(msg.chat.id, "Done!").await?
        }
    };

    Ok(())
}
