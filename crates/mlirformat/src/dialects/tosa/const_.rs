use super::*;

#[mlir::op(
    "tosa.const",
    traits(Pure, ConstantLike, AnyTypeOf<Tosa_Tensor>(output))
)]
pub struct ConstOp {
    pub values: Attribute<'static>,
    pub output: Ty,
}

// 没有 custom 形式
impl crate::IRParse<'_> for ConstOp {}

impl crate::IRPrint for ConstOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
