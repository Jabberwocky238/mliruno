use alloc::vec::Vec;


use crate::mlir;
use crate::dialects::dlti::DlEntry;

/// `#dlti.map<键 = 值, ..>`
#[mlir::attr(
    "dlti.map",
    format = "`<` dl_entries($entries) `>`"
)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DltiMap {
    pub entries: Vec<DlEntry>,
}
