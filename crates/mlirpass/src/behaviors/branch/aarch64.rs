//! aarch64 方言的跳转：无条件跳转 / 落空传一组实参，条件跳转的跳转目标与落空目标各传一组

use alloc::vec::Vec;

use mlircontext::{Attr, ValueId, Context};
use mlirformat::dialects::aarch64;

use super::Branch;

impl<'a> Branch<'a> for aarch64::B {
    fn successor_operands(&self, _: &Context, _: usize) -> &[ValueId] {
        &self.dest_args
    }

    fn set_successor_operands(&mut self, _: &Context, _: usize, vs: Vec<ValueId>) {
        self.dest_args = vs;
    }

    fn taken_successor(&self, _: &Context, _: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        Some(0)
    }
}

impl<'a> Branch<'a> for aarch64::Fallthrough {
    fn successor_operands(&self, _: &Context, _: usize) -> &[ValueId] {
        &self.dest_args
    }

    fn set_successor_operands(&mut self, _: &Context, _: usize, vs: Vec<ValueId>) {
        self.dest_args = vs;
    }

    fn taken_successor(&self, _: &Context, _: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        Some(0)
    }
}

/// 后继：0 是正常返回（落空），1 是落地块
impl<'a> Branch<'a> for aarch64::Invoke {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.unwind_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.unwind_args = vs;
        }
    }
}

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

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for aarch64::BCond {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.fall_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.fall_args = vs;
        }
    }
}

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for aarch64::Cbz {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.fall_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.fall_args = vs;
        }
    }
}

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for aarch64::Tbz {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.fall_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.fall_args = vs;
        }
    }
}

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for aarch64::Tbnz {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.fall_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.fall_args = vs;
        }
    }
}

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for aarch64::Cbnz {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.dest_args } else { &self.fall_args }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.dest_args = vs;
        } else {
            self.fall_args = vs;
        }
    }
}
