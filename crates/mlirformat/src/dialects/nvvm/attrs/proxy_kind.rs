use crate::mlir;

/// 上游 `ProxyKind`：`#nvvm.proxy_kind<alias>`
#[mlir::attr(
    "nvvm.proxy_kind",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum ProxyKind {
    alias,
    #[case = "async"]
    async_,
    #[case = "async.global"]
    async_global,
    #[case = "async.shared"]
    async_shared,
    tensormap,
    generic,
}
