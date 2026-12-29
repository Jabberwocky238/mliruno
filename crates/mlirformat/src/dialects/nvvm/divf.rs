use super::*;

use mlircontext::Attr;

/// Divide one value by another
#[mlir::op(
    "nvvm.divf",
    format = "$lhs `,` $rhs attr-dict `:` type($res)",
    traits(BoolAttr(ftz, approx, full), AnyTypeOf<(F32, F64)>(lhs, rhs, res), Pure, SameOperandsAndResultType, DivF(rnd, ftz, approx, full, res))
)]
pub struct DivFOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    #[attr(dialect = "nvvm.fp_rnd_mode", default = "<NONE>")]
    pub rnd: Option<Attr>,
    #[attr(default = "false")]
    pub ftz: Option<Attr>,
    #[attr(default = "false")]
    pub approx: Option<Attr>,
    #[attr(default = "false")]
    pub full: Option<Attr>,
    pub res: Ty,
}
