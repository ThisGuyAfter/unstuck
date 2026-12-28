//! The beta's `unstuck.beta3.state` JSON. Unknown fields are kept so nothing is lost.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct State {
    pub tasks: Vec<Task>,
    pub support: String,
    pub rooms: Vec<Value>,
    pub routines: Vec<Routine>,
    pub completed: Value,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

impl Default for State {
    fn default() -> Self {
        State {
            tasks: vec![],
            support: "some".into(),
            rooms: vec![],
            routines: vec![],
            completed: 0.into(),
            extra: Map::new(),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub done: bool,
    /// `created`, `source`, `estimate`, `note`, `parent`, `completedAt`.
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct Routine {
    pub id: String,
    pub name: String,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

pub fn import(json: &str) -> Result<State, serde_json::Error> {
    serde_json::from_str(json)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_a_beta_backup() {
        let json = r#"{"tasks":[{"id":"a","title":"Call","created":1,"done":false,"source":"capture"}],"support":"lots","rooms":[],"routines":[{"id":"r","name":"AM","steps":["x"]}],"completed":0}"#;
        let out = serde_json::to_value(import(json).unwrap()).unwrap();
        assert_eq!(out, serde_json::from_str::<Value>(json).unwrap());
    }

    #[test]
    fn missing_fields_use_defaults_and_junk_fails() {
        assert_eq!(import("{}").unwrap().support, "some");
        assert!(import("[1").is_err());
    }
}
