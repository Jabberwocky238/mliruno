//! 访存事实（trait [`MemAccess`]）：op 读 / 写 / 分配 / 释放哪块内存。在 op 定义的 `traits(..)` 里声明，`#[mlir::op]` 生成实现
//! （每个 op 都有实现；没声明的为"未声明"，见 [`MemAccess::mem_access`]）：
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

use mlircontext::{Attribute, OpId, Type, ValueId};

use crate::SsaCfg;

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
    /// 声明了访存事实时为 `Some`（`self` 的全部访存）；没声明为 `None`（未知，由 [`crate::Dialects::mem_access`] 按 trait 位合并）
    fn mem_access(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<Vec<Access>> {
        let _ = (ssa, op);
        None
    }
}

/// `Ordered(..)` 等条件里字段的"成立"：`bool` 为真、`Option` 为 `Some`、`i1` 属性为 `true`
pub trait OrderedFlag {
    fn is_set(&self) -> bool;
}

impl OrderedFlag for bool {
    fn is_set(&self) -> bool {
        *self
    }
}

impl<T> OrderedFlag for Option<T> {
    fn is_set(&self) -> bool {
        self.is_some()
    }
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
