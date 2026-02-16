from flask import Flask, request, jsonify
import joblib
import numpy as np
from pathlib import Path
import traceback

app = Flask(__name__)

# -----------------------------
# Load model safely
# -----------------------------
try:
    project_root = Path(__file__).resolve().parent.parent
    model_dir = project_root / "models"

    model = joblib.load(model_dir / "btc_model.pkl")
    scaler = joblib.load(model_dir / "scaler.pkl")
    features = joblib.load(model_dir / "features.pkl")

    print("Model loaded successfully")

except Exception as e:
    print("FATAL: Could not load model")
    print(e)
    exit(1)


# -----------------------------
# Health check
# -----------------------------
@app.route("/health", methods=["GET"])
def health():
    return jsonify({"status": "ok"})


# -----------------------------
# Prediction endpoint
# -----------------------------
@app.route("/predict", methods=["POST"])
def predict():
    try:
        data = request.json

        if not data:
            return jsonify({"error": "Missing JSON body"}), 400

        values = []
        for f in features:
            if f not in data:
                return jsonify({"error": f"Missing feature: {f}"}), 400
            values.append(data[f])

        X = np.array(values).reshape(1, -1)
        X_scaled = scaler.transform(X)

        prob = float(model.predict_proba(X_scaled)[0][1])
        signal = "bullish" if prob > 0.6 else "bearish"

        return jsonify({
            "signal": signal,
            "confidence": prob
        })

    except Exception as e:
        traceback.print_exc()
        return jsonify({"error": str(e)}), 500


if __name__ == "__main__":
    app.run(host="0.0.0.0", port=8000)
