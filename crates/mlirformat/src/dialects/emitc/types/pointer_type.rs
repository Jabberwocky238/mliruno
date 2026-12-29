use mlircontext::Ty;

use crate::mlir;

/// 指针
#[mlir::ty(
    "emitc.ptr",
    format = "`<` $pointee `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PointerType {
    pub pointee: Ty,
}
