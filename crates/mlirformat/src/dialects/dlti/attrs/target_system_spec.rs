use alloc::vec::Vec;


use crate::mlir;
use crate::dialects::dlti::DlEntry;

/// 整个系统 `#dlti.target_system_spec<"CPU" = #dlti.target_device_spec<..>, ..>`
#[mlir::attr(
    "dlti.target_system_spec",
    format = "`<` dl_entries($entries) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TargetSystemSpec {
    pub entries: Vec<DlEntry>,
}
