//! cf 方言的分支

use alloc::vec::Vec;

use mlircontext::{Attr, ValueId, Context};
use mlirformat::Const;
use mlirformat::dialects::cf;

use super::{Branch, case_range, case_sizes, set_case};

impl<'a> Branch<'a> for cf::Switch {
    fn successor_operands(&self, ctx: &Context, i: usize) -> &[ValueId] {
        match i {
            0 => &self.default_operands,
            i => &self.case_operands[case_range(&case_sizes(ctx, self.case_operand_segments), i - 1)]}
    }

    fn set_successor_operands(&mut self, ctx: &Context, i: usize, vs: Vec<ValueId>) {
        if i == 0 {
            self.default_operands = vs;
        } else {
            set_case(ctx, &mut self.case_operand_segments, &mut self.case_operands, i - 1, vs);
        }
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
