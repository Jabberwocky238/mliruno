//! id 等短键的散列表：键不来自外部输入，不需要抗碰撞，用乘法散列（同 rustc 的 FxHasher）代替 SipHash。

use core::hash::{BuildHasherDefault, Hasher};
use std::collections::{HashMap, HashSet};

/// 乘法散列：每次写入与旋转后的状态异或，再乘一个奇常数
#[derive(Debug, Default, Clone, Copy)]
pub struct IdHasher(u64);

impl Hasher for IdHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        // 每 8 字节按小端取一个字，不足 8 字节的尾巴补零（逐字节拼，不调 memcpy：op 名这类短串的查表都走这里）
        let mut words = bytes.chunks_exact(8);
        for w in &mut words {
            self.write_u64(u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]));
        }
        let tail = words.remainder();
        if !tail.is_empty() {
            let word = tail.iter().rev().fold(0u64, |acc, &b| acc << 8 | u64::from(b));
            self.write_u64(word);
        }
    }

    #[inline]
    fn write_u8(&mut self, n: u8) {
        self.write_u64(u64::from(n));
    }

    #[inline]
    fn write_u32(&mut self, n: u32) {
        self.write_u64(u64::from(n));
    }

    #[inline]
    fn write_u64(&mut self, n: u64) {
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

/// 键为 id（或其它短键）的散列表
pub type IdMap<K, V> = HashMap<K, V, BuildHasherDefault<IdHasher>>;

/// 元素为 id（或其它短键）的散列集合
pub type IdSet<K> = HashSet<K, BuildHasherDefault<IdHasher>>;
