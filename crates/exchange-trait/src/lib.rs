//! Exchange abstraction layer for the UrsaHQ trading engine.
//!
//! Defines the `Exchange` trait and shared types. Every exchange backend
//! (BYDFI, PrimeXBT, MT5 bridge) implements this trait so the trading
//! engine can operate generically across platforms.

use rust_decimal::Decimal;

// ── Market Data ────────────────────────────────────────────

/// Per-symbol contract information (pip value, precision).
#[derive(Debug, Clone)]
pub struct ExchangeInfo {
    /// Exchange symbol (e.g., "BTC-USDT", "EURUSD").
    pub symbol: String,
    /// Contract factor: how many units of the base asset per contract.
    /// Used directly as pip_value (1 contract × factor = notional per unit).
    pub contract_factor: Decimal,
    /// Number of decimals allowed in price display (for rounding).
    pub price_precision: u32,
    /// Price movement per pip (1.0 for crypto, 0.0001 for FX majors, 0.01 for CFDs).
    pub pip_size: Decimal,
}

// ── Orders ─────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderSide {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderType {
    Limit,
    Market,
}

impl OrderType {
    pub fn as_str(&self) -> &'static str {
        match self {
            OrderType::Limit => "LIMIT",
            OrderType::Market => "MARKET",
        }
    }
}

/// A normalized order request the engine emits.
#[derive(Debug, Clone)]
pub struct OrderRequest {
    /// Exchange symbol (e.g., "BTC-USDT").
    pub symbol: String,
    /// Buy or sell.
    pub side: OrderSide,
    /// Limit or market.
    pub order_type: OrderType,
    /// Quantity in contracts/lots.
    pub quantity: Decimal,
    /// Required for LIMIT orders, None for MARKET.
    pub price: Option<Decimal>,
    /// If true, this order MUST reduce an existing position.
    pub reduce_only: bool,
    /// Exchange-assigned magic number for order identification.
    /// Used to tag orders so the engine can identify its own positions.
    /// When None, the exchange backend assigns a default.
    pub magic: Option<i64>,
    /// Take-profit price in quote currency. None = no TP set.
    pub take_profit: Option<Decimal>,
    /// Stop-loss price in quote currency. None = no SL set.
    pub stop_loss: Option<Decimal>,
}

/// Normalized order response after submission.
#[derive(Debug, Clone)]
pub struct OrderResponse {
    /// Exchange-assigned order ID, if available.
    pub order_id: Option<i64>,
    /// Order status string (e.g., "FILLED", "NEW", "CANCELLED").
    pub status: String,
}

// ── Price Feed ─────────────────────────────────────────────

/// Events received from the exchange's real-time price stream.
#[derive(Debug, Clone)]
pub enum PriceEvent {
    /// A price tick with both last trade price and mark price.
    Tick {
        symbol: String,
        /// Last trade price (mid).
        price: Decimal,
        /// Mark price (used for grid placement and PnL).
        mark_price: Decimal,
        /// Best bid (for spread calculation).
        bid: Decimal,
        /// Best ask (for spread calculation).
        ask: Decimal,
    },
    /// Fallback tick from REST polling (price only, no mark price).
    PollTick { symbol: String, price: Decimal },
}

// ── Position / Order data ───────────────────────────────────

/// A single position returned from the exchange, with magic number.
#[derive(Debug, Clone)]
pub struct PositionInfo {
    pub side: OrderSide,
    pub quantity: Decimal,
    pub entry_price: Decimal,
    pub stop_loss: Option<Decimal>,
    pub take_profit: Option<Decimal>,
    pub magic: i64,
}

/// A pending limit order on the exchange.
#[derive(Debug, Clone)]
pub struct PendingOrderInfo {
    pub ticket: u64,
    pub side: OrderSide,
    pub order_type: OrderType,
    pub price: Decimal,
    pub quantity: Decimal,
    pub magic: i64,
}

// ── Exchange Trait ─────────────────────────────────────────

use anyhow::Result;
use async_trait::async_trait;
use futures_core::Stream;

/// The interface every exchange backend must implement.
///
/// The trading engine calls these methods to interact with any exchange
/// (BYDFI, PrimeXBT, MT5 bridge, etc.). Each implementation maps these
/// generic calls to platform-specific REST/WS protocols.
///
/// # Type Parameters
/// - `PriceStream`: The stream type returned by `subscribe_prices()`.
///   Must implement `Stream<Item = PriceEvent> + Send + Unpin`.
#[async_trait]
pub trait Exchange: Clone + Send + Sync + 'static {
    /// The stream type for real-time price updates.
    type PriceStream: Stream<Item = PriceEvent> + Send + Unpin + 'static;

    /// Fetch trading pair contracts (for pip values and precisions).
    async fn exchange_info(&self) -> Result<Vec<ExchangeInfo>>;

    /// Fetch current mark price for a symbol.
    async fn mark_price(&self, symbol: &str) -> Result<Decimal>;

    /// Fetch latest trade price (used as REST polling fallback when
    /// the WebSocket stream is unavailable).
    async fn ticker_price(&self, symbol: &str) -> Result<Decimal>;

    /// Fetch available balance for a specific asset (e.g., "USDT").
    /// Returns the available (not total) balance.
    async fn balance(&self, asset: &str) -> Result<Decimal>;

    /// Set leverage for a symbol before opening positions.
    async fn set_leverage(&self, symbol: &str, leverage: u32) -> Result<()>;

    /// Place an order. Returns the exchange's response.
    async fn place_order(&self, order: &OrderRequest) -> Result<OrderResponse>;

    /// Cancel ALL open orders for a symbol (both positions and pending limits).
    /// Empty symbol = cancel all orders across all pairs.
    async fn cancel_all(&self, symbol: &str) -> Result<()>;

    /// Cancel only pending limit orders (buylimit/selllimit) for a symbol.
    /// Leaves active market positions untouched.
    async fn cancel_pending_limits(&self, symbol: &str) -> Result<()>;

    /// Subscribe to real-time price updates for the given symbols.
    ///
    /// Returns a `Stream` that yields `PriceEvent::Tick` values as prices
    /// change. The implementation is responsible for connection management
    /// (including reconnection on disconnect).
    ///
    /// The returned stream should be cancellable via `Drop` (i.e., the
    /// background WS task should exit when the receiver is dropped).
    async fn subscribe_prices(&self, symbols: &[String]) -> Result<Self::PriceStream>;

    /// Fetch current open positions for a symbol.
    /// Returns (longs, shorts) where each is (lot_size, entry_price).
    /// Only returns positions tagged with the given magic (if supported).
    /// Backends that don't support this return empty vectors.
    async fn positions(
        &self,
        symbol: &str,
        magic: Option<i64>,
    ) -> Result<(Vec<(Decimal, Decimal)>, Vec<(Decimal, Decimal)>)>;

    /// Fetch ALL positions for a symbol with full metadata (magic, SL, TP).
    /// Used for batch per-tick reconcile — one call per symbol,
    /// filter by magic on the engine side.
    async fn positions_for_symbol(&self, symbol: &str) -> Result<Vec<PositionInfo>> {
        // Default: derive from positions() — returns qty/entry only, no SL/TP/magic
        let (longs, shorts) = self.positions(symbol, None).await?;
        let mut out = Vec::new();
        for (qty, price) in longs {
            out.push(PositionInfo {
                side: OrderSide::Buy,
                quantity: qty,
                entry_price: price,
                stop_loss: None,
                take_profit: None,
                magic: 0,
            });
        }
        for (qty, price) in shorts {
            out.push(PositionInfo {
                side: OrderSide::Sell,
                quantity: qty,
                entry_price: price,
                stop_loss: None,
                take_profit: None,
                magic: 0,
            });
        }
        Ok(out)
    }

    /// Fetch ALL positions across ALL symbols with full metadata.
    /// Used for full periodic audit — cross-references every MT5 position
    /// against every config's magic number.
    async fn all_positions(&self) -> Result<Vec<(String, PositionInfo)>> {
        // Default: empty — backends that don't support cross-symbol audit return nothing
        Ok(Vec::new())
    }

    /// Fetch pending limit orders for a symbol.
    /// Used for order verification — confirms the engine's limit orders
    /// actually landed on the exchange.
    async fn pending_orders(&self, symbol: &str) -> Result<Vec<PendingOrderInfo>> {
        // Default: empty — backends that don't support pending order queries return nothing
        let _ = symbol;
        Ok(Vec::new())
    }

    /// Fetch historical M1 bar close prices for SMA/VWAP warmup.
    /// Returns the last `n` 1-minute candle close prices, oldest first.
    /// Empty vec if historical data is unavailable (fallback to gradual warmup).
    async fn historical_m1_closes(&self, symbol: &str, n: usize) -> Result<Vec<f64>> {
        // Default: empty — fallback to gradual warmup
        let _ = (symbol, n);
        Ok(Vec::new())
    }

    /// Get the exchange account number (used for magic number generation).
    /// Returns 0 if unknown or unsupported by the backend.
    async fn account_number(&self) -> Result<u64> {
        Ok(0)
    }
}
