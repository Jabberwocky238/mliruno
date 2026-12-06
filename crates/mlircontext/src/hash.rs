//! id 等短键的散列表：键不来自外部输入，不需要抗碰撞，用乘法散列（同 rustc 的 FxHasher）代替 SipHash。

use core::hash::{BuildHasherDefault, Hasher};
use std::collections::{HashMap, HashSet};

/// 乘法散列：每次写入与旋转后的状态异或，再乘一个奇常数
#[derive(Debug, Default, Clone, Copy)]
pub struct IdHasher(u64);

impl Hasher for IdHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for chunk in bytes.chunks(8) {
            let mut word = [0u8; 8];
            word[..chunk.len()].copy_from_slice(chunk);
            self.write_u64(u64::from_le_bytes(word));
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
