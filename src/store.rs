use crate::domain::{ExchangeReconciliation, NewTradeRequest, ReconciliationReport, Side, Trade};
use chrono::Utc;
use std::collections::HashMap;
use tokio::sync::RwLock;
use uuid::Uuid;

#[derive(Debug)]
pub struct TradingStore {
    trades: RwLock<Vec<Trade>>,
}

impl TradingStore {
    pub fn new() -> Self {
        Self {
            trades: RwLock::new(Vec::new()),
        }
    }

    pub fn is_ready(&self) -> bool {
        true
    }

    pub async fn insert_trade(&self, req: NewTradeRequest) -> Trade {
        let trade = Trade {
            trade_id: Uuid::new_v4(),
            exchange: req.exchange.to_lowercase(),
            venue: req.venue,
            symbol: req.symbol,
            side: req.side,
            price: req.price,
            quantity: req.quantity,
            notional_usd: req.price * req.quantity,
            trader: req.trader,
            strategy: req.strategy,
            booked_at: Utc::now(),
        };

        let mut guard = self.trades.write().await;
        guard.push(trade.clone());
        trade
    }

    pub async fn list_trades(&self, exchange: Option<&str>, symbol: Option<&str>) -> Vec<Trade> {
        let exchange_filter = exchange.map(|value| value.to_lowercase());
        let symbol_filter = symbol.map(|value| value.to_uppercase());

        let guard = self.trades.read().await;
        guard
            .iter()
            .filter(|trade| {
                exchange_filter
                    .as_ref()
                    .is_none_or(|filter| &trade.exchange == filter)
            })
            .filter(|trade| {
                symbol_filter
                    .as_ref()
                    .is_none_or(|filter| trade.symbol.to_uppercase() == *filter)
            })
            .cloned()
            .collect()
    }

    pub async fn reconcile(&self) -> ReconciliationReport {
        let guard = self.trades.read().await;
        let mut summary: HashMap<String, ExchangeReconciliation> = HashMap::new();

        for trade in guard.iter() {
            let entry = summary
                .entry(trade.exchange.clone())
                .or_insert(ExchangeReconciliation {
                    exchange: trade.exchange.clone(),
                    trade_count: 0,
                    gross_buy_notional: 0.0,
                    gross_sell_notional: 0.0,
                });

            entry.trade_count += 1;
            match trade.side {
                Side::Buy => entry.gross_buy_notional += trade.notional_usd,
                Side::Sell => entry.gross_sell_notional += trade.notional_usd,
            }
        }

        let mut exchange_reports: Vec<ExchangeReconciliation> = summary.into_values().collect();
        exchange_reports.sort_by(|a, b| a.exchange.cmp(&b.exchange));

        ReconciliationReport {
            generated_at: Utc::now(),
            total_trades: guard.len(),
            unique_exchanges: exchange_reports.len(),
            exchange_reports,
        }
    }
}
