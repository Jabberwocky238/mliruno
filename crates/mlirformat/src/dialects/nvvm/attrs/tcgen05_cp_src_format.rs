use crate::mlir;

/// 上游 `Tcgen05CpSrcFormat`：`#nvvm.tcgen05_cp_src_fmt<b6x16_p32>`
#[mlir::attr(
    "nvvm.tcgen05_cp_src_fmt",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpSrcFormat {
    b6x16_p32,
    b4x16_p64,
}
