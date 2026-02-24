# Keyrock Platform Trading Rust POC

Rust proof-of-concept for a trading and backoffice data platform aligned to the **Rust Engineer - Platform Trading** role.

## What this demonstrates

- Low-latency Rust backend service for trade ingestion and retrieval.
- Risk-first validation before accepting trading events.
- Backoffice-style reconciliation across exchanges.
- Cloud-native deployment assets (Docker, Kubernetes, Terraform starter).
- CI checks for formatting, linting, build, and tests.

## Tech stack

- Rust + Tokio + Axum
- Structured telemetry with `tracing`
- Concurrency-safe in-memory store (`tokio::sync::RwLock`)
- GitHub Actions CI
- Kubernetes manifest starter
- Terraform (AWS provider starter)

## API surface

- `GET /health` -> liveness
- `GET /ready` -> readiness
- `POST /api/v1/trades` -> ingest trade with risk checks
- `GET /api/v1/trades?exchange=...&symbol=...` -> query trades
- `POST /api/v1/reconciliation` -> generate exchange-level backoffice report
- `GET /api/v1/metrics` -> ingestion and reconciliation counters

## Local run

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo run
```

Then test quickly:

```bash
curl -X POST http://localhost:8080/api/v1/trades \
  -H "content-type: application/json" \
  -d '{
    "exchange":"binance",
    "venue":"spot",
    "symbol":"BTC-USDT",
    "side":"buy",
    "price":43123.55,
    "quantity":0.15,
    "trader":"algo-mm-01",
    "strategy":"liquidity-maker"
  }'

curl http://localhost:8080/api/v1/trades
curl -X POST http://localhost:8080/api/v1/reconciliation
curl http://localhost:8080/api/v1/metrics
```

## Container run

```bash
docker build -t keyrock-platform-trading-rust-poc:local .
docker run --rm -p 8080:8080 keyrock-platform-trading-rust-poc:local
```

## Repository layout

- `src/main.rs` -> HTTP server and routes
- `src/risk.rs` -> risk engine and validation rules
- `src/store.rs` -> in-memory trading store and reconciliation logic
- `src/telemetry.rs` -> atomic counters and telemetry snapshots
- `tests/integration.rs` -> reconciliation and risk test coverage
- `infra/kubernetes/deployment.yaml` -> deployment/service starter
- `infra/terraform/main.tf` -> minimal AWS infra starter
- `.github/workflows/ci.yml` -> Rust CI pipeline

## Production extension ideas

1. Replace in-memory store with PostgreSQL or ClickHouse and add async persistence.
2. Add Kafka ingestion for exchange fills and internal booking events.
3. Expose Prometheus metrics and OpenTelemetry traces.
4. Add role-based authN/authZ and signed audit logs for compliance workflows.
