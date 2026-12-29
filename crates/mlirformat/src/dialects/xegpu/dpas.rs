use super::*;

use mlircontext::Attr;

/// It performs mma computation
#[mlir::op(
    "xegpu.dpas",
    format = "$lhs `,` $rhs (`,` $acc^)? attr-dict `:` type($lhs)`,` type($rhs) (`,` type($acc)^)? `->` type($result)",
    traits(Pure, Dpas(lhs, rhs, acc, layout_a, layout_b, layout_cd, result))
)]
pub struct DpasOp {
    pub lhs: ValueId,
    pub rhs: ValueId,
    pub acc: Option<ValueId>,
    pub layout_a: Option<Attr>,
    pub layout_b: Option<Attr>,
    pub layout_cd: Option<Attr>,
    pub result: Ty,
}
