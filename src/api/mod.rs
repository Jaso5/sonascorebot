pub mod api;
pub mod raw;

use std::env;

use reqwest::{
    blocking::{Client, RequestBuilder},
    header::CONTENT_TYPE,
};
use serde_json::{from_str, json};

use crate::api::{api::Update, raw::APIResult};

pub struct API {
    token: String,
    offset: i64,
    client: Client,
}

impl API {
    pub fn new() -> Self {
        let token = env::var("TOKEN").expect("Please add bot API token to env: $TOKEN");
        Self {
            token,
            offset: 0,
            client: Client::new(),
        }
    }

    pub fn get(&self, target: &str) -> Result<reqwest::blocking::Response, reqwest::Error> {
        self.client
            .get(format!(
                "https://api.telegram.org/bot{}/{}",
                self.token, target
            ))
            .send()
    }

    pub fn post(&self, target: &str) -> RequestBuilder {
        self.client.post(format!(
            "https://api.telegram.org/bot{}/{}",
            self.token, target
        ))
    }

    pub fn get_updates(&mut self) -> Vec<(i64, Update)> {
        // https://core.telegram.org/bots/api#getupdates
        let res = self
            .get(
                format!(
                    "getUpdates?offset={}&allowed_updates=['message']",
                    self.offset
                )
                .as_str(),
            )
            .unwrap();

        let body = res.text().unwrap();
        let update: APIResult = from_str(body.as_str()).unwrap();

        let messages: Vec<(i64, Update)> = update
            .result
            .into_iter()
            .map(TryFrom::try_from)
            .filter(Result::is_ok)
            .map(Result::unwrap)
            .collect();

        if messages.len() > 0 {
            self.offset = messages.iter().map(|v| v.0).max().unwrap() + 1;
        }

        messages
    }

    pub fn reply(&mut self, chat_id: i64, message_id: i64, text: &str) {
        self.post("sendMessage")
            .header(CONTENT_TYPE, "application/json")
            .body(
                json!({
                    "chat_id": chat_id,
                    "text": text,
                    "disable_notification": true,
                    "reply_parameters": {
                        "message_id": message_id,
                        "chat_id": chat_id,
                        "allow_sending_without_reply": true
                    }
                })
                .to_string(),
            )
            .send()
            .unwrap();
    }

    // pub fn add_reaction(&mut self, target: i64, react: &str) {
    //     // https://core.telegram.org/bots/api#setmessagereaction
    //     todo!()
    // }
}
