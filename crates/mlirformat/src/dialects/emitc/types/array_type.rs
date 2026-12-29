use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// C 数组 `!emitc.array<2x3xi32>`
#[mlir::ty(
    "emitc.array",
    format = "`<` shape($shape, $elem) `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArrayType {
    pub shape: Vec<i64>,
    pub elem: Ty,
}
