import pandas as pd
import numpy as np
from pathlib import Path
from sklearn.model_selection import TimeSeriesSplit
from sklearn.ensemble import GradientBoostingClassifier
from sklearn.preprocessing import StandardScaler
from sklearn.metrics import accuracy_score, classification_report
import joblib

# -----------------------------
# Load data
# -----------------------------
data_path = Path("data/btc_1m.csv")
df = pd.read_csv(data_path)

print("Loaded data:", len(df), "rows")

df["timestamp"] = pd.to_datetime(df["timestamp"])

# -----------------------------
# Feature engineering
# -----------------------------
df["return_1"] = df["close"].pct_change(1)
df["return_3"] = df["close"].pct_change(3)
df["return_5"] = df["close"].pct_change(5)
df["return_10"] = df["close"].pct_change(10)

df["volatility_3"] = df["return_1"].rolling(3).std()
df["volatility_5"] = df["return_1"].rolling(5).std()
df["volatility_10"] = df["return_1"].rolling(10).std()

df["volume_change"] = df["volume"].pct_change(1)
df["volume_ma_5"] = df["volume"].rolling(5).mean()

# Target: price up in next 5 minutes
df["future_close"] = df["close"].shift(-5)
df["target"] = (df["future_close"] > df["close"]).astype(int)

# Drop NaNs
df = df.dropna()

features = [
    "return_1",
    "return_3",
    "return_5",
    "return_10",
    "volatility_3",
    "volatility_5",
    "volatility_10",
    "volume_change",
    "volume_ma_5",
]

X = df[features]
y = df["target"]

# -----------------------------
# Time-series split
# -----------------------------
split_index = int(len(X) * 0.8)

X_train = X.iloc[:split_index]
X_test = X.iloc[split_index:]

y_train = y.iloc[:split_index]
y_test = y.iloc[split_index:]

# -----------------------------
# Scaling
# -----------------------------
scaler = StandardScaler()
X_train_scaled = scaler.fit_transform(X_train)
X_test_scaled = scaler.transform(X_test)

# -----------------------------
# Model
# -----------------------------
model = GradientBoostingClassifier(
    n_estimators=150,
    learning_rate=0.05,
    max_depth=3,
    random_state=42,
)

model.fit(X_train_scaled, y_train)

# -----------------------------
# Evaluation
# -----------------------------
preds = model.predict(X_test_scaled)
accuracy = accuracy_score(y_test, preds)

print("\nModel accuracy:", accuracy)
print("\nClassification report:")
print(classification_report(y_test, preds))

# -----------------------------
# Save model
# -----------------------------
model_dir = Path("models")
model_dir.mkdir(exist_ok=True)

joblib.dump(model, model_dir / "btc_model.pkl")
joblib.dump(scaler, model_dir / "scaler.pkl")
joblib.dump(features, model_dir / "features.pkl")

print("\nModel saved to models/")
