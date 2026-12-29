use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.intr.expect.with.probability",
    format = "$val `,` $expected `,` $prob attr-dict `:` type($val)",
    traits(Pure, AllTypesMatch(val, expected, res))
)]
pub struct ExpectWithProbabilityOp {
    pub val: ValueId,
    pub expected: ValueId,
    #[attr(int = "f64")]
    pub prob: Attr,
    pub res: Ty,
}
