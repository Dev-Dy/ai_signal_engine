use crate::signals::model::Signal;
use super::ai_trait::AiEngine;
use super::ai_error::AiError;
use serde::Serialize;

pub struct MlApiEngine {
    pub endpoint: String,
}

#[derive(Serialize)]
struct MlRequest {
    return_1: f64,
    return_3: f64,
    return_5: f64,
    return_10: f64,
    volatility_3: f64,
    volatility_5: f64,
    volatility_10: f64,
    volume_change: f64,
    volume_ma_5: f64,
}

#[async_trait::async_trait]
impl AiEngine for MlApiEngine {
    async fn analyze(
        &self,
        prev: f64,
        current: f64,
    ) -> Result<Signal, AiError> {
        let client = reqwest::Client::new();

        // Very simple feature set for now
        let return_1 = (current - prev) / prev;

        let request = MlRequest {
            return_1,
            return_3: return_1,
            return_5: return_1,
            return_10: return_1,
            volatility_3: return_1.abs(),
            volatility_5: return_1.abs(),
            volatility_10: return_1.abs(),
            volume_change: 0.0,
            volume_ma_5: 0.0,
        };

        let response = client
            .post(&self.endpoint)
            .json(&request)
            .send()
            .await
            .map_err(|e| AiError::HttpError(e.to_string()))?;

        let json: serde_json::Value = response
            .json()
            .await
            .map_err(|e| AiError::InvalidResponse(e.to_string()))?;

        let signal = json["signal"]
            .as_str()
            .unwrap_or("neutral")
            .to_string();

        let confidence = json["confidence"]
            .as_f64()
            .unwrap_or(0.0);

        Ok(Signal {
            store: confidence > 0.6,
            signal,
            confidence,
            reason: "ML model".to_string(),
        })
    }
}
