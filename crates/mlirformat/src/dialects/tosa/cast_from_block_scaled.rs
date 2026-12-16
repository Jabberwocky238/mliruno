use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.cast_from_block_scaled",
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_MXFPDataTensorAtLeast1D>(input_data), AnyTypeOf<Tosa_MXFPScaleTensorAtLeast1D>(input_scale), AnyTypeOf<Tosa_TensorAtLeast1D>(output_data))
)]
pub struct CastFromBlockScaledOp {
    pub input_data: ValueId,
    pub input_scale: ValueId,
    pub block_size: BlockSize,
    pub output_data: Ty,
}

impl<'a> IRParse<'a> for CastFromBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.cast_from_block_scaled", "block_size")
    }
}

impl IRPrint for CastFromBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), false)
    }
}
