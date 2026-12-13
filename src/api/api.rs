use jiff::Timestamp;
use serde_json::from_value;

use crate::api::raw::{MessageRaw, StickerRaw, UpdateRaw};

pub enum Update {
    Message(Message),
    Reply(Message, Message),
}

impl Update {
    pub fn id(&self) -> i64 {
        match self {
            Self::Message(msg) | Update::Reply(msg, _) => msg.id,
        }
    }

    pub fn msg(&self) -> &Message {
        match self {
            Self::Message(msg) | Update::Reply(msg, _) => msg,
        }
    }
}

#[derive(Debug)]
pub enum ParseError {
    InvalidUpdateType,
    UnknownContent,
}

impl TryFrom<UpdateRaw> for (i64, Update) {
    type Error = ParseError;
    fn try_from(value: UpdateRaw) -> Result<Self, Self::Error> {
        let (message, reply) = value
            .message
            .ok_or(ParseError::InvalidUpdateType)?
            .try_into()?;

        if let Some(reply) = reply {
            Ok((value.update_id, Update::Reply(message, reply)))
        } else {
            Ok((value.update_id, Update::Message(message)))
        }
    }
}

impl TryFrom<MessageRaw> for (Message, Option<Message>) {
    type Error = ParseError;
    fn try_from(value: MessageRaw) -> Result<Self, Self::Error> {
        let reply = value
            .reply_to_message
            .map(from_value::<MessageRaw>)
            .map(Result::unwrap)
            .map(|value| {
                if let (None, None) = (&value.text, &value.sticker) {
                    None
                } else {
                    Some(Message {
                        id: value.message_id.expect("MessageRaw has no ID"),
                        time: Timestamp::from_second(value.date).unwrap(),
                        content: match (value.text, value.sticker) {
                            (Some(text), None) => MessageContent::Text(text),
                            (None, Some(sticker)) => MessageContent::Sticker(sticker),
                            _ => {
                                unreachable!()
                            }
                        },
                        user: value.from.unwrap().into(),
                        channel_id: value.chat.id,
                        channel: value.chat.into(),
                    })
                }
            });

        if let (None, None) = (&value.text, &value.sticker) {
            return Err(ParseError::UnknownContent);
        } else {
            let message = Message {
                id: value.message_id.expect("MessageRaw has no ID"),
                time: Timestamp::from_second(value.date).unwrap(),
                content: match (value.text, value.sticker) {
                    (Some(text), None) => MessageContent::Text(text),
                    (None, Some(sticker)) => MessageContent::Sticker(sticker),
                    (_a, _b) => {
                        // println!("{:?}, {:?}", a, b);
                        unreachable!("There should not be more than one content type in a message")
                    }
                },
                user: value.from.unwrap().into(),
                channel_id: value.chat.id,
                channel: value.chat.into(),
            };

            Ok((message, reply.flatten()))
        }
    }
}

pub struct Message {
    pub id: i64,
    pub time: Timestamp,
    pub content: MessageContent,
    pub user: String,
    pub channel: String,
    pub channel_id: i64,
}

pub enum MessageContent {
    Text(String),
    Sticker(StickerRaw),
}
