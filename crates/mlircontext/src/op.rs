use crate::Operation;

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，
/// 必须能从无类型的 [`Operation`] 转换而来（不匹配则失败）。
pub trait Op<'a>: Default + for<'o> TryFrom<&'o Operation<'a>> {
    /// op 名，不含方言前缀（`arith.addi` 的 `addi`）。
    const NAME: &str;
    /// 所属方言的命名空间（`arith.addi` 的 `arith`）。
    const DIALECT: &str;
}
