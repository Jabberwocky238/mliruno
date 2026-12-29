use alloc::vec::Vec;

use fixedbitset::FixedBitSet;

use crate::trait_names::{KNOWN_BITS, known_bit};
use crate::{IdMap, Interners, Operation};

/// 编译上下文，对应 MLIR 的 `MLIRContext`。
///
/// 相对单例：一次编译建一个，显式传递 / 借用，用来避免重复构建、让类型与属性在其内唯一可匹配。
/// 不是进程级全局对象。
///
/// 维护 op trait 的位集表（[`FixedBitSet`]）：每个 trait 名（[`Traits`](crate::Traits) 的常量）分一个位，每个 op 编号
/// （注册时分配的稠密编号）一张位图；[`has_trait`](Self::has_trait) 查表即得。
#[derive(Debug, Default)]
pub struct Context {
    /// [`Traits`](crate::Traits) 之外的 trait 名 → 位号（`Traits` 里的名字位号固定，见 `known_bit`）
    bits: IdMap<&'static str, u32>,
    /// op 编号 → 它的 trait 位集
    ops: Vec<FixedBitSet>,
    interners: Interners,
}

impl Context {
    #[inline]
    pub fn new() -> Self {
        Self::default()
    }

    /// 驻留表（建 IR 时交给它，见 [`Interners`]）
    #[inline]
    pub fn interners(&self) -> &Interners {
        &self.interners
    }

    /// trait `name` 的位号（第一次见到时分配）
    pub fn trait_bit(&mut self, name: &'static str) -> u32 {
        if let Some(b) = known_bit(name) {
            return b;
        }
        let next = KNOWN_BITS + self.bits.len() as u32;
        *self.bits.entry(name).or_insert(next)
    }

    /// 记下编号为 `kind` 的 op 有哪些 trait（覆盖之前的记录）
    pub fn declare_op(&mut self, kind: u32, traits: &[&'static str]) {
        let k = kind as usize;
        if self.ops.len() <= k {
            self.ops.resize_with(k + 1, FixedBitSet::new);
        }
        let mut set = FixedBitSet::new();
        for t in traits {
            set.grow_and_insert(self.trait_bit(t) as usize);
        }
        self.ops[k] = set;
    }

    /// 编号为 `kind` 的 op 是否有 trait `name`（总是内联：`name` 是常量时 `known_bit` 在编译期算出位号，只剩查位）
    #[inline(always)]
    pub fn kind_has_trait(&self, kind: u32, name: &str) -> bool {
        let (Some(b), Some(map)) = (known_bit(name).or_else(|| self.bits.get(name).copied()), self.ops.get(kind as usize)) else { return false };
        map.contains(b as usize)
    }

    /// `op` 是否有 trait `name`（按它注册时的编号查位图；未登记的 op 没有任何 trait）
    #[inline(always)]
    pub fn has_trait(&self, op: &Operation, name: &str) -> bool {
        op.kind().is_some_and(|k| self.kind_has_trait(k, name))
    }
}
