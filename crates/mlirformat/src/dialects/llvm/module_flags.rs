use super::*;

#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict"
)]
pub struct ModuleFlagsOp {
    pub flags: Attribute<'static>,
}
