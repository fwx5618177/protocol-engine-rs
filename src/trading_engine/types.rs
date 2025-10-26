/// 价格（以最小单位表示）
pub type Price = u64;

/// 数量
pub type Quantity = u64;

/// 订单 ID
pub type OrderId = u64;

/// 交易 ID
pub type TradeId = u64;

/// 订单方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Buy = 1,
    Sell = 2,
}

/// 订单类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderType {
    Market,
    Limit,
    IcebergLimit,
}

/// 订单时间条件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeInForce {
    GTC, // Good Till Canceled
    IOC, // Immediate Or Cancel
    FOK, // Fill Or Kill
}

/// 订单（不包含 Instant，因为不需要序列化）
#[derive(Debug, Clone)]
pub struct Order {
    pub id: OrderId,
    pub side: Side,
    pub price: Price,
    pub quantity: Quantity,
    pub filled: Quantity,
    pub order_type: OrderType,
    pub time_in_force: TimeInForce,
}

impl Order {
    pub fn new(
        id: OrderId,
        side: Side,
        price: Price,
        quantity: Quantity,
        order_type: OrderType,
    ) -> Self {
        Self {
            id,
            side,
            price,
            quantity,
            filled: 0,
            order_type,
            time_in_force: TimeInForce::GTC,
        }
    }

    pub fn remaining(&self) -> Quantity {
        self.quantity.saturating_sub(self.filled)
    }

    pub fn is_fully_filled(&self) -> bool {
        self.filled >= self.quantity
    }

    pub fn fill(&mut self, qty: Quantity) {
        self.filled = self.filled.saturating_add(qty).min(self.quantity);
    }
}

/// 成交信息
#[derive(Debug, Clone)]
pub struct Trade {
    pub id: TradeId,
    pub buy_order_id: OrderId,
    pub sell_order_id: OrderId,
    pub price: Price,
    pub quantity: Quantity,
}

impl Trade {
    pub fn new(
        buy_order_id: OrderId,
        sell_order_id: OrderId,
        price: Price,
        quantity: Quantity,
    ) -> Self {
        static TRADE_ID_COUNTER: std::sync::atomic::AtomicU64 =
            std::sync::atomic::AtomicU64::new(1);

        Self {
            id: TRADE_ID_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            buy_order_id,
            sell_order_id,
            price,
            quantity,
        }
    }
}

/// 市场统计信息
#[derive(Debug, Clone)]
pub struct MarketStats {
    pub last_price: Price,
    pub best_bid: Option<Price>,
    pub best_ask: Option<Price>,
    pub bid_volume: Quantity,
    pub ask_volume: Quantity,
}

impl MarketStats {
    pub fn new() -> Self {
        Self {
            last_price: 0,
            best_bid: None,
            best_ask: None,
            bid_volume: 0,
            ask_volume: 0,
        }
    }
}

impl Default for MarketStats {
    fn default() -> Self {
        Self::new()
    }
}
