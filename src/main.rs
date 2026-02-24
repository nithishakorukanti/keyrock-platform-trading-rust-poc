use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use keyrock_platform_trading_rust_poc::domain::{NewTradeRequest, ReconciliationReport, Side, Trade};
use keyrock_platform_trading_rust_poc::risk::RiskEngine;
use keyrock_platform_trading_rust_poc::store::TradingStore;
use keyrock_platform_trading_rust_poc::telemetry::Telemetry;
use tracing::{error, info};

#[derive(Clone)]
struct AppState {
    store: Arc<TradingStore>,
    risk_engine: Arc<RiskEngine>,
    telemetry: Arc<Telemetry>,
}

#[derive(Deserialize)]
struct TradeQuery {
    exchange: Option<String>,
    symbol: Option<String>,
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

#[derive(Serialize)]
struct MetricsResponse {
    ingested_trades: u64,
    rejected_trades: u64,
    reconciliation_runs: u64,
}

#[tokio::main]
async fn main() {
    init_tracing();

    let state = AppState {
        store: Arc::new(TradingStore::new()),
        risk_engine: Arc::new(RiskEngine::default()),
        telemetry: Arc::new(Telemetry::new()),
    };

    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/api/v1/trades", post(ingest_trade).get(list_trades))
        .route("/api/v1/reconciliation", post(reconcile))
        .route("/api/v1/metrics", get(metrics))
        .with_state(state);

    let addr: SocketAddr = "0.0.0.0:8080".parse().expect("valid listen address");
    info!("starting keyrock trading platform poc on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind listener");

    if let Err(err) = axum::serve(listener, app).await {
        error!(?err, "server error");
    }
}

fn init_tracing() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,keyrock_platform_trading_rust_poc=debug".into()),
        )
        .with_target(false)
        .compact()
        .init();
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(HealthResponse { status: "ok", service: "keyrock-platform-trading-rust-poc" }))
}

async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    if state.store.is_ready() {
        (StatusCode::OK, Json(HealthResponse { status: "ready", service: "keyrock-platform-trading-rust-poc" }))
    } else {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(HealthResponse {
                status: "initializing",
                service: "keyrock-platform-trading-rust-poc",
            }),
        )
    }
}

async fn ingest_trade(
    State(state): State<AppState>,
    Json(payload): Json<NewTradeRequest>,
) -> Result<(StatusCode, Json<Trade>), (StatusCode, Json<serde_json::Value>)> {
    state.telemetry.record_ingest_attempt();

    match state.risk_engine.validate(&payload) {
        Ok(()) => {
            let trade = state.store.insert_trade(payload).await;
            state.telemetry.record_ingested_trade();
            Ok((StatusCode::CREATED, Json(trade)))
        }
        Err(err) => {
            state.telemetry.record_rejected_trade();
            Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(serde_json::json!({
                    "error": "risk_validation_failed",
                    "detail": err.to_string(),
                })),
            ))
        }
    }
}

async fn list_trades(
    State(state): State<AppState>,
    Query(query): Query<TradeQuery>,
) -> impl IntoResponse {
    let trades = state
        .store
        .list_trades(query.exchange.as_deref(), query.symbol.as_deref())
        .await;

    (StatusCode::OK, Json(trades))
}

async fn reconcile(State(state): State<AppState>) -> impl IntoResponse {
    state.telemetry.record_reconciliation();
    let report: ReconciliationReport = state.store.reconcile().await;
    (StatusCode::OK, Json(report))
}

async fn metrics(State(state): State<AppState>) -> impl IntoResponse {
    let snapshot = state.telemetry.snapshot();
    (
        StatusCode::OK,
        Json(MetricsResponse {
            ingested_trades: snapshot.ingested_trades,
            rejected_trades: snapshot.rejected_trades,
            reconciliation_runs: snapshot.reconciliation_runs,
        }),
    )
}

#[allow(dead_code)]
fn _example_trade() -> NewTradeRequest {
    NewTradeRequest {
        exchange: "binance".to_string(),
        venue: "spot".to_string(),
        symbol: "BTC-USDT".to_string(),
        side: Side::Buy,
        price: 43500.25,
        quantity: 0.15,
        trader: "algo-mm-01".to_string(),
        strategy: "liquidity-maker".to_string(),
    }
}
