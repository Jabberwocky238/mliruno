use crate::Operation;

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，
/// 必须能从无类型的 [`Operation`] 转换而来（不匹配则失败）。
pub trait Op: Default + for<'o> TryFrom<&'o Operation> {
    /// 完整 op 名（`dialect.op`）。
    const NAME: &str;
}
