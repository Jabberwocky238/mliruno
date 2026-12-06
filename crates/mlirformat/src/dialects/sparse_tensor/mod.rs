//! sparse_tensor 方言。op 尚未搬入；目前只提供别名规则（`#sparse_tensor.encoding` → `sparse`）。

use crate::mlir;

#[mlir::dialect("sparse_tensor", aliases = [("#sparse_tensor.encoding<", "sparse")])]
pub struct SparseTensorDialect;

impl SparseTensorDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(SparseTensor)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d
    }
}
