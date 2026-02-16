# AI Signal Engine

Real-time BTC/USDT signal pipeline with:
- A Rust stream consumer (`src/main.rs`) reading Binance trade ticks.
- Feature extraction over a short rolling window.
- A Python inference API (`training/inference_api.py`) serving a trained classifier.

## Current Status

This repository currently runs as a single Rust binary + Python API flow. There are additional Rust modules under `src/api`, `src/db`, `src/signals`, `src/engine`, `src/features`, and `src/ingestion` that look like in-progress architecture and are not wired into the active `main.rs` entrypoint.

## Project Layout

- `src/main.rs`: Active runtime loop (Binance websocket -> feature calc -> ML API call).
- `training/train_model.py`: Trains a classifier from `data/btc_1m.csv`, writes model artifacts.
- `training/inference_api.py`: Flask server exposing `/health` and `/predict`.
- `scripts/run_all.ps1`: Convenience script to start inference API then run Rust engine.
- `data/btc_1m.csv`: Training dataset.
- `models/`: Saved model/scaler/features artifacts (created by training script).

## Requirements

- Rust 1.75+ (edition 2021 crate)
- Python 3.10+
- Pip packages:
  - `flask`
  - `numpy`
  - `pandas`
  - `scikit-learn`
  - `joblib`

## Setup

### 1. Install Python dependencies

```powershell
python -m pip install flask numpy pandas scikit-learn joblib
```

### 2. Train model artifacts (first time, or when retraining)

```powershell
python training/train_model.py
```

Expected outputs:
- `models/btc_model.pkl`
- `models/scaler.pkl`
- `models/features.pkl`

## Run

### Option A: one command

```powershell
powershell -ExecutionPolicy Bypass -File scripts/run_all.ps1
```

### Option B: separate terminals

Terminal 1:

```powershell
python training/inference_api.py
```

Terminal 2:

```powershell
cargo run
```

## Runtime Flow

1. Rust checks `http://localhost:8000/health`.
2. Rust connects to Binance websocket `btcusdt@trade`.
3. Prices are buffered in a short rolling window.
4. On significant price movement, Rust sends engineered features to `POST /predict`.
5. If confidence is above threshold, signal is printed to stdout.

## API Contract (`/predict`)

JSON request keys expected by Python API:
- `return_1`
- `return_3`
- `return_5`
- `return_10`
- `volatility_3`
- `volatility_5`
- `volatility_10`
- `volume_change`
- `volume_ma_5`

Response shape:

```json
{
  "signal": "bullish",
  "confidence": 0.73
}
```

## Quick Validation

- `cargo check`
- `python training/inference_api.py` then open `http://localhost:8000/health`

## Notes

- `.env` currently contains `AI_MODEL=mistral`, but this value is not used by `src/main.rs`.
- `signals.db` and REST/WebSocket API modules exist in tree but are not active in the current entrypoint.

## Next Improvements

- Move hardcoded runtime values (symbol, thresholds, endpoints) into config.
- Reconnect/backoff logic for Binance websocket and inference API failures.
- Persist signals to SQLite and expose the Axum API modules.
- Add tests for feature generation and API contract consistency.
