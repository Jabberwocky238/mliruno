//! cf 方言的分支

use alloc::vec::Vec;

use mlircontext::{Attribute, Const, ValueId};
use mlirformat::dialects::cf;

use super::{Branch, BranchTable};

pub(super) fn register(t: &mut BranchTable) {
    t.add::<cf::Br>().add::<cf::CondBr>().add::<cf::Switch>();
}

impl<'a> Branch<'a> for cf::Br {
    fn successor_operands(&self, _: usize) -> &[ValueId] {
        &self.dest_operands
    }

    fn set_successor_operands(&mut self, _: usize, vs: Vec<ValueId>) {
        self.dest_operands = vs;
    }

    fn taken_successor(&self, _: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        Some(0)
    }
}

impl<'a> Branch<'a> for cf::CondBr {
    fn successor_operands(&self, i: usize) -> &[ValueId] {
        if i == 0 { &self.true_dest_operands } else { &self.false_dest_operands }
    }

    fn set_successor_operands(&mut self, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.true_dest_operands = vs;
        } else {
            self.false_dest_operands = vs;
        }
    }

    /// 条件是常量时走真 / 假分支
    fn taken_successor(&self, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        let k = Const::try_from(&konst(self.condition)?).ok()?;
        Some(if k.values.first()?.int()?.is_zero() { 1 } else { 0 })
    }
}

/// 后继 0 是默认分支，之后依次是各个分支；分支的操作数平铺，个数记在 `case_operand_segments`
fn case_range(s: &cf::Switch, case: usize) -> core::ops::Range<usize> {
    let sizes = s.case_operand_segments.dense_values().unwrap_or_default();
    let at = |k: usize| sizes.iter().take(k).map(|&n| n as usize).sum::<usize>();
    at(case)..at(case + 1)
}

impl<'a> Branch<'a> for cf::Switch {
    fn successor_operands(&self, i: usize) -> &[ValueId] {
        match i {
            0 => &self.default_operands,
            i => &self.case_operands[case_range(self, i - 1)],
        }
    }

    fn set_successor_operands(&mut self, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.default_operands = vs;
            return;
        }
        let mut sizes: Vec<usize> = self.case_operand_segments.dense_values().unwrap_or_default().into_iter().map(|n| n as usize).collect();
        let r = case_range(self, i - 1);
        sizes[i - 1] = vs.len();
        self.case_operands.splice(r, vs);
        self.case_operand_segments = mlircontext::NamedAttr::of("case_operand_segments", mlircontext::Attribute::dense_i32(&sizes)).value.expect("a dense array");
    }

    /// 选择值是常量时：等于某个分支值走那个分支，否则走默认分支
    fn taken_successor(&self, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        let k = Const::try_from(&konst(self.flag)?).ok()?;
        let v = k.values.first()?.int()?;
        let Some(cases) = &self.case_values else { return Some(0) };
        let cases = Const::try_from(cases).ok()?;
        for (i, c) in cases.values.iter().enumerate() {
            if c.int()?.signed() == v.signed() {
                return Some(i + 1);
            }
        }
        Some(0)
    }
}
