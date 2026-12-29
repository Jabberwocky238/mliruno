use super::*;

/// Shape function
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式
#[mlir::op(
    "shape.func",
    traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove, DictArrayAttr(arg_attrs, res_attrs))
)]
pub struct FuncOp {
    pub sym_name: String,
    #[attr]
    pub function_type: Type<'static>,
    pub arg_attrs: Option<Attribute<'static>>,
    pub res_attrs: Option<Attribute<'static>>,
    pub sym_visibility: Option<String>,
    pub body: RegionId,
}

// 没有 custom 形式
impl crate::IRParse<'_> for FuncOp {}

impl crate::IRPrint for FuncOp {
    const PRINT: Option<crate::PrintFn<Self>> = None;
}
