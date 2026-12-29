use crate::mlir;

/// 上游 `MFMAPermB`：`#rocdl<mfma_perm_b none>`
#[mlir::attr(
    "rocdl.mfma_perm_b",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum MFMAPermB {
    none,
    bcast_first_32,
    bcast_second_32,
    rotate_16_right,
    bcast_first_16,
    bcast_second_16,
    bcast_third_16,
    bcast_fourth_16,
}
