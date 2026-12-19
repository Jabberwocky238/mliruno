//! llvm 方言的分支

use alloc::vec::Vec;

use mlircontext::{Attribute, Const, ValueId};
use mlirformat::dialects::llvm;

use super::Branch;

impl<'a> Branch<'a> for llvm::BrOp {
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

impl<'a> Branch<'a> for llvm::CondBrOp {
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

    fn condition(&self) -> Option<ValueId> {
        Some(self.condition)
    }

    /// 条件是常量时走真 / 假分支
    fn taken_successor(&self, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        let k = Const::try_from(&konst(self.condition)?).ok()?;
        Some(if k.values.first()?.int()?.is_zero() { 1 } else { 0 })
    }
}

/// 后继 0 是默认分支，之后依次是各个分支；分支的操作数平铺，个数记在 `case_operand_segments`
fn case_range(s: &llvm::SwitchOp, case: usize) -> core::ops::Range<usize> {
    let sizes = s.case_operand_segments.ints().unwrap_or_default();
    let at = |k: usize| sizes.iter().take(k).map(|&n| n as usize).sum::<usize>();
    at(case)..at(case + 1)
}

impl<'a> Branch<'a> for llvm::SwitchOp {
    fn successor_operands(&self, i: usize) -> &[ValueId] {
        match i {
            0 => &self.default_operands,
            i => &self.case_operands[case_range(self, i - 1)]}
    }

    fn all_successor_operands(&self, n: usize) -> Vec<Vec<ValueId>> {
        // 分段只解析一次、按段切开（同逐个 successor_operands）
        let sizes = self.case_operand_segments.ints().unwrap_or_default();
        let mut out = Vec::with_capacity(n);
        let mut at = 0usize;
        for i in 0..n {
            if i == 0 {
                out.push(self.default_operands.clone());
                continue;
            }
            let len = sizes.get(i - 1).map_or(0, |&k| k as usize);
            out.push(self.case_operands[at..at + len].to_vec());
            at += len;
        }
        out
    }

    fn set_successor_operands(&mut self, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.default_operands = vs;
            return;
        }
        let mut sizes: Vec<usize> = self.case_operand_segments.ints().unwrap_or_default().into_iter().map(|n| n as usize).collect();
        let r = case_range(self, i - 1);
        sizes[i - 1] = vs.len();
        self.case_operands.splice(r, vs);
        self.case_operand_segments = mlircontext::NamedAttr::of("case_operand_segments", Attribute::dense_i32(&sizes)).value.expect("a dense array");
    }
}

/// 后继 0 是正常出口、1 是落地块（展开，SPEC 12.22）；调用的结果只在正常出口可用。不会只走一边（`taken_successor` 用缺省）
impl<'a> Branch<'a> for llvm::InvokeOp {
    fn successor_operands(&self, i: usize) -> &[ValueId] {
        if i == 0 { &self.normal_dest_operands } else { &self.unwind_dest_operands }
    }

    fn set_successor_operands(&mut self, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.normal_dest_operands = vs;
        } else {
            self.unwind_dest_operands = vs;
        }
    }
}
