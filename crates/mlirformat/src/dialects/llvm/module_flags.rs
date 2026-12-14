use super::*;

#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict",
    traits(ArrayAttr(flags), ModuleFlags(flags))
)]
pub struct ModuleFlagsOp {
    pub flags: Attribute<'static>,
}
