//! op 的槽位表：结构化 op 每个字段一项（[`Op::SLOTS`](crate::Op::SLOTS)），由 `#[mlir::op]` 生成。
//!
//! 运行时据此知道一个 op 的 operand / 结果 / successor / region 各分组的名字与个数（One / Optional / Variadic），
//! 以及每个属性槽的名字与写法：[`Op::from_op`](crate::Op::from_op) 按它分组（[`Operation::groups`](crate::Operation::groups)），
//! 属性字段的读写按它取写法（mlirformat 的 `PropValue`）；不必为每个 op 手写读写，就能按槽通用地编解码（如 CalVX 的
//! `.cvx` / `.cvxo`）。

use core::hash::{Hash, Hasher};

use crate::{Interners, Part, Signedness, Ty, TypeData};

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

/// 一个槽（字段）：所属分组（`None` 为属性）、名字（格式与 IR 里的名字，`#[name = ".."]` 改过的照改后的）、个数；
/// 属性槽另带写法（`#[attr(..)]` 的各项）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    /// operand / 结果 / successor / region；属性为 `None`
    pub part: Option<Part>,
    pub name: &'static str,
    pub arity: SlotArity,
    /// 方言属性（`arith.fastmath`）：custom 形式只写 `<..>` 部分
    pub dialect: Option<&'static str>,
    /// 缺省值：方言属性写 `<..>` 部分（枚举可只写关键字），整数写数字
    pub default: Option<&'static str>,
    /// 方言属性缺省值的完整 `<..>` 体（宏按 `dialect` 与 `default` 预先拼好）
    pub default_body: Option<&'static str>,
    /// 枚举 / 整数属性在通用格式里的整数类型（`i32`、`i64`）
    pub int: Option<&'static str>,
    /// 符号名：custom 形式写 `@name`，通用格式里是字符串
    pub symbol: bool,
    /// 整数数组属性（`dense = "i64"`）：custom 形式写 `[1, 0]`，通用格式是 `array<i64: 1, 0>`
    pub dense: Option<&'static str>,
    /// 字段的 Rust 类型名的最后一段（`bool`、`String`、`Type`、`Attribute`、枚举名等）：区分单元 / 字符串 / 类型属性
    pub rust: &'static str,
}

impl Slot {
    /// properties 的名字，按存的次序：槽位表 `slots` 里的各属性槽，再是分段属性（`segs`：有没有 operand / 结果分段）
    pub fn prop_names(slots: &'static [Slot], segs: [bool; 2]) -> impl Iterator<Item = &'static str> {
        slots
            .iter()
            .filter(|s| s.part.is_none())
            .map(|s| s.name)
            .chain(segs[0].then_some("operandSegmentSizes"))
            .chain(segs[1].then_some("resultSegmentSizes"))
    }

    /// 名为 `name` 的 property 在存储里的序号（同 [`Self::prop_names`] 的次序）
    pub fn prop_index(slots: &'static [Slot], segs: [bool; 2], name: &str) -> Option<usize> {
        Self::prop_names(slots, segs).position(|n| n == name)
    }

    /// 只有名字的属性槽（手写的读写用）
    pub const fn prop(name: &'static str) -> Self {
        Self { part: None, name, arity: SlotArity::One, dialect: None, default: None, default_body: None, int: None, symbol: false, dense: None, rust: "" }
    }

    /// `int` 的类型（`i32`、`ui8`、`index`）；没有或写法不对为 `None`
    pub fn int_type(&self, itn: &Interners) -> Option<Ty> {
        let t = self.int?;
        if t == "index" {
            return Some(Ty::INDEX);
        }
        let (signedness, w) = if let Some(w) = t.strip_prefix("ui") {
            (Signedness::Unsigned, w)
        } else if let Some(w) = t.strip_prefix("si") {
            (Signedness::Signed, w)
        } else {
            (Signedness::Signless, t.strip_prefix('i')?)
        };
        Some(itn.ty(TypeData::Integer { signedness, width: w.parse().ok()? }))
    }
}

/// 一种 op 的槽位表，按注册编号登记（[`Interners::declare_slots`]）：properties 按槽位次序只存值，名字从这里取
#[derive(Debug)]
pub struct KindSlots {
    kind: u32,
    slots: &'static [Slot],
    segs: [bool; 2],
}

/// 只按编号比较、入哈希（与按编号查的键 `u32` 同哈希）
impl Hash for KindSlots {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.kind.hash(h);
    }
}

impl PartialEq for KindSlots {
    fn eq(&self, o: &Self) -> bool {
        self.kind == o.kind
    }
}

impl Eq for KindSlots {}

impl KindSlots {
    pub(crate) fn new(kind: u32, slots: &'static [Slot], segs: [bool; 2]) -> Self {
        Self { kind, slots, segs }
    }

    pub(crate) fn kind(&self) -> u32 {
        self.kind
    }

    /// 槽位表
    pub fn slots(&self) -> &'static [Slot] {
        self.slots
    }

    /// properties 的名字，按存的次序：各 property 槽，再是分段属性（有的话）
    pub fn prop_names(&self) -> impl Iterator<Item = &'static str> + '_ {
        Slot::prop_names(self.slots, self.segs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_types() {
        let itn = Interners::default();
        let of = |int| Slot { int, ..Slot::prop("x") }.int_type(&itn);
        assert_eq!((of(Some("i32")), of(Some("index"))), (Some(Ty::I32), Some(Ty::INDEX)));
        assert_eq!(of(Some("ui8")).map(|t| itn.ty_data(t).clone()), Some(TypeData::Integer { signedness: Signedness::Unsigned, width: 8 }));
        assert_eq!((of(None), of(Some("f32")), of(Some("i"))), (None, None, None));
    }
}
