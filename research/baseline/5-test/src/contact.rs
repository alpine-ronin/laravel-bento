use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

#[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Contact {
    pub name: String,
    pub email: String,
    pub message: String,
}

/// Validates a raw JSON body. Returns the contact, or a map of field => messages.
pub fn validate(input: &Value) -> Result<Contact, Value> {
    let mut errors = Map::new();
    let mut field = |key: &str| -> String {
        input
            .get(key)
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .unwrap_or_default()
    };
    let name = field("name");
    let email = field("email");
    let message = field("message");

    if name.is_empty() {
        errors.insert("name".into(), json!(["The name field is required."]));
    }
    if email.is_empty() {
        errors.insert("email".into(), json!(["The email field is required."]));
    } else if !is_email(&email) {
        errors.insert(
            "email".into(),
            json!(["The email field must be a valid email address."]),
        );
    }
    if message.is_empty() {
        errors.insert("message".into(), json!(["The message field is required."]));
    } else if message.chars().count() < 10 {
        errors.insert(
            "message".into(),
            json!(["The message field must be at least 10 characters."]),
        );
    }

    if errors.is_empty() {
        Ok(Contact { name, email, message })
    } else {
        Err(Value::Object(errors))
    }
}

fn is_email(s: &str) -> bool {
    let Some((local, domain)) = s.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !s.contains(char::is_whitespace)
        && !domain.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
}
