use super::*;

/// MLIR 手写的格式：操作数、属性表（枚举属性写裸关键字）、`:` 函数类型
#[mlir::op(
    "tosa.cast_to_block_scaled",
    traits(Pure, AnyTypeOf<Tosa_TensorAtLeast1D>(input_data), AnyTypeOf<Tosa_MXFPDataTensorAtLeast1D>(output_data), AnyTypeOf<Tosa_MXFPScaleTensorAtLeast1D>(output_scale))
)]
pub struct CastToBlockScaledOp {
    pub input_data: ValueId,
    pub block_size: BlockSize,
    pub output_data: Ty,
    pub output_scale: Ty,
}

impl<'a> IRParse<'a> for CastToBlockScaledOp {
    fn ir_parse(_: &Context, ssa: &mut StaticSingleAssignment<'_>, p: &mut Cursor<'_, 'a>) -> Result<Self, ParseError> {
        enum_form::parse::<Self, BlockSize>(ssa, p, "tosa.cast_to_block_scaled", "block_size")
    }
}

impl IRPrint for CastToBlockScaledOp {
    const RESULT_NAMES: Option<crate::ResultNamesFn<Self>> = Some(Self::result_names);

    fn ir_print(&self, _: &Context, ssa: &StaticSingleAssignment<'_>, p: &Printer<'_>) -> String {
        enum_form::print(p, ssa, self, false)
    }
}

impl CastToBlockScaledOp {
    fn result_names(&self, ssa: &StaticSingleAssignment<'_>) -> Vec<Option<String>> {
        self.__result_names(ssa)
    }
}
