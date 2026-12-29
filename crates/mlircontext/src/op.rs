use crate::{Interners, Operation, OperationState, Slot, TraitNameType};

/// 结构化的 op：一个 `#[derive(Default)]`、字段 `pub` 的结构体，与无类型的 [`Operation`] 互转。
pub trait Op: Default {
    /// op 名，不含方言前缀（`arith.addi` 的 `addi`）。
    const NAME: &str;
    /// 所属方言的命名空间（`arith.addi` 的 `arith`）。
    const DIALECT: &str;
    /// region 是否与外部隔离（MLIR 的 `IsolatedFromAbove`）：custom 形式打印时值编号在此重新开始。
    const ISOLATED_FROM_ABOVE: bool = false;
    /// region 内 op 的默认方言（MLIR 的 `getDefaultDialect`）：其中的 op 可省略这一前缀。
    const DEFAULT_DIALECT: &str = "";
    /// op 的 trait 名（[`Traits`](crate::Traits) 的常量）；[`Context`](crate::Context) 按它们建位图。
    const TRAITS: &[&TraitNameType] = &[];
    /// 槽位表：每个字段一项，按字段次序（[`Slot`]）。`#[mlir::op]` 生成；手写的 op 可以不给。
    const SLOTS: &'static [Slot] = &[];
    /// 有没有 operand / 结果分段属性（`operandSegmentSizes` / `resultSegmentSizes`）：有的话存在 properties 的末尾
    /// （见 [`Slot::prop_names`]）。`#[mlir::op]` 按可变组个数与 `SameVariadic*` 算
    const SEGMENTS: [bool; 2] = [false, false];
    /// 字节码里的指令编号（宏参数 `opcode = N`）：按编号编码的方言（CalVX 的 `.cvxo`）用；没有为 `None`。
    const OPCODE: Option<u32> = None;

    /// 从无类型的 `op` 取出；不是本 op 或分组不合为 `None`
    fn from_op(op: &Operation, itn: &Interners) -> Option<Self>;

    /// 建成 op 所需的各分组、properties 与属性，与 [`from_op`](Op::from_op) 成对
    fn state(&self, itn: &Interners) -> OperationState;
}
