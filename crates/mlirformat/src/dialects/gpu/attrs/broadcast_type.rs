use crate::mlir;

/// 子组广播的来源
#[mlir::attr(
    "gpu.broadcast",
    format = "$value"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum BroadcastType {
    first_active_lane,
    specific_lane,
}
