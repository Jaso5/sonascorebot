use serde::Deserialize;

pub type Integer = i64;

#[derive(Debug, Deserialize)]
pub struct APIResult {
    // pub ok: bool,
    pub result: Vec<UpdateRaw>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateRaw {
    /// The update's unique identifier. Update identifiers start from a certain positive number and increase sequentially. This identifier becomes especially handy if you're using webhooks, since it allows you to ignore repeated updates or to restore the correct update sequence, should they get out of order. If there are no new updates for at least a week, then the identifier of the next update will be chosen randomly instead of sequentially.
    pub update_id: Integer,
    /// Optional. New incoming message of any kind - text, photo, sticker, etc.
    pub message: Option<MessageRaw>,
}

#[derive(Debug, Deserialize)]
pub struct MessageRaw {
    /// Unique message identifier inside this chat; 0 for ephemeral messages. In specific instances (e.g., a message containing a video sent to a big chat), the server might automatically schedule a message instead of sending it immediately. In such cases, this field will be 0 and the relevant message will be unusable until it is actually sent.
    pub message_id: Option<Integer>,
    /// Optional. Unique identifier of a message thread or forum topic to which the message belongs; for supergroups and private chats only
    pub message_thread_id: Option<Integer>,
    /// Optional. Sender of the message; may be empty for messages sent to channels. For backward compatibility, if the message was sent on behalf of a chat, the field contains a fake sender user in non-channel chats.
    pub from: Option<UserRaw>,
    /// Date the message was sent in Unix time. It is always a positive number, representing a valid date.
    pub date: Integer,
    // Chat the message belongs to
    pub chat: ChatRaw,
    /// Optional. For replies in the same chat and message thread, the original message. Note that the Message object in this field will not contain further reply_to_message fields even if it itself is a reply. If the message is a reply to an ephemeral message, then this field may be omitted.
    // reply_to_message: Option<Message>,
    pub reply_to_message: Option<serde_json::Value>,
    /// Optional. For text messages, the actual UTF-8 text of the message
    pub text: Option<String>,
    /// Optional. Message is a sticker, information about the sticker
    pub sticker: Option<StickerRaw>,
}

#[derive(Debug, Deserialize)]
pub struct UserRaw {
    /// Unique identifier for this user or bot. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a 64-bit integer or double-precision float type is safe for storing this identifier.
    pub id: Integer,
    /// User's or bot's first name
    pub first_name: String,
    /// Optional. User's or bot's last name
    pub last_name: Option<String>,
    /// Optional. User's or bot's username
    pub username: Option<String>,
}

impl Into<String> for UserRaw {
    fn into(self) -> String {
        if let Some(username) = self.username {
            username
        } else {
            self.first_name
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ChatRaw {
    /// Unique identifier for this chat. This number may have more than 32 significant bits and some programming languages may have difficulty/silent defects in interpreting it. But it has at most 52 significant bits, so a signed 64-bit integer or double-precision float type is safe for storing this identifier.
    pub id: Integer,
    /// Optional. Title, for supergroups, channels and group chats
    pub title: Option<String>,
    /// Optional. Username, for private chats, supergroups and channels if available
    pub username: Option<String>,
}

impl Into<String> for ChatRaw {
    fn into(self) -> String {
        if let Some(title) = self.title {
            title
        } else {
            if let Some(username) = self.username {
                username
            } else {
                String::from("Unknown Chat")
            }
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct StickerRaw {
    /// Identifier for this file, which can be used to download or reuse the file
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    pub file_unique_id: String,
}
