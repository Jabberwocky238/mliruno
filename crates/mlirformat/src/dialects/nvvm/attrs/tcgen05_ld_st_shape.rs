use crate::mlir;

/// 上游 `Tcgen05LdStShape`：`#nvvm.tcgen05_ldst_shape<shape_16x64b>`
#[mlir::attr(
    "nvvm.tcgen05_ldst_shape",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05LdStShape {
    shape_16x64b,
    shape_16x128b,
    shape_16x256b,
    shape_32x32b,
    shape_16x32bx2,
}
