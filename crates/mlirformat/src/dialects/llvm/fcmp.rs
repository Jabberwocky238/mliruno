use super::*;

use super::common::{dialect_word, parse_cmp, print_cmp, take, with_props};
use crate::Cases;

/// `llvm.fcmp "pred" %lhs, %rhs attr-dict : type`（结果是同形状的 i1）。手写，照 MLIR `parseCmpOp` / `printFCmpOp`：
/// `fastmathFlags` 写在 attr-dict 里，取缺省值 `#llvm.fastmath<none>` 时不写。
#[mlir::op(
    "llvm.fcmp",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, SameTypeOperands)
)]
pub struct FCmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub predicate: FCmpPredicate,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attribute<'static>>,
    #[dtype(i1 = lhs)]
    pub res: Ty,
}

impl<'a> IRParse<'a> for FCmpOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (pred, lhs, rhs, mut attrs, res) = parse_cmp(ssa, p)?;
        let Some(predicate) = FCmpPredicate::from_word(pred) else { return p.err(alloc::format!("unknown fcmp predicate \"{pred}\"")) };
        let fastmath_flags = take(&mut attrs, "fastmathFlags");
        Ok(FCmpOp { lhs, rhs, predicate, fastmath_flags, res: ssa.interners().legacy_ty(&res), attrs })
    }
}

impl IRPrint for FCmpOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        let fmf = self.fastmath_flags.clone().filter(|a| dialect_word(a, "llvm.fastmath") != Some("none"));
        print_cmp(ssa, p, self.predicate.word(), self.lhs, self.rhs, &with_props(&self.attrs, &[("fastmathFlags", fmf)]))
    }
}
