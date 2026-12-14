use super::*;

/// Shape function
///
/// TODO：上游手写 parse/print（或用到 custom<..>），这里先只写通用格式（generic_only）
#[mlir::op(
    "shape.func",
    generic_only,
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
