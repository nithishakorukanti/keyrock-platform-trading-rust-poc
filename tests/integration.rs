use keyrock_platform_trading_rust_poc::domain::{NewTradeRequest, Side};
use keyrock_platform_trading_rust_poc::risk::RiskEngine;
use keyrock_platform_trading_rust_poc::store::TradingStore;

#[tokio::test]
async fn reconciliation_groups_by_exchange() {
    let store = TradingStore::new();

    let first = NewTradeRequest {
        exchange: "binance".to_string(),
        venue: "spot".to_string(),
        symbol: "BTC-USDT".to_string(),
        side: Side::Buy,
        price: 40_000.0,
        quantity: 0.1,
        trader: "algo-mm-01".to_string(),
        strategy: "maker".to_string(),
    };

    let second = NewTradeRequest {
        exchange: "coinbase".to_string(),
        venue: "spot".to_string(),
        symbol: "ETH-USDT".to_string(),
        side: Side::Sell,
        price: 2_400.0,
        quantity: 2.0,
        trader: "algo-mm-01".to_string(),
        strategy: "hedge".to_string(),
    };

    store.insert_trade(first).await;
    store.insert_trade(second).await;

    let report = store.reconcile().await;

    assert_eq!(report.total_trades, 2);
    assert_eq!(report.unique_exchanges, 2);
    assert_eq!(report.exchange_reports.len(), 2);
}

#[test]
fn risk_engine_rejects_non_allowlisted_exchange() {
    let engine = RiskEngine::default();
    let trade = NewTradeRequest {
        exchange: "unknown-exchange".to_string(),
        venue: "spot".to_string(),
        symbol: "BTC-USDT".to_string(),
        side: Side::Buy,
        price: 10_000.0,
        quantity: 1.0,
        trader: "algo-mm-01".to_string(),
        strategy: "maker".to_string(),
    };

    let result = engine.validate(&trade);
    assert!(result.is_err());
}
