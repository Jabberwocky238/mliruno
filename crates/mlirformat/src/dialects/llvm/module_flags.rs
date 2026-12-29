use super::*;

#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict",
    traits(ArrayAttr(flags)),
    verify(ModuleFlags(flags))
)]
pub struct ModuleFlagsOp {
    pub flags: Attribute<'static>,
}
