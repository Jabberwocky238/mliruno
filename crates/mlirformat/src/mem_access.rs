//! 访存事实（trait [`MemAccess`]）：op 读 / 写 / 分配 / 释放哪块内存。在 op 定义的 `traits(..)` 里声明，`#[mlir::op]` 把声明
//! 记成数据（[`MemAccess::ITEMS`]，[`MemItem`] 的列表），由 [`MemItem::accesses`] 照它读出（没声明的为"未声明"，见
//! [`MemAccess::mem_access`]）：
//!
//! - `Reads(地址, 值)` / `Writes(地址, 值)`：按"值"的类型大小读 / 写"地址"处。值是 operand 时取它的类型
//!   （`llvm.store` 的 `value`），是结果字段时取字段里的类型（`llvm.load` 的 `res`）；
//! - `Reads(x)` / `Writes(x)`（单参数）：读 / 写 `x` 指向的整个对象。`x` 可以是单个、可选或可变个数的 operand；
//!   只有类型是缓冲区（memref、unranked memref、`!llvm.ptr`）的值才算，张量自动跳过；
//! - `ReadsBytes(地址, 长度)` / `WritesBytes(地址, 长度)`：读 / 写"长度"个字节：长度是整数 operand（`memcpy`）或整数属性
//!   （`memcpy.inline`）；
//! - `Allocates(结果)` / `AllocatesScoped(结果)`（栈上，[`AccessResource::AutomaticAllocationScope`]）/ `Frees(操作数)`；
//! - `ReadsAny` / `WritesAny`：读 / 写不特定位置的内存；`VolatileRead` / `VolatileWrite`：读 / 写易变状态（[`AccessResource::Volatile`]）。
//!   这四项可带一个字段参数：字段成立时才有（同 `Ordered`）；
//! - `Ordered(字段, ..)`：任一字段成立（`bool` 为真、`Option` 为 `Some`）时访问是 volatile / 原子的；
//! - `AliasScopes(所属域, 不重叠域)`：LLVM 的 `alias.scope` / `noalias` 元数据字段。
//!
//! 字段条件表达不了的（riscv `csrrs` 的"rs1 不是 zero 才写"、`affine.dma_*` 的操作数位置靠 map 算）在 op 旁手写 `impl MemAccess`。
//! 只有事实，不做判断：两处访问会不会重叠是 mlirpass 别名分析的事；`NoMemoryEffect`、`HasRecursiveMemoryEffects` 的合并
//! 见 [`crate::Dialects::mem_access`]。

use alloc::vec::Vec;

use mlircontext::{Attribute, IntoStatic, OpId, Part, Slot, SlotArity, Type, ValueId};

use crate::{PropValue, SsaCfg};

/// 读、写、分配还是释放
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    Read,
    Write,
    Alloc,
    Free,
}

/// 访问作用的资源（MLIR `SideEffects::Resource`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccessResource {
    /// 缺省的内存（MLIR `DefaultResource`）
    #[default]
    Memory,
    /// 易变的状态：每次读都可能不同（周期 / 时间 / 指令计数器等）。只读它的 op 结果没人用时可以删，
    /// 但两次读不能合并（CSE / GVN），也不能挪出循环（LICM）
    Volatile,
    /// 自动分配域（MLIR `AutomaticAllocationScopeResource`）：栈上分配，离开所在的域自动释放
    AutomaticAllocationScope,
}

/// 访问的大小
#[derive(Debug, Clone, PartialEq)]
pub enum AccessSize {
    /// 这个类型的大小
    Type(Type<'static>),
    /// 这个整数值给出的字节数
    Bytes(ValueId),
    /// 属性给出的常量字节数（`memcpy.inline` 的 `len`）；属性不是整数时为 `None`（大小不明）
    Fixed(Option<u64>),
    /// 整个对象（memref 操作数、分配 / 释放、不特定位置）
    Whole,
}

impl AccessSize {
    /// 整数属性给出的字节数
    pub fn of_attr(a: &Attribute<'_>) -> Self {
        Self::Fixed(match a {
            Attribute::Int { .. } => a.as_i64().and_then(|v| v.try_into().ok()),
            _ => None,
        })
    }
}

/// 一处访存
#[derive(Debug, Clone, PartialEq)]
pub struct Access {
    pub kind: AccessKind,
    /// 地址（分配时是结果）；`None` 为资源里不特定的位置
    pub addr: Option<ValueId>,
    pub size: AccessSize,
    pub resource: AccessResource,
    /// volatile 或原子：不能合并、删掉、挪动，也不能越过它挪动别的访存
    pub ordered: bool,
    /// 所属的别名域（LLVM `alias.scope`）
    pub alias_scopes: Option<Attribute<'static>>,
    /// 不与之重叠的别名域（LLVM `noalias`）
    pub noalias_scopes: Option<Attribute<'static>>,
    /// 地址上再加的常量字节偏移（机器方言的 `[base, #imm]`）
    pub offset: i64,
}

impl Access {
    fn new(kind: AccessKind, addr: Option<ValueId>, size: AccessSize, resource: AccessResource) -> Self {
        Self { kind, addr, size, resource, ordered: false, alias_scopes: None, noalias_scopes: None, offset: 0 }
    }

    /// 读 `addr` 处 `size`
    pub fn read(addr: ValueId, size: AccessSize) -> Self {
        Self::new(AccessKind::Read, Some(addr), size, AccessResource::Memory)
    }

    /// 写 `addr` 处 `size`
    pub fn write(addr: ValueId, size: AccessSize) -> Self {
        Self::new(AccessKind::Write, Some(addr), size, AccessResource::Memory)
    }

    /// 分配出 `v`（`scoped`：栈上）
    pub fn alloc(v: ValueId, scoped: bool) -> Self {
        let r = if scoped { AccessResource::AutomaticAllocationScope } else { AccessResource::Memory };
        Self::new(AccessKind::Alloc, Some(v), AccessSize::Whole, r)
    }

    /// 释放 `v`
    pub fn free(v: ValueId) -> Self {
        Self::new(AccessKind::Free, Some(v), AccessSize::Whole, AccessResource::Memory)
    }

    /// 读资源 `r` 里不特定的位置
    pub fn read_any(r: AccessResource) -> Self {
        Self::new(AccessKind::Read, None, AccessSize::Whole, r)
    }

    /// 写资源 `r` 里不特定的位置
    pub fn write_any(r: AccessResource) -> Self {
        Self::new(AccessKind::Write, None, AccessSize::Whole, r)
    }

    /// 值的类型是内建的缓冲区（memref、unranked memref、`!llvm.ptr`；方言另登记的见 `Dialects::is_buffer`）：单参数的 `Reads(x)` / `Writes(x)` / `Frees(x)` 只对它们算
    pub fn is_buffer(t: &Type<'_>) -> bool {
        mlircontext::MemRefType::try_from(t).is_ok() || matches!(t, Type::Extended(e) if &*e.name == "llvm.ptr")
    }

    /// 读缺省内存（可以和别的同样的读合并）
    pub fn is_memory_read(&self) -> bool {
        self.kind == AccessKind::Read && self.resource == AccessResource::Memory
    }
}


/// 访存事实：op 的全部访存（声明了就是全部，没有遗漏）
pub trait MemAccess {
    /// `traits(..)` 里声明的访存项（`#[mlir::op]` 按声明生成的数据，槽位下标指 [`Op::SLOTS`](mlircontext::Op::SLOTS)）；
    /// 非空时由 [`MemItem::accesses`] 照它直接从 op 读出访存，不走 [`Self::mem_access`]
    const ITEMS: &'static [MemItem] = &[];
    /// 手写访存（`CustomMemAccess`）的钩子：手写了 [`Self::mem_access`] 的 op 必须同时写 `Some(Self::mem_access)`；
    /// `None` 的 op 注册表不实例化包装，也就不会调到手写的 `mem_access`。**忘了写不报错**，访存悄悄变成"未声明"
    /// （别名分析按什么都可能读写处理）。`#[mlir::op]` 里声明了 `CustomMemAccess` 的，宏在编译期断言它为 `Some`；
    /// 不经宏、整个手写的 op（riscv / x86 的指令等）要自己记得写。
    /// 声明项（[`Self::ITEMS`]）优先于它：两者都有时只用声明项
    const ACCESS: Option<MemAccessFn<Self>> = None;

    /// 手写的访存（`CustomMemAccess`）：声明了访存事实时为 `Some`（`self` 的全部访存）；没声明为 `None`
    /// （未知，由 [`crate::Dialects::mem_access`] 按 trait 位合并）
    fn mem_access(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Access>> {
        let _ = (ssa, op);
        None
    }
}

/// [`MemAccess::ACCESS`] 钩子
pub type MemAccessFn<T> = fn(&T, &SsaCfg<'_>, OpId) -> Option<Vec<Access>>;

/// 结果都没人用时能不能删（[`MemItem::dead_class`]，按声明的访存项在编译期定）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadClass {
    /// 只读（不带条件、不会是 volatile / 原子）或只分配自己的结果：能删
    Yes,
    /// 总会写不特定或确定的位置：不能删
    No,
    /// 取决于 op 的条件字段（volatile、原子序、`*Any` 的条件）或值的类型（单参数的写 / 释放只对缓冲区算）：
    /// 照 [`MemItem::dead_if_unused`] 逐个看
    Depends,
}

/// 一项访存事实：op 的 `traits(..)` 里的同名项（写法见本模块文档），参数是各字段在 [`Op::SLOTS`](mlircontext::Op::SLOTS)
/// 里的下标。字段是 operand、结果还是属性、几个、什么类型，都按槽位表在 [`Self::check`]（编译期）与 [`Self::accesses`] 里定
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemItem {
    Reads(&'static [u8]),
    Writes(&'static [u8]),
    ReadsBytes(&'static [u8]),
    WritesBytes(&'static [u8]),
    Ordered(&'static [u8]),
    AliasScopes(&'static [u8]),
    Allocates(&'static [u8]),
    AllocatesScoped(&'static [u8]),
    Frees(&'static [u8]),
    ReadsAny(&'static [u8]),
    WritesAny(&'static [u8]),
    VolatileRead(&'static [u8]),
    VolatileWrite(&'static [u8]),
}

impl MemItem {
    /// 参数（槽位下标）
    const fn args(self) -> &'static [u8] {
        match self {
            Self::Reads(a) | Self::Writes(a) | Self::ReadsBytes(a) | Self::WritesBytes(a) | Self::Ordered(a) | Self::AliasScopes(a) => a,
            Self::Allocates(a) | Self::AllocatesScoped(a) | Self::Frees(a) | Self::ReadsAny(a) | Self::WritesAny(a) => a,
            Self::VolatileRead(a) | Self::VolatileWrite(a) => a,
        }
    }

    /// 编译期核对 `items` 的参数与槽位表 `slots`（`#[mlir::op]` 生成 `const _: () = MemItem::check(..)`；不合则编译出错）
    pub const fn check(items: &[MemItem], slots: &[Slot]) {
        let mut i = 0;
        while i < items.len() {
            let it = items[i];
            let a = it.args();
            let ok = match it {
                Self::Reads(_) | Self::Writes(_) if a.len() == 1 => is_operand(slots, a[0], false) || is_result(slots, a[0]),
                Self::Reads(_) | Self::Writes(_) => a.len() == 2 && is_operand(slots, a[0], true) && (is_operand(slots, a[1], true) || is_result(slots, a[1])),
                Self::ReadsBytes(_) | Self::WritesBytes(_) => a.len() == 2 && is_operand(slots, a[0], true) && (is_operand(slots, a[1], true) || prop_is(slots, a[1], "Attribute", false)),
                Self::Ordered(_) => all_flags(slots, a),
                Self::AliasScopes(_) => a.len() == 2 && prop_is(slots, a[0], "Attribute", true) && prop_is(slots, a[1], "Attribute", true),
                Self::Allocates(_) | Self::AllocatesScoped(_) => a.len() == 1 && is_result(slots, a[0]),
                Self::Frees(_) => a.len() == 1 && (is_operand(slots, a[0], false) || is_result(slots, a[0])),
                Self::ReadsAny(_) | Self::WritesAny(_) | Self::VolatileRead(_) | Self::VolatileWrite(_) => a.len() <= 1 && all_flags(slots, a),
            };
            assert!(ok, "访存项的字段不对：Reads / Writes(地址: 单个 operand, 值: 单个 operand 或结果) 或 (operand / 单个结果)；ReadsBytes / WritesBytes(地址, 长度: 单个 operand 或 Attribute 属性)；Ordered 与 *Any 的条件要是 bool / Attribute / Option 属性；AliasScopes(Option<Attribute>, Option<Attribute>)；Allocates(单个结果)；Frees(operand 或单个结果)");
            i += 1;
        }
    }

    /// 声明了访存项 `items` 的 op 结果都没人用时能不能删（同 [`Self::accesses`] 读出的访存里没有写、释放、
    /// volatile / 原子，分配都是自己的结果）。没有声明项时为 [`DeadClass::Depends`]（手写或未知，调用方照访存表判）
    pub const fn dead_class(items: &[MemItem]) -> DeadClass {
        if items.is_empty() {
            return DeadClass::Depends;
        }
        let (mut write, mut depends) = (false, false);
        let mut i = 0;
        while i < items.len() {
            match items[i] {
                Self::Writes(a) if a.len() == 2 => write = true,
                Self::WritesBytes(_) => write = true,
                Self::WritesAny(a) | Self::VolatileWrite(a) if a.is_empty() => write = true,
                Self::Writes(_) | Self::Frees(_) | Self::Ordered(_) => depends = true,
                Self::ReadsAny(a) | Self::VolatileRead(a) | Self::WritesAny(a) | Self::VolatileWrite(a) if !a.is_empty() => depends = true,
                _ => {}
            }
            i += 1;
        }
        if write {
            DeadClass::No
        } else if depends {
            DeadClass::Depends
        } else {
            DeadClass::Yes
        }
    }

    /// [`DeadClass::Depends`] 的 op 结果都没人用时能不能删：只求条件字段与要看的值的类型，不分解地址、不拷属性、
    /// 不分配。判断同 [`Self::accesses`] 读出访存再看（有序的访问会另记一次不特定位置的写）；条件字段读不出时为 `None`
    pub fn dead_if_unused(items: &[MemItem], slots: &[Slot], ssa: &SsaCfg<'_>, op: OpId, buffer: &dyn Fn(&Type<'_>) -> bool) -> Option<bool> {
        let data = ssa.op(op).data();
        let slot = |k: u8| &slots[usize::from(k)];
        let raw = |k: u8| data.prop_or_attr(ssa.interners(), slot(k).name);
        let cond = |k: u8| -> Option<bool> {
            let s = slot(k);
            Some(match (s.rust, s.arity) {
                ("bool", _) => <bool as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?,
                ("Attribute", SlotArity::Optional) => <Option<Attribute<'static>> as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?.is_some(),
                (_, SlotArity::Optional) => raw(k).is_some(),
                _ => <Attribute<'static> as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?.is_set(),
            })
        };
        let is_op = |s: &Slot| s.part == Some(Part::Operands);
        let single = slots.iter().filter(|s| is_op(s)).all(|s| s.arity == SlotArity::One);
        let groups = if single { None } else { Some(data.groups(ssa.interners(), Part::Operands, slots, "operandSegmentSizes")?) };
        let operands = |k: u8| -> &[ValueId] {
            let g = slots[..usize::from(k)].iter().filter(|s| is_op(s)).count();
            match &groups {
                None => data.operands().get(g..=g).unwrap_or(&[]),
                Some(r) => &data.operands()[r[g].0..r[g].1],
            }
        };
        let result = |k: u8| ssa.op(op).result(slots[..usize::from(k)].iter().filter(|s| s.part == Some(Part::Results)).count());
        // 单参数的读写 / 释放：只对缓冲区类型的值算
        let any_buffer = |k: u8| -> bool {
            if is_op(slot(k)) { operands(k).iter().any(|&v| buffer(ssa.value(v).ty())) } else { buffer(ssa.value(result(k)).ty()) }
        };
        let ordered = match items.iter().find(|it| matches!(it, Self::Ordered(_))) {
            Some(Self::Ordered(a)) => {
                let mut any = false;
                for &k in *a {
                    any |= cond(k)?;
                }
                any
            }
            _ => false,
        };
        let mut dead = true;
        for it in items {
            match *it {
                Self::Writes(a) if a.len() == 1 => dead &= !any_buffer(a[0]),
                Self::Frees(a) => dead &= !any_buffer(a[0]),
                Self::Writes(_) | Self::WritesBytes(_) => dead = false,
                // 两参数的读带上 ordered
                Self::Reads(a) | Self::ReadsBytes(a) if a.len() == 2 => dead &= !ordered,
                Self::ReadsAny(a) | Self::VolatileRead(a) => {
                    if a.first().map_or(Some(true), |&k| cond(k))? {
                        dead &= !ordered;
                    }
                }
                Self::WritesAny(a) | Self::VolatileWrite(a) => {
                    if a.first().map_or(Some(true), |&k| cond(k))? {
                        dead = false;
                    }
                }
                _ => {}
            }
        }
        Some(dead)
    }

    /// 按访存项 `items` 与槽位表 `slots`，从 `op` 本身读出它的访存；访问的先后为 Reads、Writes、ReadsBytes、WritesBytes、
    /// 分配、释放、ReadsAny、WritesAny、VolatileRead、VolatileWrite（只看第一个 `Ordered` / `AliasScopes`）。
    /// op 的分组或属性读不出（不合槽位表）为 `None`
    pub fn accesses(items: &[MemItem], slots: &[Slot], ssa: &SsaCfg<'_>, op: OpId, buffer: &dyn Fn(&Type<'_>) -> bool) -> Option<Vec<Access>> {
        let data = ssa.op(op).data();
        let slot = |k: u8| &slots[usize::from(k)];
        let raw = |k: u8| data.prop_or_attr(ssa.interners(), slot(k).name);
        // 条件字段"成立"：按字段类型读出的值（`bool` 为真、`Option` 为 `Some`、`Attribute` 为 `i1` 真）
        let cond = |k: u8| -> Option<bool> {
            let s = slot(k);
            Some(match (s.rust, s.arity) {
                ("bool", _) => <bool as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?,
                ("Attribute", SlotArity::Optional) => <Option<Attribute<'static>> as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?.is_some(),
                (_, SlotArity::Optional) => raw(k).is_some(),
                _ => <Attribute<'static> as PropValue>::from_attr(ssa.interners(), raw(k), s).ok()?.is_set(),
            })
        };
        // operand 槽 `k` 的值：都是单个时第几个就在第几位，否则按分组
        let is_op = |s: &Slot| s.part == Some(Part::Operands);
        let single = slots.iter().filter(|s| is_op(s)).all(|s| s.arity == SlotArity::One);
        if single && data.operands().len() != slots.iter().filter(|s| is_op(s)).count() {
            return None;
        }
        let groups = if single { None } else { Some(data.groups(ssa.interners(), Part::Operands, slots, "operandSegmentSizes")?) };
        let operands = |k: u8| -> &[ValueId] {
            let g = slots[..usize::from(k)].iter().filter(|s| is_op(s)).count();
            match &groups {
                None => &data.operands()[g..=g],
                Some(r) => &data.operands()[r[g].0..r[g].1],
            }
        };
        // 结果槽 `k` 是第几个结果（之前的结果槽都是单个）
        let result = |k: u8| ssa.op(op).result(slots[..usize::from(k)].iter().filter(|s| s.part == Some(Part::Results)).count());
        let vals = |k: u8| -> Vec<ValueId> { if is_op(slot(k)) { operands(k).to_vec() } else { alloc::vec![result(k)] } };
        // 同种（判别值相同）的项：`kind` 是该种的一个样本
        let same = |it: &MemItem, kind: &MemItem| core::mem::discriminant(it) == core::mem::discriminant(kind);
        let first = |kind: MemItem| items.iter().find(|it| same(it, &kind)).map(|it| it.args());
        let ordered = match first(MemItem::Ordered(&[])) {
            Some(a) => a.iter().map(|&k| cond(k)).collect::<Option<Vec<bool>>>()?.contains(&true),
            None => false,
        };
        let (scopes, noalias) = match first(MemItem::AliasScopes(&[])) {
            Some(&[a, b]) => (
                <Option<Attribute<'static>> as PropValue>::from_attr(ssa.interners(), raw(a), slot(a)).ok()?,
                <Option<Attribute<'static>> as PropValue>::from_attr(ssa.interners(), raw(b), slot(b)).ok()?,
            ),
            _ => (None, None),
        };
        let mut out = Vec::new();
        let of = |kind: MemItem| items.iter().filter(move |it| same(it, &kind)).map(|it| it.args());
        for (kind, write, bytes) in [(MemItem::Reads(&[]), false, false), (MemItem::Writes(&[]), true, false), (MemItem::ReadsBytes(&[]), false, true), (MemItem::WritesBytes(&[]), true, true)] {
            for a in of(kind) {
                let make = |addr, size| if write { Access::write(addr, size) } else { Access::read(addr, size) };
                // 单参数：整个对象，只算缓冲区类型的值
                if let ([x], false) = (a, bytes) {
                    for v in vals(*x) {
                        if buffer(ssa.value(v).ty()) {
                            out.push(make(v, AccessSize::Whole));
                        }
                    }
                    continue;
                }
                let &[addr, what] = a else { return None };
                let size = match (bytes, slot(what).part) {
                    (true, None) => AccessSize::of_attr(&<Attribute<'static> as PropValue>::from_attr(ssa.interners(), raw(what), slot(what)).ok()?),
                    (true, _) => AccessSize::Bytes(*operands(what).first()?),
                    (false, Some(Part::Results)) => AccessSize::Type(ssa.value(result(what)).ty().clone().into_static()),
                    (false, _) => AccessSize::Type(ssa.value(*operands(what).first()?).ty().clone().into_static()),
                };
                out.push(Access { ordered, alias_scopes: scopes.clone(), noalias_scopes: noalias.clone(), ..make(*operands(addr).first()?, size) });
            }
        }
        for a in of(MemItem::Allocates(&[])) {
            out.push(Access::alloc(result(*a.first()?), false));
        }
        for a in of(MemItem::AllocatesScoped(&[])) {
            out.push(Access::alloc(result(*a.first()?), true));
        }
        for a in of(MemItem::Frees(&[])) {
            for v in vals(*a.first()?) {
                if buffer(ssa.value(v).ty()) {
                    out.push(Access::free(v));
                }
            }
        }
        let any = [
            (MemItem::ReadsAny(&[]), false, AccessResource::Memory),
            (MemItem::WritesAny(&[]), true, AccessResource::Memory),
            (MemItem::VolatileRead(&[]), false, AccessResource::Volatile),
            (MemItem::VolatileWrite(&[]), true, AccessResource::Volatile),
        ];
        for (kind, write, r) in any {
            for a in of(kind) {
                if a.first().map_or(Some(true), |&k| cond(k))? {
                    out.push(Access { ordered, ..if write { Access::write_any(r) } else { Access::read_any(r) } });
                }
            }
        }
        Some(out)
    }
}

/// 槽 `k` 是 operand（`one`：且恰一个）
const fn is_operand(slots: &[Slot], k: u8, one: bool) -> bool {
    let s = &slots[k as usize];
    matches!(s.part, Some(Part::Operands)) && (!one || matches!(s.arity, SlotArity::One))
}

/// 槽 `k` 是单个结果
const fn is_result(slots: &[Slot], k: u8) -> bool {
    let s = &slots[k as usize];
    matches!(s.part, Some(Part::Results)) && matches!(s.arity, SlotArity::One)
}

/// 槽 `k` 是 Rust 类型为 `rust` 的属性（`optional`：`Option<..>`）
const fn prop_is(slots: &[Slot], k: u8, rust: &str, optional: bool) -> bool {
    let s = &slots[k as usize];
    s.part.is_none() && str_eq(s.rust, rust) && matches!(s.arity, SlotArity::Optional) == optional
}

/// 各槽都是能当条件的属性：`bool`、`Attribute`、`Option<..>`
const fn all_flags(slots: &[Slot], ks: &[u8]) -> bool {
    let mut i = 0;
    while i < ks.len() {
        let s = &slots[ks[i] as usize];
        if !(s.part.is_none() && (str_eq(s.rust, "bool") || str_eq(s.rust, "Attribute") || matches!(s.arity, SlotArity::Optional))) {
            return false;
        }
        i += 1;
    }
    true
}

const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

/// `Ordered(..)` 等条件里 `Attribute` 字段的"成立"：`i1` 属性为 `true`
trait OrderedFlag {
    fn is_set(&self) -> bool;
}

impl OrderedFlag for Attribute<'_> {
    fn is_set(&self) -> bool {
        match self {
            Attribute::Bool(b) => *b,
            Attribute::Int { .. } => self.as_bool() != Some(false),
            _ => true,
        }
    }
}
