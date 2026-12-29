
use mlircontext::Attr;

use crate::mlir;

/// 遍历空间里的迭代器 `!sparse_tensor.iterator<#编码, lvls = 0>`
#[mlir::ty(
    "sparse_tensor.iterator",
    format = "`<` $encoding `,` `lvls` `=` levels($lo, $hi) `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IteratorType {
    pub encoding: Attr,
    /// 层 `lo..hi`
    pub lo: u64,
    pub hi: u64,
}
