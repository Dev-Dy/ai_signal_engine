use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct Signal {
    pub store: bool,
    pub signal: String,
    pub confidence: f64,
    pub reason: String,
}

