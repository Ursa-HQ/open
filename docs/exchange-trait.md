# exchange-trait

Exchange abstraction protocol — trait definitions for order management, price feeds, and position tracking.

## Purpose

Provides a **unified interface** across cryptocurrency and forex exchanges. Write trading logic once and run it against any exchange by implementing these traits.

## Core traits

### `Exchange`

Top-level exchange handle. Provides market metadata and connection lifecycle:

```rust
pub trait Exchange: Send + Sync {
    fn name(&self) -> &str;
    fn market_info(&self, symbol: &str) -> Result<MarketInfo>;
    fn time(&self) -> Result<DateTime<Utc>>;
}
```

### `OrderManager`

Place, cancel, and track orders:

```rust
#[async_trait]
pub trait OrderManager: Send + Sync {
    async fn place_order(&self, order: OrderSpec) -> Result<OrderId>;
    async fn cancel_order(&self, id: OrderId) -> Result<()>;
    async fn get_order(&self, id: OrderId) -> Result<OrderStatus>;
    async fn open_orders(&self) -> Result<Vec<OrderStatus>>;
}
```

### `PriceFeed`

Subscribe to real-time price data:

```rust
#[async_trait]
pub trait PriceFeed: Send + Sync {
    async fn ticker(&self, symbol: &str) -> Result<Ticker>;
    async fn order_book(&self, symbol: &str, depth: u32) -> Result<OrderBook>;
    async fn subscribe_ticks(&self, symbols: &[&str]) -> Result<PriceStream>;
}
```

### `PositionTracker`

Track open positions and P&L:

```rust
pub trait PositionTracker: Send + Sync {
    fn positions(&self) -> Result<Vec<Position>>;
    fn position(&self, symbol: &str) -> Result<Option<Position>>;
    fn unrealized_pnl(&self) -> Result<Decimal>;
}
```

## Data types

| Type | Description |
|------|-------------|
| `OrderSpec` | New order parameters (side, price, qty, type, etc.) |
| `OrderId` | Exchange-specific order identifier (String newtype) |
| `OrderStatus` | Full order state (id, side, price, filled_qty, status) |
| `Ticker` | Current price snapshot (bid, ask, last, volume, timestamp) |
| `OrderBook` | Level 2 order book (bids, asks sorted by price) |
| `Position` | Open position (symbol, qty, entry_price, current_pnl) |
| `PriceStream` | Channel receiver for streaming tick updates |

## Companion type

```rust
pub enum Side { Buy, Sell }
pub enum OrderType { Market, Limit, Stop, StopLimit }
pub enum OrderState { New, PartiallyFilled, Filled, Canceled, Rejected }
```

## Implementations

See the [ursahq-trading](https://github.com/UrsaHQ/ursahq-trading) repo for exchange implementations (private — contact UrsaHQ for access).

## Dependencies

- `async-trait` — async trait method support
- `rust_decimal` — precise decimal arithmetic for prices/quantities
- `tokio` — async runtime
- `futures-core` — Stream trait for price feeds
- `serde` / `serde_json` — serialization
