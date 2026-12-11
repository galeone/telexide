pub use super::utils::TextBlock;
use super::User;
use serde::{Deserialize, Serialize};

/// This object represents one special entity in a text message.
/// For example, hashtags, usernames, URLs, etc.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "type")]
pub enum MessageEntity {
    /// A mention (`@username`)
    #[serde(rename = "mention")]
    Mention(TextBlock),
    /// A hashtag (`#hashtag`)
    #[serde(rename = "hashtag")]
    HashTag(TextBlock),
    /// A cashtag (`$USD`)
    #[serde(rename = "cashtag")]
    CashTag(TextBlock),
    /// A bot command (`/start@bot_name`)
    #[serde(rename = "bot_command")]
    BotCommand(TextBlock),
    /// An url (`https://telegram.org`)
    #[serde(rename = "url")]
    Url(TextBlock),
    /// An email address (`do-not-reply@telegram.org`)
    #[serde(rename = "email")]
    Email(TextBlock),
    /// A phone number (`+1-212-555-0123`)
    #[serde(rename = "phone_number")]
    PhoneNumber(TextBlock),
    /// Bold text
    #[serde(rename = "bold")]
    Bold(TextBlock),
    /// Italic text
    #[serde(rename = "italic")]
    Italic(TextBlock),
    /// Underlined text
    #[serde(rename = "underline")]
    Underline(TextBlock),
    /// strikethrough text
    #[serde(rename = "strikethrough")]
    StrikeThrough(TextBlock),
    /// A monowidth code string
    #[serde(rename = "code")]
    Code(TextBlock),
    /// a monowidth code block
    #[serde(rename = "pre")]
    Pre(Pre),
    /// A clickable text URL
    #[serde(rename = "text_link")]
    TextLink(TextLink),
    /// A mention of users without usernames
    #[serde(rename = "text_mention")]
    TextMention(TextMention),
    /// Inline custom emoji stickers
    #[serde(rename = "custom_emoji")]
    CustomEmoji(InlineCustomEmoji),
    /// A spoiler
    #[serde(rename = "spoiler")]
    Spoiler(TextBlock),
    /// Blockquote
    #[serde(rename = "blockquote")]
    Blockquote(TextBlock),
    /// Expandable Blockquote
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockquote(TextBlock),
    /// A formatted date and time
    #[serde(rename = "date_time")]
    DateTime(DateTimeEntity),
    /// An entity type not (yet) supported by this library.
    ///
    /// Telegram adds new entity types over time: without this catch-all, a
    /// single message containing a new entity type would make the
    /// deserialization of the whole update fail.
    #[serde(other)]
    Unknown,
}

/// A formatted date and time
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct DateTimeEntity {
    /// The part of the text that contains the date and time
    #[serde(flatten)]
    pub text_block: TextBlock,
    /// The Unix time associated with the entity
    pub unix_time: Option<i64>,
    /// The string that defines the formatting of the date and time
    pub date_time_format: Option<String>,
}

/// A monowidth code block
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct Pre {
    /// The part of the text that is the code block
    #[serde(flatten)]
    pub text_block: TextBlock,
    /// The programming language of the entity text
    pub language: Option<String>,
}

/// A clickable text URL
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TextLink {
    /// The part of the text that if clicked will open an url
    #[serde(flatten)]
    pub text_block: TextBlock,
    /// The url that will be opened after user taps on the text
    pub url: String,
}

/// For users [without usernames](https://telegram.org/blog/edit#new-mentions)
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct TextMention {
    /// The part of the text that is the mention
    #[serde(flatten)]
    pub text_block: TextBlock,
    /// The mentioned user
    pub user: User,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct InlineCustomEmoji {
    /// The part of the text that is the custom emoji
    #[serde(flatten)]
    pub text_block: TextBlock,
    /// For “`custom_emoji`” only, unique identifier of the custom emoji. Use
    /// [`get_custom_emoji_stickers`] to get full information about the sticker
    ///
    /// [`get_custom_emoji_stickers`]: ../../api/trait.API.html#method.get_custom_emoji_stickers
    pub custom_emoji_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize_date_time_entity() {
        let e: MessageEntity = serde_json::from_str(
            r#"{"type":"date_time","offset":0,"length":5,"unix_time":1765000000,"date_time_format":"r"}"#,
        )
        .unwrap();
        match e {
            MessageEntity::DateTime(d) => {
                assert_eq!(d.unix_time, Some(1_765_000_000));
                assert_eq!(d.date_time_format.as_deref(), Some("r"));
                assert_eq!(d.text_block.offset, 0);
                assert_eq!(d.text_block.length, 5);
            },
            other => panic!("unexpected entity {:?}", other),
        }
    }

    #[test]
    fn deserialize_unknown_entity() {
        let e: MessageEntity = serde_json::from_str(
            r#"{"type":"some_future_entity","offset":0,"length":5,"whatever":true}"#,
        )
        .unwrap();
        assert_eq!(e, MessageEntity::Unknown);
    }
}
