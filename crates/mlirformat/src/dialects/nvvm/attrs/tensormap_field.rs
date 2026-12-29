use crate::mlir;

/// 上游 `TensormapField`：`#nvvm<tensormap_field global_address>`
#[mlir::attr(
    "nvvm.tensormap_field",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum TensormapField {
    global_address,
    rank,
    box_dim,
    global_dim,
    global_stride,
    element_stride,
    elemtype,
    interleave_layout,
    swizzle_mode,
    swizzle_atomicity,
    fill_mode,
}
