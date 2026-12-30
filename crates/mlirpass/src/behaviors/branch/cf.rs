//! cf 方言的分支

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use mlircontext::{Attr, ValueId, Context};
use mlirformat::Const;
use mlirformat::dialects::cf;

use super::Branch;

impl<'a> Branch<'a> for cf::Br {
    fn successor_operands(&self, _: &Context, _: usize) -> &[ValueId] {
        &self.dest_operands
    }

    fn set_successor_operands(&mut self, _: &Context, _: usize, vs: Vec<ValueId>) {
        self.dest_operands = vs;
    }

    fn taken_successor(&self, _: &Context, _: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        Some(0)
    }
}

impl<'a> Branch<'a> for cf::CondBr {
    fn successor_operands(&self, _: &Context, i: usize) -> &[ValueId] {
        if i == 0 { &self.true_dest_operands } else { &self.false_dest_operands }
    }

    fn set_successor_operands(&mut self, _: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.true_dest_operands = vs;
        } else {
            self.false_dest_operands = vs;
        }
    }

    fn condition(&self) -> Option<ValueId> {
        Some(self.condition)
    }

    /// 条件是常量时走真 / 假分支
    fn taken_successor(&self, ctx: &Context, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        let k = Const::of(ctx, konst(self.condition)?)?;
        Some(if k.values.first()?.int()?.is_zero() { 1 } else { 0 })
    }
}

/// 后继 0 是默认分支，之后依次是各个分支；分支的操作数平铺，个数记在 `case_operand_segments`
fn case_range(ctx: &Context, s: &cf::Switch, case: usize) -> core::ops::Range<usize> {
    let sizes = Const::ints_of(ctx, s.case_operand_segments).unwrap_or_default();
    let at = |k: usize| sizes.iter().take(k).map(|&n| n as usize).sum::<usize>();
    at(case)..at(case + 1)
}

impl<'a> Branch<'a> for cf::Switch {
    fn successor_operands(&self, ctx: &Context, i: usize) -> &[ValueId] {
        match i {
            0 => &self.default_operands,
            i => &self.case_operands[case_range(ctx, self, i - 1)]}
    }

    fn set_successor_operands(&mut self, ctx: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.default_operands = vs;
            return;
        }
        let mut sizes: Vec<usize> = Const::ints_of(ctx, self.case_operand_segments).unwrap_or_default().into_iter().map(|n| n as usize).collect();
        let r = case_range(ctx, self, i - 1);
        sizes[i - 1] = vs.len();
        self.case_operands.splice(r, vs);
        self.case_operand_segments = ctx.dense_array(32, &sizes);
    }

    /// 选择值是常量时：等于某个分支值走那个分支，否则走默认分支
    fn taken_successor(&self, ctx: &Context, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        let k = Const::of(ctx, konst(self.flag)?)?;
        let v = k.values.first()?.int()?;
        let Some(cases) = &self.case_values else { return Some(0) };
        let cases = Const::of(ctx, *cases)?;
        for (i, c) in cases.values.iter().enumerate() {
            if c.int()?.signed() == v.signed() {
                return Some(i + 1);
            }
        }
        Some(0)
    }
}
