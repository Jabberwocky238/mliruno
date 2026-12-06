use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.cast_to_block_scaled",
    results(output_data, output_scale),
    traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, NoMemoryEffect, TosaResolvableShapeOperands)
)]
pub struct CastToBlockScaledOp {
    #[slot(input_data_ty)]
    pub input_data: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: BlockSize,
    pub input_data_ty: Type<'static>,
    pub output_data: Type<'static>,
    pub output_scale: Type<'static>,
}

impl<'a> IRParse<'a> for CastToBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut SsaCfg<'a>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse(ssa, p, "tosa.cast_to_block_scaled", "block_size")
    }
}

impl IRPrint for CastToBlockScaledOp {
    fn ir_print(&self, _: &Context, ssa: &SsaCfg<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, &self.state(), false)
    }

    fn result_names(&self, ssa: &SsaCfg<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
