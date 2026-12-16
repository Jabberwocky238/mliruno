use super::*;

use super::common::{parse_cmp, print_cmp};
use crate::Cases;

/// `llvm.icmp "pred" %lhs, %rhs attr-dict : type`（结果是同形状的 i1）。手写，照 MLIR `parseCmpOp` / `printICmpOp`。
#[mlir::op(
    "llvm.icmp",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands)
)]
pub struct ICmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub predicate: ICmpPredicate,
    #[dtype(i1 = lhs)]
    pub res: Ty,
}

impl<'a> IRParse<'a> for ICmpOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (pred, lhs, rhs, attrs, res) = parse_cmp(ssa, p)?;
        let Some(predicate) = ICmpPredicate::from_word(pred) else { return p.err(alloc::format!("unknown icmp predicate \"{pred}\"")) };
        Ok(ICmpOp { lhs, rhs, predicate, res: ssa.interners().legacy_ty(&res), attrs })
    }
}

impl IRPrint for ICmpOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        print_cmp(ssa, p, self.predicate.word(), self.lhs, self.rhs, &self.attrs)
    }
}
