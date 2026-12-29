use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::Ty;

use crate::mlir;

/// 协作矩阵 `!gpu.mma_matrix<16x16xf32, "COp">`
#[mlir::ty(
    "gpu.mma_matrix",
    format = "`<` shape($shape, $elem) `,` $operand `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MmaMatrix {
    pub shape: Vec<i64>,
    pub elem: Ty,
    /// 作哪个操作数：`AOp`、`BOp`、`COp`
    pub operand: String,
}
