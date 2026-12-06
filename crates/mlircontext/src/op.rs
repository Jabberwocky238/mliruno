use crate::{Operation, OperationState};

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，
/// 必须能从无类型的 [`Operation`] 转换而来（不匹配则失败）。
pub trait Op<'a>: Default + for<'o> TryFrom<&'o Operation<'a>> {
    /// op 名，不含方言前缀（`arith.addi` 的 `addi`）。
    const NAME: &str;
    /// 所属方言的命名空间（`arith.addi` 的 `arith`）。
    const DIALECT: &str;
    /// region 是否与外部隔离（MLIR 的 `IsolatedFromAbove`）：custom 形式打印时值编号在此重新开始。
    const ISOLATED_FROM_ABOVE: bool = false;
    /// region 内 op 的默认方言（MLIR 的 `getDefaultDialect`）：其中的 op 可省略这一前缀。
    const DEFAULT_DIALECT: &str = "";
    /// op 的 trait 名（[`Traits`](crate::Traits) 的常量）；[`Context`](crate::Context) 按它们建位图。
    const TRAITS: &[&str] = &[];

    /// 写回：本结构体建成 op 所需的各分组（operand、结果类型、successor、region 个数）、properties 与属性。
    /// 与 `TryFrom<&Operation>` 成对。
    fn state(&self) -> OperationState<'a>;
}
