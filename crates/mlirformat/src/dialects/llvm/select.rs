use super::*;

use mlircontext::Attr;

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
    #[attr(dialect = "llvm.fastmath", default = "<none>")]
    pub fastmath_flags: Option<Attr>,
    pub res: Ty,
}
