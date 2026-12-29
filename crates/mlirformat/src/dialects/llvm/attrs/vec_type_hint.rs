use mlircontext::Ty;

use crate::mlir;

/// OpenCL 的 `vec_type_hint`
#[mlir::attr(
    "llvm.vec_type_hint",
    format = "`<` struct(params) `>`"
)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct VecTypeHint {
    pub hint: Ty,
    #[param(default)]
    pub is_signed: bool,
}
