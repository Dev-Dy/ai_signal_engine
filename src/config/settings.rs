use std::env;

pub struct Settings {
    pub ai_model: String,
}

impl Settings {
    pub fn load() -> Self {
        let ai_model =
            env::var("AI_MODEL").unwrap_or_else(|_| "mistral".to_string());

        Settings { ai_model }
    }
}
