//! `#[mlir::op]` 生成的代码调用的公共部分：几千个 op 各写一行调用，不各抄一份。

use crate::{Attribute, Interners, OpId, Operation, Part, PropValue, Slot, SlotArity, SsaCfg, ValueId};

/// 分组字段（operand / 结果 / successor / region）的槽
#[doc(hidden)]
pub const fn group_slot(part: Part, name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
    Slot { part: Some(part), arity, rust, ..Slot::prop(name) }
}

/// 没有另写写法（方言、缺省值、整数类型等）的属性槽
#[doc(hidden)]
pub const fn attr_slot(name: &'static str, arity: SlotArity, rust: &'static str) -> Slot {
    Slot { arity, rust, ..Slot::prop(name) }
}

/// `part` 的 `N` 组各自的区间：自带的分组个数对得上（通常如此）就直接累加，不收集各组个数、不按名字找分段属性
#[doc(hidden)]
#[inline]
pub fn field_groups<const N: usize>(op: &Operation<'_>, itn: &Interners, part: Part, slots: &[Slot], segments: &str) -> Option<[(usize, usize); N]> {
    let sizes = op.group_sizes(part);
    if sizes.len() == N {
        let mut at = 0;
        return Some(core::array::from_fn(|k| {
            let start = at;
            at += sizes[k] as usize;
            (start, at)
        }));
    }
    let groups = op.groups(itn, part, slots, segments)?;
    Some(core::array::from_fn(|k| groups[k]))
}

/// 一个 operand 字段：`name` 这种 op 的 `groups` 组里的第 `at` 组
#[doc(hidden)]
#[derive(Clone, Copy)]
pub struct OperandField {
    name: &'static str,
    at: usize,
    /// 组数与槽位表；每组都恰一个时没有：第 `at` 组就在第 `at` 位
    groups: Option<(usize, &'static [Slot])>,
}

impl OperandField {
    pub const fn single(name: &'static str, at: usize) -> Self {
        Self { name, at, groups: None }
    }

    pub const fn grouped(name: &'static str, at: usize, groups: usize, slots: &'static [Slot]) -> Self {
        Self { name, at, groups: Some((groups, slots)) }
    }

    /// 这一组的值；`op` 不是这种 op 时为 `None`
    #[inline]
    pub fn all<'s>(self, ssa: &'s SsaCfg<'_>, op: OpId) -> Option<&'s [ValueId]> {
        let o = named(ssa, op, self.name)?;
        let (start, end) = match self.groups {
            None => (self.at, self.at + 1),
            Some((n, slots)) => {
                let sizes = o.group_sizes(Part::Operands);
                if sizes.len() == n {
                    let start = sizes[..self.at].iter().map(|&x| x as usize).sum::<usize>();
                    (start, start + sizes[self.at] as usize)
                } else {
                    o.groups(ssa.interners(), Part::Operands, slots, "operandSegmentSizes")?[self.at]
                }
            }
        };
        o.operands().get(start..end)
    }

    #[inline]
    pub fn one(self, ssa: &SsaCfg<'_>, op: OpId) -> Option<ValueId> {
        match self.all(ssa, op)? {
            [v] => Some(*v),
            _ => None,
        }
    }

    #[inline]
    pub fn optional(self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Option<ValueId>> {
        self.all(ssa, op).map(|v| v.first().copied())
    }
}

#[inline]
fn named<'s, 'a>(ssa: &'s SsaCfg<'a>, op: OpId, name: &str) -> Option<&'s Operation<'a>> {
    let o = ssa.op(op).data();
    (&**o.name() == name).then_some(o)
}

/// 开关字段：第 `at` 个 property；缺席时看名为 `attr` 的可丢弃属性
#[doc(hidden)]
#[inline]
pub fn flag_field(ssa: &SsaCfg<'_>, op: OpId, name: &str, at: usize, attr: &str, slot: &Slot) -> Option<bool> {
    let o = named(ssa, op, name)?;
    let itn = ssa.interners();
    let value = match o.prop_at(at) {
        Some(a) => Some(itn.legacy_attr(a)),
        None => o.attr(itn, attr),
    };
    <bool as PropValue>::from_attr(itn, value, slot).ok()
}

/// 原样存属性的字段：第 `at` 个 property，借驻留表里的
#[doc(hidden)]
#[inline]
pub fn attr_field<'s>(ssa: &'s SsaCfg<'_>, op: OpId, name: &str, at: usize) -> Option<&'s Attribute<'static>> {
    named(ssa, op, name)?.prop_at(at).map(|a| ssa.interners().legacy_attr(a))
}
