Write-Host "Starting ML inference server..."

# Start Python server in new window.
Start-Process powershell -ArgumentList "-NoExit", "-Command", "python training/inference_api.py"

$healthUrl = "http://localhost:8000/health"
$maxAttempts = 30
$delaySeconds = 1
$healthy = $false

Write-Host "Waiting for ML inference server health check..."
for ($attempt = 1; $attempt -le $maxAttempts; $attempt++) {
    try {
        $response = Invoke-WebRequest -Uri $healthUrl -Method Get -TimeoutSec 3 -ErrorAction Stop
        if ($response.StatusCode -eq 200) {
            $healthy = $true
            Write-Host "ML inference server is healthy."
            break
        }
    }
    catch {
        # Keep retrying until timeout; server may still be starting up.
    }

    Write-Host "Health check attempt $attempt/$maxAttempts failed; retrying in ${delaySeconds}s..."
    Start-Sleep -Seconds $delaySeconds
}

if (-not $healthy) {
    Write-Error "ML inference server did not become healthy at $healthUrl within $maxAttempts seconds."
    exit 1
}

Write-Host "Starting Rust engine..."
cargo run
