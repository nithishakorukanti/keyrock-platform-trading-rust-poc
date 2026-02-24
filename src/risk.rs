use crate::domain::NewTradeRequest;
use thiserror::Error;

#[derive(Debug, Error, PartialEq)]
pub enum RiskError {
    #[error("price must be > 0")]
    NonPositivePrice,
    #[error("quantity must be > 0")]
    NonPositiveQuantity,
    #[error("symbol must follow BASE-QUOTE format")]
    InvalidSymbol,
    #[error("notional exceeds per-trade limit ({0})")]
    NotionalTooLarge(f64),
    #[error("exchange is not allow-listed")]
    ExchangeNotAllowed,
}

#[derive(Debug, Clone)]
pub struct RiskEngine {
    max_notional: f64,
    allowed_exchanges: Vec<&'static str>,
}

impl Default for RiskEngine {
    fn default() -> Self {
        Self {
            max_notional: 2_500_000.0,
            allowed_exchanges: vec!["binance", "coinbase", "kraken", "okx", "bybit"],
        }
    }
}

impl RiskEngine {
    pub fn validate(&self, req: &NewTradeRequest) -> Result<(), RiskError> {
        if req.price <= 0.0 {
            return Err(RiskError::NonPositivePrice);
        }

        if req.quantity <= 0.0 {
            return Err(RiskError::NonPositiveQuantity);
        }

        if !req.symbol.contains('-') {
            return Err(RiskError::InvalidSymbol);
        }

        let exchange = req.exchange.trim().to_lowercase();
        if !self
            .allowed_exchanges
            .iter()
            .any(|allowed| *allowed == exchange)
        {
            return Err(RiskError::ExchangeNotAllowed);
        }

        let notional = req.price * req.quantity;
        if notional > self.max_notional {
            return Err(RiskError::NotionalTooLarge(self.max_notional));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Side;

    fn sample_trade() -> NewTradeRequest {
        NewTradeRequest {
            exchange: "binance".to_string(),
            venue: "spot".to_string(),
            symbol: "ETH-USDT".to_string(),
            side: Side::Buy,
            price: 2100.0,
            quantity: 1.5,
            trader: "algo-mm-01".to_string(),
            strategy: "maker".to_string(),
        }
    }

    #[test]
    fn should_accept_valid_trade() {
        let engine = RiskEngine::default();
        let trade = sample_trade();

        assert_eq!(engine.validate(&trade), Ok(()));
    }

    #[test]
    fn should_reject_large_notional() {
        let engine = RiskEngine::default();
        let mut trade = sample_trade();
        trade.price = 100_000.0;
        trade.quantity = 100.0;

        let result = engine.validate(&trade);
        assert!(matches!(result, Err(RiskError::NotionalTooLarge(_))));
    }
}
