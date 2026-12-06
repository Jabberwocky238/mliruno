//! sparse_tensor 方言。op 尚未搬入；目前只提供别名规则（`#sparse_tensor.encoding` → `sparse`）。

use crate::mlir;

#[mlir::dialect("sparse_tensor", aliases = [("#sparse_tensor.encoding<", "sparse")])]
pub struct SparseTensorDialect;
