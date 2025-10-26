use crate::trading_engine::types::*;
use std::collections::BTreeMap;

/// 无锁订单簿实现
/// 
/// 使用 BTreeMap 自动排序：
/// - 买单按价格从高到低排序
/// - 卖单按价格从低到高排序
pub struct OrderBook {
    bids: BTreeMap<Price, Vec<Order>>,
    asks: BTreeMap<Price, Vec<Order>>,
    trades: Vec<Trade>,
    stats: MarketStats,
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            trades: Vec::with_capacity(10000),
            stats: MarketStats::new(),
        }
    }

    /// 核心匹配算法（微秒级延迟）
    #[inline]
    pub fn match_order(&mut self, mut order: Order) -> Vec<Trade> {
        let mut matched_trades = Vec::new();

        match order.side {
            Side::Buy => {
                self.match_buy_order(&mut order, &mut matched_trades);
            }
            Side::Sell => {
                self.match_sell_order(&mut order, &mut matched_trades);
            }
        }

        // 未成交部分加入订单簿
        if !order.is_fully_filled() {
            self.add_to_book(order);
        }

        self.trades.extend(matched_trades.iter().cloned());
        self.update_stats();

        matched_trades
    }

    #[inline]
    fn match_buy_order(&mut self, buy_order: &mut Order, trades: &mut Vec<Trade>) {
        // 从最优卖单开始匹配
        while !buy_order.is_fully_filled() && !self.asks.is_empty() {
            let (&ask_price, _) = self.asks.iter().next().unwrap();

            if buy_order.price >= ask_price {
                self.execute_match(buy_order, ask_price, Side::Buy, trades);
            } else {
                break;
            }
        }
    }

    #[inline]
    fn match_sell_order(&mut self, sell_order: &mut Order, trades: &mut Vec<Trade>) {
        // 从最优买单开始匹配
        while !sell_order.is_fully_filled() && !self.bids.is_empty() {
            let (&bid_price, _) = self.bids.iter().next_back().unwrap();

            if sell_order.price <= bid_price {
                self.execute_match(sell_order, bid_price, Side::Sell, trades);
            } else {
                break;
            }
        }
    }

    #[inline]
    fn execute_match(
        &mut self,
        incoming: &mut Order,
        maker_price: Price,
        incoming_side: Side,
        trades: &mut Vec<Trade>,
    ) {
        let opposite_side = if incoming_side == Side::Buy { Side::Sell } else { Side::Buy };
        let book = if opposite_side == Side::Sell { &mut self.asks } else { &mut self.bids };

        if let Some((_, orders)) = book.iter_mut().next() {
            if let Some(maker) = orders.first_mut() {
                let qty = incoming.remaining().min(maker.remaining());

                incoming.fill(qty);
                maker.fill(qty);

                let trade = Trade::new(
                    if incoming_side == Side::Buy { incoming.id } else { maker.id },
                    if incoming_side == Side::Sell { incoming.id } else { maker.id },
                    maker_price,
                    qty,
                );

                trades.push(trade);
                self.stats.last_price = maker_price;

                // 清理完全成交的订单
                if maker.is_fully_filled() {
                    if let Some((_, orders)) = book.iter_mut().next() {
                        orders.remove(0);
                        if orders.is_empty() {
                            book.remove(&maker_price);
                        }
                    }
                }
            }
        }
    }

    #[inline]
    fn add_to_book(&mut self, order: Order) {
        match order.side {
            Side::Buy => {
                self.bids
                    .entry(order.price)
                    .or_insert_with(Vec::new)
                    .push(order);
            }
            Side::Sell => {
                self.asks
                    .entry(order.price)
                    .or_insert_with(Vec::new)
                    .push(order);
            }
        }
    }

    fn update_stats(&mut self) {
        self.stats.best_bid = self.bids.iter().next_back().map(|(&price, _)| price);
        self.stats.best_ask = self.asks.iter().next().map(|(&price, _)| price);

        self.stats.bid_volume = self.bids.iter().flat_map(|(_, orders)| orders).map(|o| o.remaining()).sum();
        self.stats.ask_volume = self.asks.iter().flat_map(|(_, orders)| orders).map(|o| o.remaining()).sum();
    }

    pub fn stats(&self) -> &MarketStats {
        &self.stats
    }

    pub fn trades(&self) -> &[Trade] {
        &self.trades
    }

    pub fn trade_count(&self) -> usize {
        self.trades.len()
    }

    pub fn bid_count(&self) -> usize {
        self.bids.iter().map(|(_, orders)| orders.len()).sum()
    }

    pub fn ask_count(&self) -> usize {
        self.asks.iter().map(|(_, orders)| orders.len()).sum()
    }
}

impl Default for OrderBook {
    fn default() -> Self {
        Self::new()
    }
}
