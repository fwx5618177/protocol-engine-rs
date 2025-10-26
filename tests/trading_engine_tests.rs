use protocol_rust::trading_engine::{SkipList, OrderBook, LockFreeQueue};
use protocol_rust::trading_engine::types::*;

// ============ SkipList Tests ============

#[test]
fn test_skiplist_insert_search() {
    let mut list: SkipList<i32, String> = SkipList::new();

    list.insert(5, "five".to_string());
    list.insert(3, "three".to_string());
    list.insert(7, "seven".to_string());

    assert_eq!(list.search(&3), Some("three".to_string()));
    assert_eq!(list.search(&5), Some("five".to_string()));
    assert_eq!(list.search(&7), Some("seven".to_string()));
    assert_eq!(list.search(&10), None);
    assert_eq!(list.len(), 3);
}

#[test]
fn test_skiplist_remove() {
    let mut list: SkipList<i32, String> = SkipList::new();

    list.insert(5, "five".to_string());
    list.insert(3, "three".to_string());
    list.insert(7, "seven".to_string());

    assert_eq!(list.remove(&3), Some("three".to_string()));
    assert_eq!(list.search(&3), None);
    assert_eq!(list.len(), 2);

    assert_eq!(list.remove(&10), None);
    assert_eq!(list.len(), 2);
}

#[test]
fn test_skiplist_update() {
    let mut list: SkipList<i32, String> = SkipList::new();

    list.insert(5, "five".to_string());
    let old = list.insert(5, "FIVE".to_string());

    assert_eq!(old, Some("five".to_string()));
    assert_eq!(list.search(&5), Some("FIVE".to_string()));
    assert_eq!(list.len(), 1);
}

#[test]
fn test_skiplist_range_query() {
    let mut list: SkipList<i32, String> = SkipList::new();

    for i in 1..=10 {
        list.insert(i, format!("value_{}", i));
    }

    let result = list.range_query(&3, &7);
    assert_eq!(result.len(), 5);
    assert_eq!(result[0].0, 3);
    assert_eq!(result[4].0, 7);
}

#[test]
fn test_skiplist_iter() {
    let mut list: SkipList<i32, String> = SkipList::new();

    let values = vec![5, 3, 7, 1, 9, 2, 8];
    for val in &values {
        list.insert(*val, format!("value_{}", val));
    }

    let items = list.iter();
    assert_eq!(items.len(), 7);

    // 验证有序性
    for i in 0..items.len() - 1 {
        assert!(items[i].0 < items[i + 1].0);
    }
}

#[test]
fn test_skiplist_empty() {
    let list: SkipList<i32, String> = SkipList::new();

    assert!(list.is_empty());
    assert_eq!(list.len(), 0);
    assert_eq!(list.search(&1), None);
}

#[test]
fn test_skiplist_stress() {
    let mut list: SkipList<i32, i32> = SkipList::new();

    // 插入大量元素
    for i in 0..1000 {
        list.insert(i, i * 2);
    }

    assert_eq!(list.len(), 1000);

    // 验证查询
    for i in 0..1000 {
        assert_eq!(list.search(&i), Some(i * 2));
    }

    // 删除部分元素
    for i in (0..1000).step_by(2) {
        list.remove(&i);
    }

    assert_eq!(list.len(), 500);

    // 验证剩余元素
    for i in 0..1000 {
        if i % 2 == 0 {
            assert_eq!(list.search(&i), None);
        } else {
            assert_eq!(list.search(&i), Some(i * 2));
        }
    }
}

// ============ OrderBook Tests ============

#[test]
fn test_match_buy_sell() {
    let mut book = OrderBook::new();

    let sell = Order::new(1, Side::Sell, 100, 50, OrderType::Limit);
    let _ = book.match_order(sell);

    let buy = Order::new(2, Side::Buy, 100, 50, OrderType::Limit);
    let trades = book.match_order(buy);

    assert_eq!(trades.len(), 1);
    assert_eq!(trades[0].quantity, 50);
    assert_eq!(trades[0].price, 100);
}

#[test]
fn test_partial_fill() {
    let mut book = OrderBook::new();

    let sell = Order::new(1, Side::Sell, 100, 100, OrderType::Limit);
    let _ = book.match_order(sell);

    let buy = Order::new(2, Side::Buy, 100, 50, OrderType::Limit);
    let trades = book.match_order(buy);

    assert_eq!(trades.len(), 1);
    assert_eq!(book.ask_count(), 1);
}

// ============ LockFreeQueue Tests ============

#[test]
fn test_enqueue_dequeue() {
    let mut queue = LockFreeQueue::new(10);

    assert!(queue.enqueue(1).is_ok());
    assert!(queue.enqueue(2).is_ok());
    assert!(queue.enqueue(3).is_ok());

    assert_eq!(queue.dequeue(), Some(1));
    assert_eq!(queue.dequeue(), Some(2));
    assert_eq!(queue.dequeue(), Some(3));
    assert_eq!(queue.dequeue(), None);
}

#[test]
fn test_queue_full() {
    let mut queue = LockFreeQueue::new(3);

    assert!(queue.enqueue(1).is_ok());
    assert!(queue.enqueue(2).is_ok());
    assert!(queue.enqueue(3).is_err()); // 应该满了
}

#[test]
fn test_len() {
    let mut queue = LockFreeQueue::new(10);

    queue.enqueue(1).unwrap();
    queue.enqueue(2).unwrap();
    assert_eq!(queue.len(), 2);

    queue.dequeue();
    assert_eq!(queue.len(), 1);
}
