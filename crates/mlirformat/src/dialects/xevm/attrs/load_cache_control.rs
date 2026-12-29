use crate::mlir;

/// 上游 `LoadCacheControl`：`#xevm.load_cache_control<Use_Default>`
#[mlir::attr(
    "xevm.load_cache_control",
    format = "`<` $value `>`"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum LoadCacheControl {
    Use_Default,
    L1uc_L2uc_L3uc,
    L1uc_L2uc_L3c,
    L1uc_L2c_L3uc,
    L1uc_L2c_L3c,
    L1c_L2uc_L3uc,
    L1c_L2uc_L3c,
    L1c_L2c_L3uc,
    L1c_L2c_L3c,
    L1s_L2uc_L3uc,
    L1s_L2uc_L3c,
    L1s_L2c_L3uc,
    L1s_L2c_L3c,
    ir,
}
