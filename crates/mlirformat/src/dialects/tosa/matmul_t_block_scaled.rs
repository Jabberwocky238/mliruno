use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.matmul_t_block_scaled",
    traits(NoMemoryEffect, TosaResolvableShapeOperands, AnyTypeOf<Tosa_MXFPDataTensor3D>(a_data, b_data), AnyTypeOf<Tosa_MXFPScaleTensor3D>(a_scale, b_scale), AnyTypeOf<Tosa_Tensor3D>(output_data))
)]
pub struct MatmulTBlockScaledOp {
    pub a_data: ValueId,
    pub a_scale: ValueId,
    pub b_data: ValueId,
    pub b_scale: ValueId,
    pub block_size: BlockSize,
    pub output_data: Ty,
}

impl<'a> IRParse<'a> for MatmulTBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.matmul_t_block_scaled", "block_size")
    }
}

impl IRPrint for MatmulTBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(ssa.interners()), false)
    }
}
