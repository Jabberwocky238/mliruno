//! 访存事实（trait [`MemAccess`]）：op 读 / 写哪块内存。在 op 定义的 `traits(..)` 里声明，`#[mlir::op]` 生成实现，
//! 只有声明了的 op 才实现它：
//!
//! - `Reads(地址, 值)` / `Writes(地址, 值)`：按"值"的类型大小读 / 写"地址"处。值是 operand 时取它的类型
//!   （`llvm.store` 的 `value`），是结果字段时取字段里的类型（`llvm.load` 的 `res`）；
//! - `ReadsBytes(地址, 长度)` / `WritesBytes(地址, 长度)`：读 / 写"长度"个字节：长度是整数 operand（`memcpy`）或整数属性
//!   （`memcpy.inline`）；
//! - `Ordered(字段, ..)`：任一字段成立（`bool` 为真、`Option` 为 `Some`）时访问是 volatile / 原子的；
//! - `AliasScopes(所属域, 不重叠域)`：LLVM 的 `alias.scope` / `noalias` 元数据字段。
//!
//! 只有事实，不做判断：两处访问会不会重叠是 mlirpass 别名分析的事。

use alloc::vec::Vec;

use mlircontext::{Attribute, Type, ValueId};

use crate::SsaCfg;

/// 读还是写
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    Read,
    Write,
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
}

impl AccessSize {
    /// 整数属性给出的字节数
    pub fn of_attr(a: &Attribute<'_>) -> Self {
        Self::Fixed(match a {
            Attribute::Int { lit, .. } => lit.trim().parse().ok(),
            _ => None,
        })
    }
}

/// 一处访存
#[derive(Debug, Clone, PartialEq)]
pub struct Access {
    pub kind: AccessKind,
    /// 地址
    pub addr: ValueId,
    pub size: AccessSize,
    /// volatile 或原子：不能合并、删掉、挪动，也不能越过它挪动别的访存
    pub ordered: bool,
    /// 所属的别名域（LLVM `alias.scope`）
    pub alias_scopes: Option<Attribute<'static>>,
    /// 不与之重叠的别名域（LLVM `noalias`）
    pub noalias_scopes: Option<Attribute<'static>>,
}

/// 访存事实：op 的全部访存（声明了就是全部，没有遗漏）
pub trait MemAccess {
    /// 把 `self` 的访存追加进 `out`
    fn mem_access(&self, ssa: &SsaCfg<'_>, out: &mut Vec<Access>);
}

/// `Ordered(..)` 里字段的"成立"：`bool` 为真、`Option` 为 `Some`、`i1` 属性为 `true`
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
            Attribute::Int { lit, .. } => !matches!(lit.trim(), "0" | "false"),
            _ => true,
        }
    }
}
