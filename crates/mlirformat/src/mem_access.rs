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

    /// 值的类型是缓冲区（memref、unranked memref、`!llvm.ptr`）：单参数的 `Reads(x)` / `Writes(x)` / `Frees(x)` 只对它们算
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

    /// 手写的访存（`CustomMemAccess`）：声明了访存事实时为 `Some`（`self` 的全部访存）；没声明为 `None`
    /// （未知，由 [`crate::Dialects::mem_access`] 按 trait 位合并）
    fn mem_access(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Access>> {
        let _ = (ssa, op);
        None
    }
}

/// 访存项里引用的一组值：operand 字段（槽位下标，单个 / 可选 / 可变个数）或第几个结果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemVals {
    Operands(u8),
    Result(u8),
}

/// `Reads(地址, 值)` 等的大小
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemSize {
    /// 单个 operand（槽位下标）的类型
    OperandType(u8),
    /// 第几个结果的类型
    ResultType(u8),
    /// 整数 operand（槽位下标）给出的字节数
    Bytes(u8),
    /// 整数属性（槽位下标，字段是 `Attribute`）给出的字节数
    BytesAttr(u8),
}

/// 条件字段（属性槽下标）与字段的类型：成立的判法同字段读出来的值（`bool` 为真、`Option` 为 `Some`、`i1` 属性为 `true`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemCond {
    /// `bool` 字段
    Flag(u8),
    /// `Option<枚举>` 字段：有就成立
    Present(u8),
    /// `Attribute` 字段：按值
    Value(u8),
}

/// 一项访存事实（op 的 `traits(..)` 里的 `Reads(..)`、`Ordered(..)` 等，写法见本模块文档）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemItem {
    /// `Reads(x)` / `Writes(x)`：`x` 里每个缓冲区类型的值整个读 / 写
    Whole { vals: MemVals, write: bool },
    /// `Reads(地址, 值)` / `Writes(..)` / `ReadsBytes(地址, 长度)` / `WritesBytes(..)`：地址是单个 operand（槽位下标）
    At { addr: u8, size: MemSize, write: bool },
    /// `Allocates(结果)` / `AllocatesScoped(结果)`：第几个结果
    Alloc { result: u8, scoped: bool },
    /// `Frees(x)`
    Free(MemVals),
    /// `ReadsAny` / `WritesAny` / `VolatileRead` / `VolatileWrite`，可带一个条件
    Any { write: bool, volatile: bool, cond: Option<MemCond> },
    /// `Ordered(字段, ..)` 的一个字段：任一成立时 `At` / `Any` 的访问是 volatile / 原子的
    Ordered(MemCond),
    /// `AliasScopes(所属域, 不重叠域)`：两个 `Option<Attribute>` 属性槽
    AliasScopes { scopes: u8, noalias: u8 },
}

impl MemItem {
    /// 按访存项 `items` 与槽位表 `slots`，从 `op` 本身读出它的访存（与 `#[mlir::op]` 早先为每个 op 生成的实现逐项相同）；
    /// op 的分组或属性读不出（不合槽位表）为 `None`
    pub fn accesses(items: &[MemItem], slots: &[Slot], ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Access>> {
        let data = ssa.op(op).data();
        let unit = Attribute::Unit;
        let raw = |k: u8| data.prop_or_attr_ref(slots[usize::from(k)].name, &unit);
        let cond = |c: MemCond| -> Option<bool> {
            Some(match c {
                MemCond::Flag(k) => <bool as PropValue>::from_attr(raw(k), &slots[usize::from(k)]).ok()?,
                MemCond::Present(k) => raw(k).is_some(),
                MemCond::Value(k) => <Attribute<'static> as PropValue>::from_attr(raw(k), &slots[usize::from(k)]).ok()?.is_set(),
            })
        };
        // operand 槽 `k` 的值：都是单个时第几个就在第几位，否则按分组
        let single = slots.iter().filter(|s| s.part == Some(Part::Operands)).all(|s| s.arity == SlotArity::One);
        let n_operand_slots = slots.iter().filter(|s| s.part == Some(Part::Operands)).count();
        if single && data.operands().len() != n_operand_slots {
            return None;
        }
        let groups = if single { None } else { Some(data.groups(Part::Operands, slots, "operandSegmentSizes")?) };
        let operands = |k: u8| -> &[ValueId] {
            let g = slots[..usize::from(k)].iter().filter(|s| s.part == Some(Part::Operands)).count();
            match &groups {
                None => &data.operands()[g..=g],
                Some(r) => &data.operands()[r[g].0..r[g].1],
            }
        };
        let vals = |v: MemVals| -> Vec<ValueId> {
            match v {
                MemVals::Operands(k) => operands(k).to_vec(),
                MemVals::Result(i) => alloc::vec![ssa.op(op).result(usize::from(i))],
            }
        };
        let mut ordered = false;
        let (mut scopes, mut noalias) = (None, None);
        for &it in items {
            match it {
                MemItem::Ordered(c) => ordered |= cond(c)?,
                MemItem::AliasScopes { scopes: a, noalias: b } => {
                    scopes = <Option<Attribute<'static>> as PropValue>::from_attr(raw(a), &slots[usize::from(a)]).ok()?;
                    noalias = <Option<Attribute<'static>> as PropValue>::from_attr(raw(b), &slots[usize::from(b)]).ok()?;
                }
                _ => {}
            }
        }
        let mut out = Vec::new();
        for &it in items {
            match it {
                MemItem::Whole { vals: v, write } => {
                    for x in vals(v) {
                        if Access::is_buffer(ssa.value(x).ty()) {
                            out.push(if write { Access::write(x, AccessSize::Whole) } else { Access::read(x, AccessSize::Whole) });
                        }
                    }
                }
                MemItem::At { addr, size, write } => {
                    let addr = *operands(addr).first()?;
                    let size = match size {
                        MemSize::OperandType(k) => AccessSize::Type(ssa.value(*operands(k).first()?).ty().clone().into_static()),
                        MemSize::ResultType(i) => AccessSize::Type(ssa.value(ssa.op(op).result(usize::from(i))).ty().clone().into_static()),
                        MemSize::Bytes(k) => AccessSize::Bytes(*operands(k).first()?),
                        MemSize::BytesAttr(k) => AccessSize::of_attr(&<Attribute<'static> as PropValue>::from_attr(raw(k), &slots[usize::from(k)]).ok()?),
                    };
                    let base = if write { Access::write(addr, size) } else { Access::read(addr, size) };
                    out.push(Access { ordered, alias_scopes: scopes.clone(), noalias_scopes: noalias.clone(), ..base });
                }
                MemItem::Alloc { result, scoped } => out.push(Access::alloc(ssa.op(op).result(usize::from(result)), scoped)),
                MemItem::Free(v) => {
                    for x in vals(v) {
                        if Access::is_buffer(ssa.value(x).ty()) {
                            out.push(Access::free(x));
                        }
                    }
                }
                MemItem::Any { write, volatile, cond: c } => {
                    if c.map_or(Some(true), cond)? {
                        let r = if volatile { AccessResource::Volatile } else { AccessResource::Memory };
                        out.push(Access { ordered, ..if write { Access::write_any(r) } else { Access::read_any(r) } });
                    }
                }
                MemItem::Ordered(_) | MemItem::AliasScopes { .. } => {}
            }
        }
        Some(out)
    }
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
