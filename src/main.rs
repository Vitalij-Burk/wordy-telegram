use std::collections::HashMap;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use teloxide::{prelude::*, utils::command::BotCommands};

mod application;
mod bot;
mod domain;
mod infrastructure;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct User {
    pub id: uuid::Uuid,

    pub key: String,
    pub name: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WordPair {
    pub id: uuid::Uuid,
    pub user_id: uuid::Uuid,

    pub target_text: String,
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Translate {
    pub target_text: String,
    pub source_text: String,
    pub target_language: String,
    pub source_language: String,
}

#[tokio::main]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting bot");

    let bot = Bot::from_env();

    Command::repl(bot, answer).await;
}

#[derive(BotCommands, Clone)]
#[command(
    rename_rule = "lowercase",
    description = "These commands are supported:"
)]
enum Command {
    #[command(description = "display this text.")]
    Help,
    #[command(description = "Start.", parse_with = "split")]
    Start { name: String, password: String },
    #[command(description = "Make translate.", parse_with = "split")]
    Translate {
        source_text: String,
        target_language: String,
        source_language: String,
    },
    #[command(description = "Get translates.", parse_with = "split")]
    Get {},
}

async fn answer(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    let client = Client::new();
    let chat_id = msg.chat.id;
    let key = chat_id.to_string().parse::<i64>().unwrap() / 1000;
    let key = i32::try_from(key).unwrap();
    let server_addr = std::env::var("SERVER_ADDRESS").unwrap();
    match cmd {
        Command::Help => {
            bot.send_message(chat_id, Command::descriptions().to_string())
                .await?
        }
        Command::Start { name, password } => {
            let mut params = HashMap::new();
            params.insert("key", key.to_string());
            params.insert("name", name);
            params.insert("password", password);
            let resp = client
                .post(format!("{}/user/create/", server_addr))
                .json(&params)
                .send()
                .await?;
            resp.json::<User>().await?;
            bot.send_message(
                chat_id, "You started!"
            )
            .await?
        }
        Command::Translate {
            source_text,
            target_language,
            source_language,
        } => {
            let mut params = HashMap::new();
            params.insert("source_text", source_text);
            params.insert("target_language", target_language);
            params.insert("source_language", source_language);
            let url = format!(
                "{}/translate/", server_addr
            );
            let resp = client.post(url).json(&params).send().await?;
            let resp_translate = resp.json::<Translate>().await?;
            let mut params = HashMap::new();
            params.insert("source_text", resp_translate.source_text);
            params.insert("target_language", resp_translate.target_language);
            params.insert("source_language", resp_translate.source_language);
            params.insert("target_text", resp_translate.target_text);
            let url = format!(
                "{}/user/key/{}/wordpair/create/",
                server_addr, key.to_string()
            );
            let resp = client.post(url).json(&params).send().await?;
            let resp_word_pair = resp.json::<WordPair>().await?;
            bot.send_message(
                chat_id,
                format!(
                    "{} [{}] - {} [{}]",
                    &resp_word_pair.source_text,
                    &resp_word_pair.source_language,
                    &resp_word_pair.target_text,
                    &resp_word_pair.target_language,
                ),
            )
            .await?
        }
        Command::Get {} => {
            let url = format!(
                "{}/user/key/{}/wordpairs/",
                server_addr, key.to_string()
            );
            let resp = client.get(url).send().await?;
            let resp_word_pairs = resp.json::<Vec<WordPair>>().await?;
            for resp_word_pair in resp_word_pairs.iter() {
                bot.send_message(
                    msg.chat.id,
                    format!(
                        "{} [{}] - {} [{}]",
                        &resp_word_pair.source_text,
                        &resp_word_pair.source_language,
                        &resp_word_pair.target_text,
                        &resp_word_pair.target_language,
                    ),
                )
                .await?;
            }
            bot.send_message(chat_id, "Done!")
                .await?
        }
    };

    Ok(())
}
