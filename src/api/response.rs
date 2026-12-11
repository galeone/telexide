use crate::{
    model::{Update, UpdateContent},
    utils::result::{Result, TelegramError},
};
use serde::{Deserialize, Serialize};

/// The response object that gets returned from the telegram API
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Response {
    pub ok: bool,
    pub description: Option<String>,
    pub result: Option<serde_json::Value>,
}

impl<T> From<Response> for Result<T>
where
    T: serde::de::DeserializeOwned,
{
    fn from(resp: Response) -> Result<T> {
        if resp.ok {
            Ok(serde_json::from_value(resp.result.ok_or_else(|| {
                TelegramError::Unknown("response had no result".to_owned())
            })?)?)
        } else if resp.description.is_some() {
            Err(TelegramError::APIResponseError(
                resp.description
                    .unwrap_or_else(|| "api error does not contain description".to_owned()),
            )
            .into())
        } else {
            Err(TelegramError::Unknown(
                "got error without description from the telegram api".to_owned(),
            )
            .into())
        }
    }
}

impl Response {
    /// Converts the response of a `getUpdates` call into the list of updates.
    ///
    /// Unlike the generic conversion, an update that can't be deserialized
    /// (e.g. because Telegram introduced a new type this library doesn't know)
    /// does not make the whole batch fail: it is logged and replaced by an
    /// update with [`UpdateContent::Unknown`] content, keeping its `update_id`.
    /// This way the offset keeps advancing and the bot does not get stuck
    /// requesting the very same batch of updates over and over.
    pub(crate) fn into_updates(self) -> Result<Vec<Update>> {
        let raw: Vec<serde_json::Value> = Result::from(self)?;
        Ok(raw
            .into_iter()
            .filter_map(
                |value| match serde_json::from_value::<Update>(value.clone()) {
                    Ok(update) => Some(update),
                    Err(err) => {
                        let update_id = value.get("update_id").and_then(serde_json::Value::as_i64);
                        log::error!(
                            "unable to deserialize update {:?}: {}. Skipping it.",
                            update_id,
                            err
                        );
                        update_id.map(|update_id| Update {
                            update_id,
                            content: UpdateContent::Unknown,
                        })
                    },
                },
            )
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn response(result: serde_json::Value) -> Response {
        Response {
            ok: true,
            description: None,
            result: Some(result),
        }
    }

    #[test]
    fn undecodable_update_does_not_fail_the_batch() {
        let resp = response(serde_json::json!([
            {
                "update_id": 10,
                "message": {
                    "message_id": 1,
                    "date": 1_765_000_000,
                    "chat": {"id": 1, "type": "private", "first_name": "a"},
                    "from": {"id": 1, "is_bot": false, "first_name": "a"},
                    "text": "hi"
                }
            },
            {
                "update_id": 11,
                "message": {"message_id": "this is not a number"}
            },
            {"no_update_id": true}
        ]));

        let updates = resp.into_updates().unwrap();
        assert_eq!(updates.len(), 2);
        assert_eq!(updates[0].update_id, 10);
        assert!(matches!(updates[0].content, UpdateContent::Message(_)));
        assert_eq!(updates[1].update_id, 11);
        assert_eq!(updates[1].content, UpdateContent::Unknown);
    }

    #[test]
    fn message_with_new_entity_type_is_decoded() {
        let resp = response(serde_json::json!([{
            "update_id": 12,
            "message": {
                "message_id": 1,
                "date": 1_765_000_000,
                "chat": {"id": 1, "type": "private", "first_name": "a"},
                "from": {"id": 1, "is_bot": false, "first_name": "a"},
                "text": "tomorrow",
                "entities": [{"type": "date_time", "offset": 0, "length": 8, "unix_time": 1_765_000_000}]
            }
        }]));
        let updates = resp.into_updates().unwrap();
        assert_eq!(updates.len(), 1);
        assert!(matches!(updates[0].content, UpdateContent::Message(_)));
    }

    #[test]
    fn api_error_is_propagated() {
        let resp = Response {
            ok: false,
            description: Some("Conflict".to_owned()),
            result: None,
        };
        assert!(resp.into_updates().is_err());
    }
}
