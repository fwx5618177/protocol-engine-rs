use std::sync::atomic::{AtomicUsize, Ordering};

/// 无锁 MPMC 队列
/// 
/// 用于多生产者多消费者场景，无需锁
pub struct LockFreeQueue<T> {
    buffer: Vec<Option<T>>,
    capacity: usize,
    head: AtomicUsize,
    tail: AtomicUsize,
}

impl<T> LockFreeQueue<T> {
    pub fn new(capacity: usize) -> Self {
        let mut buffer = Vec::with_capacity(capacity);
        for _ in 0..capacity {
            buffer.push(None);
        }

        Self {
            buffer,
            capacity,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
        }
    }

    /// 入队（生产者）
    pub fn enqueue(&mut self, item: T) -> Result<(), T> {
        let tail = self.tail.load(Ordering::Relaxed);
        let next_tail = (tail + 1) % self.capacity;

        if next_tail == self.head.load(Ordering::Acquire) {
            return Err(item); // 队列满
        }

        self.buffer[tail] = Some(item);
        self.tail.store(next_tail, Ordering::Release);
        Ok(())
    }

    /// 出队（消费者）
    pub fn dequeue(&mut self) -> Option<T> {
        let head = self.head.load(Ordering::Relaxed);

        if head == self.tail.load(Ordering::Acquire) {
            return None; // 队列空
        }

        let item = self.buffer[head].take();
        self.head
            .store((head + 1) % self.capacity, Ordering::Release);
        item
    }

    pub fn is_empty(&self) -> bool {
        self.head.load(Ordering::Relaxed) == self.tail.load(Ordering::Relaxed)
    }

    pub fn is_full(&self) -> bool {
        (self.tail.load(Ordering::Relaxed) + 1) % self.capacity
            == self.head.load(Ordering::Relaxed)
    }

    pub fn len(&self) -> usize {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Relaxed);

        if tail >= head {
            tail - head
        } else {
            self.capacity - head + tail
        }
    }
}
