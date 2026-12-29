use mlircontext::Attr;

use crate::mlir;

/// 稀疏存储的描述符 `!sparse_tensor.storage_specifier<#编码>`
#[mlir::ty(
    "sparse_tensor.storage_specifier",
    format = "`<` $encoding `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageSpecifierType {
    /// [`SparseEncoding`](super::SparseEncoding)
    pub encoding: Attr,
}
