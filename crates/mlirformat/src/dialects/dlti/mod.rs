//! dlti 方言（数据布局与目标描述）：只有属性，没有 op。



use crate::mlir;

mod attrs;
pub use attrs::{DlEntry, DlSpec, DltiMap, TargetDeviceSpec, TargetSystemSpec};

#[mlir::dialect(
    "dlti",
    attrs(
        DlEntry,
        DlSpec,
        DltiMap,
        TargetDeviceSpec,
        TargetSystemSpec
    )
)]
pub struct DltiDialect;

impl DltiDialect {
    /// 本方言没有 op，登记的只有属性
    pub fn all() -> Self {
        Self::default()
    }
}
