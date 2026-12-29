use crate::mlir;

/// 上游 `AddrSpace`：`#xevm.addr_space<private>`
#[mlir::attr(
    "xevm.addr_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddrSpace {
    private,
    global,
    constant,
    shared,
    generic,
}
