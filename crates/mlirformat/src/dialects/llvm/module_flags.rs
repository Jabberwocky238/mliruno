use super::*;

use mlircontext::Attr;

#[mlir::op(
    "llvm.module_flags",
    format = "$flags attr-dict",
    traits(ArrayAttr(flags)),
    verify(ModuleFlags(flags))
)]
pub struct ModuleFlagsOp {
    pub flags: Attr,
}
