//! Message definition.

use std::fmt::{Error, Formatter};

use serde::Serialize;

/// Represents a message.
#[derive(Serialize, Clone, Eq, Hash, PartialEq, PartialOrd, Ord)]
pub struct Message {
    /// Message type.
    pub tip: String,
    /// Message data (payload).
    pub data: String,
}

impl Message {
    /// Creates a message.
    pub fn new<T>(tip: T, data: T) -> Self
    where
        T: Into<String>,
    {
        Self {
            tip: tip.into(),
            data: data.into(),
        }
    }

    /// Creates a message with JSON serialized payload.
    pub fn json<T, S>(tip: T, data: &S) -> Self
    where
        T: Into<String>,
        S: Serialize,
    {
        Self {
            tip: tip.into(),
            // Keep the existing spacing after colons. JSON escapes newlines inside strings,
            // so only the pretty printer's indentation is removed at the start of each line.
            data: serde_json::to_string_pretty(data)
                .unwrap()
                .lines()
                .map(str::trim_start)
                .collect(),
        }
    }

    /// Returns the message size as the sum of message type and data lengths.
    pub fn size(&self) -> usize {
        self.tip.len() + self.data.len()
    }
}

impl std::fmt::Debug for Message {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(f, "{} {}", self.tip, self.data)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::Message;

    #[test]
    fn json_preserves_string_contents() {
        let payload = json!({
            "text": "a  b",
            "ab": 1,
            "a  b": 2,
            "nested": ["  ", "   leading", "trailing  ", "a    b", "a\n  b\t\"c\""],
            "context": r#"{"seen":["2  1"]}"#,
        });

        let message = Message::json("SEND", &payload);
        assert_eq!(serde_json::from_str::<Value>(&message.data).unwrap(), payload);
    }

    #[test]
    fn json_keeps_single_line_format() {
        let payload = json!({"a": [1, {"b": "x y"}], "c": true});
        let message = Message::json("SEND", &payload);
        assert_eq!(message.data, r#"{"a": [1,{"b": "x y"}],"c": true}"#);
    }
}
