use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug)]
pub struct Telemetry {
    ingested_trades: AtomicU64,
    rejected_trades: AtomicU64,
    reconciliation_runs: AtomicU64,
    ingest_attempts: AtomicU64,
}

#[derive(Debug, Clone)]
pub struct TelemetrySnapshot {
    pub ingested_trades: u64,
    pub rejected_trades: u64,
    pub reconciliation_runs: u64,
    pub ingest_attempts: u64,
}

impl Telemetry {
    pub fn new() -> Self {
        Self {
            ingested_trades: AtomicU64::new(0),
            rejected_trades: AtomicU64::new(0),
            reconciliation_runs: AtomicU64::new(0),
            ingest_attempts: AtomicU64::new(0),
        }
    }

    pub fn record_ingest_attempt(&self) {
        self.ingest_attempts.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_ingested_trade(&self) {
        self.ingested_trades.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_rejected_trade(&self) {
        self.rejected_trades.fetch_add(1, Ordering::Relaxed);
    }

    pub fn record_reconciliation(&self) {
        self.reconciliation_runs.fetch_add(1, Ordering::Relaxed);
    }

    pub fn snapshot(&self) -> TelemetrySnapshot {
        TelemetrySnapshot {
            ingested_trades: self.ingested_trades.load(Ordering::Relaxed),
            rejected_trades: self.rejected_trades.load(Ordering::Relaxed),
            reconciliation_runs: self.reconciliation_runs.load(Ordering::Relaxed),
            ingest_attempts: self.ingest_attempts.load(Ordering::Relaxed),
        }
    }
}
