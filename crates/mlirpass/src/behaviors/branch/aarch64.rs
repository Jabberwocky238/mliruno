//! aarch64 方言的跳转表（其余跳转在 [`super::BranchTable::machine`] 登记）

use alloc::vec::Vec;

use mlircontext::{ValueId, Context};
use mlirformat::dialects::aarch64;

use super::Branch;

/// 跳转表：各项都不传实参（选指令只给不带块参数的去向查表）
impl<'a> Branch<'a> for aarch64::BrTable {
    fn successor_operands(&self, _: &Context, _: usize) -> &[ValueId] {
        &[]
    }

    /// 只会被设成空（[`Branch::accepts`] 拒绝非空）
    fn set_successor_operands(&mut self, _: &Context, _: usize, _: Vec<ValueId>) {}

    fn accepts(&self, _: usize, n: usize) -> bool {
        n == 0
    }
}
