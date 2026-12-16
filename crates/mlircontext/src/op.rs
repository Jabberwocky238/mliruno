use crate::{Interners, Operation, OperationState, Slot};

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，
/// 必须能从无类型的 [`Operation`] 转换而来（不匹配则失败，见 [`from_op`](Op::from_op)）。
pub trait Op<'a>: Default {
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
    /// custom 形式下是否给结果起自己的名字（MLIR 的 `getAsmResultNames`，即 IRPrint 覆盖了 `result_names`）。
    /// 为 `false` 时打印器不必为取名字把 op 转成结构体；覆盖了 `result_names` 的 op 必须设为 `true`。
    const CUSTOM_RESULT_NAMES: bool = false;
    /// 槽位表：每个字段一项，按字段次序（[`Slot`]）。`#[mlir::op]` 生成；手写的 op 可以不给。
    const SLOTS: &'static [Slot] = &[];
    /// 字节码里的指令编号（宏参数 `opcode = N`）：按编号编码的方言（CalVX 的 `.cvxo`）用；没有为 `None`。
    const OPCODE: Option<u32> = None;

    /// 写回：本结构体建成 op 所需的各分组（operand、结果类型、successor、region 个数）、properties 与属性。
    /// 与 [`from_op`](Op::from_op) 成对。
    fn state(&self) -> OperationState<'a>;

    /// 从无类型的 `op` 转换而来（不是本 op 或分组不合则失败）；结果类型经 `itn` 取结构。
    fn from_op(op: &Operation<'a>, itn: &Interners) -> Result<Self, ()>;
}
