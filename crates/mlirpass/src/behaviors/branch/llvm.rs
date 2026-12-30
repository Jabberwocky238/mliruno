//! llvm 方言的分支

use alloc::vec::Vec;

use mlircontext::{ValueId, Context};
use mlirformat::dialects::llvm;

use super::{Branch, case_range, case_sizes, set_case};

impl<'a> Branch<'a> for llvm::SwitchOp {
    fn successor_operands(&self, ctx: &Context, i: usize) -> &[ValueId] {
        match i {
            0 => &self.default_operands,
            i => &self.case_operands[case_range(&case_sizes(ctx, self.case_operand_segments), i - 1)]}
    }

    fn all_successor_operands(&self, ctx: &Context, n: usize) -> Vec<Vec<ValueId>> {
        // 分段只解析一次、按段切开（同逐个 successor_operands）
        let sizes = case_sizes(ctx, self.case_operand_segments);
        let mut out = Vec::with_capacity(n);
        let mut at = 0usize;
        for i in 0..n {
            if i == 0 {
                out.push(self.default_operands.clone());
                continue;
            }
            let len = sizes.get(i - 1).copied().unwrap_or(0);
            out.push(self.case_operands[at..at + len].to_vec());
            at += len;
        }
        out
    }

    fn set_successor_operands(&mut self, ctx: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.default_operands = vs;
        } else {
            set_case(ctx, &mut self.case_operand_segments, &mut self.case_operands, i - 1, vs);
        }
    }
}

