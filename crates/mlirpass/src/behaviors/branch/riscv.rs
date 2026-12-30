//! riscv 方言的跳转：无条件跳转 / 落空传一组实参，条件跳转的跳转目标与落空目标各传一组

use alloc::vec::Vec;

use mlircontext::{Attr, ValueId, Context};
use mlirformat::dialects::riscv;

use super::Branch;

impl<'a> Branch<'a> for riscv::J {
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

impl<'a> Branch<'a> for riscv::Fallthrough {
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
impl<'a> Branch<'a> for riscv::Invoke {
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

/// 后继：0 是跳转目标，1 是落空目标
impl<'a> Branch<'a> for riscv::Bcond {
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
