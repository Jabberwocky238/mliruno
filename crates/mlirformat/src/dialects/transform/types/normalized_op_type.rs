use alloc::vec::Vec;

use mlircontext::Attr;

use crate::mlir;

/// 满足若干范式的 op 的句柄
#[mlir::ty(
    "transform.normalized_op",
    format = "`<` $normal_forms `>`"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedOpType {
    pub normal_forms: Vec<Attr>,
}
