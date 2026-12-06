use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.matmul_t_block_scaled",
    results(output_data),
    traits(TosaResolvableShapeOperands)
)]
pub struct MatmulTBlockScaledOp {
    #[slot(a_data_ty)]
    pub a_data: ValueId,
    #[slot(a_scale_ty)]
    pub a_scale: ValueId,
    #[slot(b_data_ty)]
    pub b_data: ValueId,
    #[slot(b_scale_ty)]
    pub b_scale: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: BlockSize,
    pub a_data_ty: Type<'static>,
    pub a_scale_ty: Type<'static>,
    pub b_data_ty: Type<'static>,
    pub b_scale_ty: Type<'static>,
    pub output_data: Type<'static>,
}

impl<'a> IRParse<'a> for MatmulTBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.matmul_t_block_scaled", "block_size")
    }
}

impl IRPrint for MatmulTBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }
}
