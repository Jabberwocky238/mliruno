use super::*;

use mlircontext::Attr;

use super::common::{parse_cmp, print_cmp, take, with_props};
use crate::Cases;
use crate::traits::LlvmTy;

/// `llvm.fcmp "pred" %lhs, %rhs attr-dict : type`（结果是同形状的 i1）。手写，照 MLIR `parseCmpOp` / `printFCmpOp`：
/// `fastmathFlags` 写在 attr-dict 里，取缺省值 `#llvm.fastmath<none>` 时不写。
#[mlir::op(
    "llvm.fcmp",
    traits(Pure, SameTypeOperands)
)]
pub struct FCmpOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub predicate: FCmpPredicate,
    #[name = "fastmathFlags"]
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    #[dtype(i1 = lhs)]
    pub res: Ty,
}

impl<'a> IRParse<'a> for FCmpOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        let (pred, lhs, rhs, mut attrs, res) = parse_cmp(ssa, p)?;
        let Some(predicate) = FCmpPredicate::from_word(&pred) else { return p.err(alloc::format!("unknown fcmp predicate \"{pred}\"")) };
        let fastmath_flags = take(ssa.cfg().interners(), &mut attrs, "fastmathFlags");
        Ok(FCmpOp { lhs, rhs, predicate, fastmath_flags, res, attrs })
    }
}

impl IRPrint for FCmpOp {
    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        let fmf = self.fastmath_flags.filter(|&a| LlvmTy::dialect_word(ssa.cfg().interners(), a, "llvm.fastmath") != Some("none"));
        print_cmp(ssa, p, self.predicate.word(), self.lhs, self.rhs, &with_props(ssa.cfg().interners(), &self.attrs, &[("fastmathFlags", fmf)]))
    }
}
