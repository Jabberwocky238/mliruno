use crate::mlir;

/// 地址空间
#[mlir::attr(
    "gpu.address_space",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AddressSpace {
    global = 1,
    workgroup,
    private,
    constant,
}
