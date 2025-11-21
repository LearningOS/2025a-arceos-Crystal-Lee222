use core::hash::{Hash, Hasher};
use core::fmt;
use core::iter::Iterator;  // 导入 Iterator trait

// 1. 先定义 Iter 结构体（在 impl 块外面！）
pub struct Iter<'a, K, V> {
    entries: &'a [Option<(K, V)>; CAPACITY],
    index: usize,
}

// 2. 定义 HashMap 结构体（和 Iter 同级）
const CAPACITY: usize = 16;
pub struct HashMap<K, V> {
    entries: [Option<(K, V)>; CAPACITY],
}

// 3. 实现 HashMap 的默认构造函数
impl<K, V> Default for HashMap<K, V> {
    fn default() -> Self {
        Self {
            entries: [
                None, None, None, None,
                None, None, None, None,
                None, None, None, None,
                None, None, None, None,
            ],
        }
    }
}

// 4. 实现 HashMap 的核心方法（包含 iter()）
impl<K, V> HashMap<K, V>
where
    K: Hash + Eq,
{
    pub fn new() -> Self {
        Self::default()
    }

    fn hash_key(&self, key: &K) -> usize {
        let mut hasher = SimpleHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % CAPACITY
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let index = self.hash_key(&key);
        self.entries[index].replace((key, value)).map(|(_, v)| v)
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let index = self.hash_key(key);
        self.entries[index].as_ref().and_then(|(k, v)| {
            if k == key { Some(v) } else { None }
        })
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    // iter() 方法返回上面定义的 Iter 结构体
    pub fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            entries: &self.entries,
            index: 0,
        }
    }
}

// 5. 实现 Iter 的 Iterator trait（在 impl 块外面！）
impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < CAPACITY {
            let entry = &self.entries[self.index];
            self.index += 1;
            if let Some((k, v)) = entry {
                return Some((k, v));
            }
        }
        None
    }
}

// 6. 简单哈希器（和其他结构体同级）
struct SimpleHasher(u64);

impl SimpleHasher {
    fn new() -> Self {
        SimpleHasher(0)
    }
}

impl Hasher for SimpleHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(byte as u64);
        }
    }
}

// 7. 实现 Debug trait（可选）
impl<K, V> fmt::Debug for HashMap<K, V>
where
    K: fmt::Debug,
    V: fmt::Debug,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut map = f.debug_map();
        for entry in self.entries.iter().flatten() {
            map.entry(&entry.0, &entry.1);
        }
        map.finish()
    }
}