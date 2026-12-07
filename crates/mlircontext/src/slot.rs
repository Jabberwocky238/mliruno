//! op 的槽位表：结构化 op 每个字段一项（[`Op::SLOTS`](crate::Op::SLOTS)），由 `#[mlir::op]` 生成。
//!
//! 运行时据此知道一个 op 的 operand / 结果 / successor / region 各分组的名字与个数（One / Optional / Variadic），
//! 以及每个属性槽的名字与写法提示：不必为每个 op 手写读写，就能按槽通用地编解码（如 CalVX 的 `.cvx` / `.cvxo`）。

/// 槽的角色
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotRole {
    Operand,
    Result,
    Successor,
    Region,
    /// 属性 / property
    Prop,
}

/// 槽里有几个
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlotArity {
    /// 恰一个
    One,
    /// 零或一个（`Option<..>` 字段；属性槽：可缺的属性，单元属性也算）
    Optional,
    /// 任意个（`Vec<..>` 字段）
    Variadic,
}

/// 一个槽（字段）：角色、名字（格式与 IR 里的名字，`#[name = ".."]` 改过的照改后的）、个数，属性槽另带写法提示。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub role: SlotRole,
    pub name: &'static str,
    pub arity: SlotArity,
    /// 属性槽：`#[attr(int = "i32")]` 的整数类型
    pub int: Option<&'static str>,
    /// 属性槽：`#[attr(dense = "i64")]` 的元素类型
    pub dense: Option<&'static str>,
    /// 属性槽：`#[attr(dialect = "..")]` 的方言属性名
    pub dialect: Option<&'static str>,
    /// 属性槽：符号引用（`#[attr(symbol)]`）
    pub symbol: bool,
    /// 属性槽：字段的 Rust 类型名的最后一段（`bool`、`String`、`Type`、`Attribute`、枚举名等），区分单元 / 字符串 / 类型属性
    pub rust: &'static str,
}

impl Slot {
    /// 本角色的槽，按字段次序
    pub fn of(slots: &'static [Slot], role: SlotRole) -> impl Iterator<Item = &'static Slot> {
        slots.iter().filter(move |s| s.role == role)
    }
}
