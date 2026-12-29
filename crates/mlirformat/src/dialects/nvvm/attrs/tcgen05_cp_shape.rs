use crate::mlir;

/// 上游 `Tcgen05CpShape`：`#nvvm.tcgen05_cp_shape<shape_128x256b>`
#[mlir::attr(
    "nvvm.tcgen05_cp_shape",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum Tcgen05CpShape {
    shape_128x256b,
    shape_4x256b,
    shape_128x128b,
    shape_64x128b,
    shape_32x128b,
}
