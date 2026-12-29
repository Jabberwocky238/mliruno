
use mlircontext::Attr;

use crate::mlir;

/// 遍历空间 `!sparse_tensor.iter_space<#编码, lvls = 0 to 2>`
#[mlir::ty(
    "sparse_tensor.iter_space",
    format = "`<` $encoding `,` `lvls` `=` levels($lo, $hi) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IterSpaceType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}
