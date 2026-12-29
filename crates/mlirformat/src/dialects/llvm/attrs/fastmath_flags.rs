use crate::mlir;

/// 上游 `FastmathFlags`：`#llvm.fastmath<nnan>`
#[mlir::attr(
    "llvm.fastmath",
    format = "`<` $value `>`",
    bits = ", "
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum FastmathFlags {
    none = 0,
    nnan = 1,
    ninf = 2,
    nsz = 4,
    arcp = 8,
    contract = 16,
    afn = 32,
    reassoc = 64,
    fast = 127,
}
