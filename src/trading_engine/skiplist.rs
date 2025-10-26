
use std::cmp::Ordering;
use std::ptr::NonNull;

const MAX_LEVEL: usize = 16;
const PROBABILITY: f64 = 0.5;

/// 跳表节点
struct Node<K, V> {
    key: Option<K>,  // head 哨兵节点的 key 为 None
    value: Option<V>,
    level: usize,
    forward: Vec<Option<NonNull<Node<K, V>>>>,
}

impl<K, V> Node<K, V> {
    /// 创建数据节点
    fn new(key: K, value: V, level: usize) -> Self {
        Self {
            key: Some(key),
            value: Some(value),
            level,
            forward: vec![None; level + 1],
        }
    }

    /// 创建哨兵（head）节点
    fn sentinel(max_level: usize) -> Self {
        Self {
            key: None,
            value: None,
            level: max_level,
            forward: vec![None; max_level + 1],
        }
    }

    /// 安全获取指定层级的前向指针
    unsafe fn get_forward(&self, level: usize) -> Option<NonNull<Node<K, V>>> {
        *self.forward.get_unchecked(level)
    }

    /// 安全设置指定层级的前向指针
    unsafe fn set_forward(&mut self, level: usize, next: Option<NonNull<Node<K, V>>>) {
        *self.forward.get_unchecked_mut(level) = next;
    }
}

/// 企业级成熟跳表实现
/// 
/// 特性：
/// - 概率化层级分配（几何分布）
/// - O(log n) 查询、插入、删除时间复杂度
/// - 支持范围查询
/// - 内存高效的链表结构
pub struct SkipList<K: Ord + Clone, V: Clone> {
    head: Option<NonNull<Node<K, V>>>,
    level: usize,
    len: usize,
}

impl<K: Ord + Clone, V: Clone> SkipList<K, V> {
    /// 创建新的跳表
    pub fn new() -> Self {
        unsafe {
            let head_node = Box::into_raw(Box::new(Node::sentinel(MAX_LEVEL - 1)));
            Self {
                head: NonNull::new(head_node),
                level: 0,
                len: 0,
            }
        }
    }

    /// 获取跳表大小
    pub fn len(&self) -> usize {
        self.len
    }

    /// 判断跳表是否为空
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 随机生成层级（几何分布）
    fn random_level() -> usize {
        let mut level = 0;
        while rand::random::<f64>() < PROBABILITY && level < MAX_LEVEL - 1 {
            level += 1;
        }
        level
    }

    /// 查找键对应的值
    pub fn search(&self, key: &K) -> Option<V> {
        unsafe {
            let head = self.head?;
            let mut current = head;
            let mut level = self.level;

            loop {
                match (*current.as_ptr()).get_forward(level) {
                    Some(next) => {
                        let next_ptr = next.as_ptr();
                        if let Some(ref k) = (*next_ptr).key {
                            match k.cmp(key) {
                                Ordering::Less => current = next,
                                Ordering::Equal => return (*next_ptr).value.clone(),
                                Ordering::Greater => {
                                    if level == 0 {
                                        return None;
                                    }
                                    level -= 1;
                                }
                            }
                        }
                    }
                    None => {
                        if level == 0 {
                            return None;
                        }
                        level -= 1;
                    }
                }
            }
        }
    }

    /// 插入键值对，返回旧值（如果存在）
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let new_level = Self::random_level();

        unsafe {
            let head = self.head.unwrap();

            // 更新层级
            if new_level > self.level {
                self.level = new_level;
            }

            // 查找插入位置的前驱节点
            let mut update: Vec<Option<NonNull<Node<K, V>>>> = vec![None; MAX_LEVEL];
            let mut current = head;
            let mut level = self.level;

            loop {
                match (*current.as_ptr()).get_forward(level) {
                    Some(next) => {
                        let next_ptr = next.as_ptr();
                        if let Some(ref next_key) = (*next_ptr).key {
                            match next_key.cmp(&key) {
                                Ordering::Less => current = next,
                                Ordering::Equal => {
                                    // 键已存在，更新值
                                    let old_value = (*next_ptr).value.clone();
                                    (*next_ptr).value = Some(value);
                                    return old_value;
                                }
                                Ordering::Greater => {
                                    update[level] = Some(current);
                                    if level == 0 {
                                        break;
                                    }
                                    level -= 1;
                                }
                            }
                        } else {
                            update[level] = Some(current);
                            if level == 0 {
                                break;
                            }
                            level -= 1;
                        }
                    }
                    None => {
                        update[level] = Some(current);
                        if level == 0 {
                            break;
                        }
                        level -= 1;
                    }
                }
            }

            // 创建新节点
            let new_node = Box::into_raw(Box::new(Node::new(key, value, new_level)));
            let new_node_ptr = NonNull::new(new_node).unwrap();

            // 链接新节点
            for lvl in 0..=new_level {
                if let Some(prev) = update[lvl] {
                    let prev_ptr = prev.as_ptr();
                    let next_fwd = (*prev_ptr).get_forward(lvl);
                    (*new_node_ptr.as_ptr()).set_forward(lvl, next_fwd);
                    (*prev_ptr).set_forward(lvl, Some(new_node_ptr));
                }
            }

            self.len += 1;
            None
        }
    }

    /// 删除键对应的值
    pub fn remove(&mut self, key: &K) -> Option<V> {
        unsafe {
            let head = self.head?;
            let mut update: Vec<Option<NonNull<Node<K, V>>>> = vec![None; MAX_LEVEL];
            let mut current = head;
            let mut level = self.level;
            let mut found = false;

            loop {
                match (*current.as_ptr()).get_forward(level) {
                    Some(next) => {
                        let next_ptr = next.as_ptr();
                        if let Some(ref k) = (*next_ptr).key {
                            match k.cmp(key) {
                                Ordering::Less => current = next,
                                Ordering::Equal => {
                                    found = true;
                                    update[level] = Some(current);
                                    if level == 0 {
                                        break;
                                    }
                                    level -= 1;
                                }
                                Ordering::Greater => {
                                    update[level] = Some(current);
                                    if level == 0 {
                                        break;
                                    }
                                    level -= 1;
                                }
                            }
                        } else {
                            update[level] = Some(current);
                            if level == 0 {
                                break;
                            }
                            level -= 1;
                        }
                    }
                    None => {
                        update[level] = Some(current);
                        if level == 0 {
                            break;
                        }
                        level -= 1;
                    }
                }
            }

            if !found {
                return None;
            }

            // 查找被删除的节点
            if let Some(prev) = update[0] {
                let prev_ptr = prev.as_ptr();
                if let Some(to_delete) = (*prev_ptr).get_forward(0) {
                    let to_delete_ptr = to_delete.as_ptr();
                    if let Some(ref del_key) = (*to_delete_ptr).key {
                        if del_key == key {
                            // 断开链接
                            for lvl in 0..=(*to_delete_ptr).level {
                                if let Some(prev_node) = update[lvl] {
                                    let prev_node_ptr = prev_node.as_ptr();
                                    let next_fwd = (*to_delete_ptr).get_forward(lvl);
                                    (*prev_node_ptr).set_forward(lvl, next_fwd);
                                }
                            }

                            // 释放内存
                            let removed = Box::from_raw(to_delete_ptr);
                            self.len -= 1;
                            return removed.value;
                        }
                    }
                }
            }

            None
        }
    }

    /// 范围查询（返回在 [start, end] 范围内的值）
    pub fn range_query(&self, start: &K, end: &K) -> Vec<(K, V)> {
        let mut result = Vec::new();

        unsafe {
            if let Some(head) = self.head {
                let mut current = head;
                let mut level = self.level;

                // 跳到起始位置附近
                loop {
                    match (*current.as_ptr()).get_forward(level) {
                        Some(next) => {
                            let next_ptr = next.as_ptr();
                            if let Some(ref k) = (*next_ptr).key {
                                if k < start {
                                    current = next;
                                } else {
                                    if level == 0 {
                                        break;
                                    }
                                    level -= 1;
                                }
                            } else {
                                if level == 0 {
                                    break;
                                }
                                level -= 1;
                            }
                        }
                        None => {
                            if level == 0 {
                                break;
                            }
                            level -= 1;
                        }
                    }
                }

                // 收集范围内的元素
                let mut curr = (*current.as_ptr()).get_forward(0);
                while let Some(n) = curr {
                    let n_ptr = n.as_ptr();
                    if let Some(ref k) = (*n_ptr).key {
                        if k <= end {
                            if k >= start {
                                if let Some(ref v) = (*n_ptr).value {
                                    result.push((k.clone(), v.clone()));
                                }
                            }
                            curr = (*n_ptr).get_forward(0);
                        } else {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        }

        result
    }

    /// 获取所有条目（有序）
    pub fn iter(&self) -> Vec<(K, V)> {
        let mut result = Vec::new();

        unsafe {
            if let Some(head) = self.head {
                let mut current = (*head.as_ptr()).get_forward(0);
                while let Some(node) = current {
                    let node_ptr = node.as_ptr();
                    if let (Some(ref k), Some(ref v)) = (&(*node_ptr).key, &(*node_ptr).value) {
                        result.push((k.clone(), v.clone()));
                    }
                    current = (*node_ptr).get_forward(0);
                }
            }
        }

        result
    }
}

impl<K: Ord + Clone, V: Clone> Default for SkipList<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Clone, V: Clone> Drop for SkipList<K, V> {
    fn drop(&mut self) {
        unsafe {
            if let Some(head) = self.head {
                let mut current = Some(head);
                while let Some(node) = current {
                    let node_ptr = node.as_ptr();
                    current = (*node_ptr).get_forward(0);
                    let _ = Box::from_raw(node_ptr);
                }
            }
        }
    }
}
