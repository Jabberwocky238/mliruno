//! 原地分析的结果（上游 `OneShotAnalysisState` 的数据部分）：哪些操作数原地，值的别名集合与等价类，内容未定义的使用，
//! 以及函数边界的分析结果（上游的 `FuncAnalysisState` 扩展）。

use alloc::collections::BTreeSet;
use alloc::vec::Vec;

use mlircontext::{OpId, ValueId};

use super::func_state::FuncState;
use super::value_sets::ValueSets;

/// 原地分析的结果
#[derive(Debug, Default, Clone)]
pub struct OneShotState {
    in_place: BTreeSet<(OpId, usize)>,
    aliases: ValueSets,
    equivalent: ValueSets,
    undefined: BTreeSet<(OpId, usize)>,
    funcs: FuncState,
}

impl OneShotState {
    pub fn new() -> Self {
        Self::default()
    }

    /// 第 `i` 个操作数原地
    pub fn in_place(&self, op: OpId, i: usize) -> bool {
        self.in_place.contains(&(op, i))
    }

    /// 定为原地：`operand` 的值与 `aliases` 并入同一别名集合（上游 `bufferizeInPlace`）
    pub fn set_in_place(&mut self, op: OpId, i: usize, operand: ValueId, aliases: &[ValueId]) {
        if !self.in_place.insert((op, i)) {
            return;
        }
        for &a in aliases {
            self.aliases.union(a, operand);
        }
    }

    /// 缓冲化后同一块缓冲区
    pub fn equivalent(&self, a: ValueId, b: ValueId) -> bool {
        self.equivalent.same(a, b)
    }

    /// 缓冲化后可能别名
    pub fn aliasing(&self, a: ValueId, b: ValueId) -> bool {
        self.aliases.same(a, b)
    }

    /// 与 `v` 可能别名的全部值
    pub fn aliases_of(&self, v: ValueId) -> Vec<ValueId> {
        self.aliases.members(v)
    }

    /// 与 `v` 等价的全部值
    pub fn equivalents_of(&self, v: ValueId) -> Vec<ValueId> {
        self.equivalent.members(v)
    }

    /// 并入同一等价类
    pub fn union_equivalent(&mut self, a: ValueId, b: ValueId) {
        self.equivalent.union(a, b);
    }

    /// 并入同一别名集合
    pub fn union_aliases(&mut self, a: ValueId, b: ValueId) {
        self.aliases.union(a, b);
    }

    /// 第 `i` 个操作数的内容未定义（定义它的值没有写过）
    pub fn undefined(&self, op: OpId, i: usize) -> bool {
        self.undefined.contains(&(op, i))
    }

    pub fn set_undefined(&mut self, op: OpId, i: usize) {
        self.undefined.insert((op, i));
    }

    /// 函数边界的分析结果
    pub fn funcs(&self) -> &FuncState {
        &self.funcs
    }

    pub fn funcs_mut(&mut self) -> &mut FuncState {
        &mut self.funcs
    }
}
