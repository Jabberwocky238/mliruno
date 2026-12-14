use super::*;

#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict",
    traits(ArrayAttr(flags))
)]
pub struct ModuleFlagsOp {
    pub flags: Attribute<'static>,
}
