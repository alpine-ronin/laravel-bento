use app::contact::validate;
use serde_json::json;

#[test]
fn accepts_valid_input() {
    let c = validate(&json!({"name": "Ada", "email": "ada@example.com", "message": "0123456789"})).unwrap();
    assert_eq!(c.name, "Ada");
}

#[test]
fn rejects_each_invalid_field() {
    let e = validate(&json!({"name": "", "email": "a@b", "message": "short"})).unwrap_err();
    assert!(e["name"].is_array() && e["email"].is_array() && e["message"].is_array());
}
