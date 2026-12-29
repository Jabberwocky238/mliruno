use alloc::vec::Vec;


use crate::mlir;
use crate::dialects::dlti::DlEntry;

/// 一个设备 `#dlti.target_device_spec<键 = 值, ..>`
#[mlir::attr(
    "dlti.target_device_spec",
    format = "`<` dl_entries($entries) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetDeviceSpec {
    pub entries: Vec<DlEntry>,
}
