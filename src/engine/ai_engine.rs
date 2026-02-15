use serde::{Deserialize, Serialize};
use crate::signals::model::Signal;

#[derive(Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

pub async fn get_ai_signal(
    prev: f64,
    current: f64,
    model: &str,
) -> Option<Signal> {
    let client = reqwest::Client::new();

    let prompt = format!(
        "BTC moved from {} to {}.

Decide if this is a valuable trading signal.

Respond ONLY with valid JSON.
No extra text.

Format exactly like this:
{{\"store\":true,\"signal\":\"bullish\",\"confidence\":0.7,\"reason\":\"short explanation\"}}",
        prev, current
    );

    let request = OllamaRequest {
        model: model.to_string(),
        prompt,
        stream: false,
    };

    let response = client
        .post("http://localhost:11434/api/generate")
        .json(&request)
        .send()
        .await
        .ok()?;

    let data: OllamaResponse = response.json().await.ok()?;

    println!("Raw AI response: {}", data.response);

    serde_json::from_str::<Signal>(&data.response).ok()
}
