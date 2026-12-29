use super::*;

#[mlir::op(
    "llvm.select",
    format = "$condition `,` $trueValue `,` $falseValue attr-dict `:` type($condition) `,` type($res)",
    traits(Pure, AllTypesMatch(true_value, false_value, res))
)]
pub struct SelectOp {
    pub condition: ValueId,
    #[name = "trueValue"]
    pub true_value: ValueId,
    #[name = "falseValue"]
    pub false_value: ValueId,
    #[name = "fastmathFlags"]
    #[attr(default = "none")]
    pub fastmath_flags: Option<FastmathFlags>,
    pub res: Ty,
}
