//! id 等短键的散列表：键不来自外部输入，不需要抗碰撞，用乘法散列（同 rustc 的 FxHasher）代替 SipHash。

use core::hash::{BuildHasherDefault, Hasher};
use std::collections::{HashMap, HashSet};

/// 乘法散列：每次写入与旋转后的状态异或，再乘一个奇常数。
///
/// 乘法只把差别往高位送，而散列表按低位定位：收尾时把高半混下来（[`finish`](Hasher::finish)），否则只有末尾几个数字不同的
/// 名字（`v0`、`v1` ..）会挤在一起
#[derive(Debug, Default, Clone, Copy)]
pub struct IdHasher(u64);

impl IdHasher {
    const K: u64 = 0x51_7c_c1_b7_27_22_0a_95;
}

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
        self.0 = (self.0.rotate_left(5) ^ n).wrapping_mul(Self::K);
    }

    #[inline]
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }

    #[inline]
    fn finish(&self) -> u64 {
        let h = (self.0 ^ self.0 >> 32).wrapping_mul(Self::K);
        h ^ h >> 32
    }
}

/// 键为 id（或其它短键）的散列表
pub type IdMap<K, V> = HashMap<K, V, BuildHasherDefault<IdHasher>>;

/// 元素为 id（或其它短键）的散列集合
pub type IdSet<K> = HashSet<K, BuildHasherDefault<IdHasher>>;

#[cfg(test)]
mod tests {
    use alloc::format;
    use alloc::string::String;
    use core::hash::{BuildHasher, Hash};

    use super::*;

    /// 8192 个键按低 13 位分格，最挤的一格有几个；均匀时约 7 个
    fn fullest<K: Hash>(key: impl Fn(u64) -> K) -> usize {
        let mut cells = [0usize; 1 << 13];
        for i in 0..1 << 13 {
            cells[BuildHasherDefault::<IdHasher>::default().hash_one(key(i)) as usize % cells.len()] += 1;
        }
        cells.into_iter().max().unwrap_or(0)
    }

    /// 编号式的名字、只有高位不同的整数，低位都散得开
    #[test]
    fn low_bits_spread() {
        let name = |prefix: &'static str, width: usize| move |i: u64| -> String { format!("{prefix}{i:0width$}") };
        assert!(fullest(name("v", 0)) <= 12);
        assert!(fullest(name("sym_", 5)) <= 12);
        assert!(fullest(name("func_name_", 6)) <= 12);
        assert!(fullest(|i| i) <= 12);
        assert!(fullest(|i| i << 32) <= 12);
        assert!(fullest(|i| i << 51) <= 12);
    }

    /// 反例：这个判据分得出散不开的
    #[test]
    fn crowded_cells_are_noticed() {
        assert_eq!(fullest(|_| 0u64), 1 << 13);
    }
}
