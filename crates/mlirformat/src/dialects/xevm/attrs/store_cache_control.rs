use crate::mlir;

/// 上游 `StoreCacheControl`：`#xevm.store_cache_control<Use_Default>`
#[mlir::attr(
    "xevm.store_cache_control",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum StoreCacheControl {
    Use_Default,
    L1uc_L2uc_L3uc,
    L1uc_L2uc_L3wb,
    L1uc_L2wb_L3uc,
    L1uc_L2wb_L3wb,
    L1wt_L2uc_L3uc,
    L1wt_L2uc_L3wb,
    L1wt_L2wb_L3uc,
    L1wt_L2wb_L3wb,
    L1s_L2uc_L3uc,
    L1s_L2uc_L3wb,
    L1s_L2wb_L3uc,
    L1s_L2wb_L3wb,
    L1wb_L2uc_L3uc,
    L1wb_L2wb_L3uc,
    L1wb_L2uc_L3wb,
}
