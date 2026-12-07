//! 行为"可缓冲化"：张量语义的 op 怎样改写成缓冲区（memref）上的 op（MLIR 的 `BufferizableOpInterface`）。
//!
//! - [`Bufferize`]：按具体 op 结构体实现；回答第几个张量操作数会被读 / 写、与哪些值别名，以及怎样改写。
//! - [`BufferizeTable`]：完整 op 名 → 实现，由 one-shot-bufferize 保存；外部扩展往里登记更多 op。
//! - 查询经 [`BufferAnalysis`]（上游 `AnalysisState`，借着 IR、选项与表），改写经 [`Bufferizer`]（包着 [`Rewriter`](crate::Rewriter)）。

mod analysis;
mod arith;
mod bufferization;
mod bufferizer;
mod memref_cast;
mod options;
mod vector;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Op, OpId, Type, ValueId};
use mlirformat::dialects;

use super::{Entry, Table, Typed};

pub use analysis::BufferAnalysis;
pub use bufferizer::Bufferizer;
pub use options::{BufferizeOptions, LayoutMap, MemorySpace};

/// 两个值缓冲化后的关系（上游 `BufferRelation`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relation {
    /// 不知道（可能别名）
    Unknown,
    /// 同一块缓冲区
    Equivalent,
}

/// 一个张量操作数缓冲化后与之别名的值（上游 `AliasingValue`）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub value: ValueId,
    pub relation: Relation,
    /// 一定别名（否则只是可能）
    pub definite: bool,
}

impl Alias {
    /// 一定等价
    pub fn equivalent(value: ValueId) -> Self {
        Self { value, relation: Relation::Equivalent, definite: true }
    }
}

/// 行为"可缓冲化"：按具体 op 实现。`i` 是张量操作数在 op 全部操作数里的下标
pub trait Bufferize<'a>: Op<'a> {
    /// 缓冲化后第 `i` 个操作数的缓冲区会被读（上游 `bufferizesToMemoryRead`）
    fn reads(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool;

    /// 缓冲化后第 `i` 个操作数的缓冲区会被写（上游 `bufferizesToMemoryWrite`）
    fn writes(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> bool;

    /// 缓冲化后与第 `i` 个操作数别名的值（上游 `getAliasingValues`）
    fn aliases(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, i: usize) -> Vec<Alias>;

    /// 张量值 `v`（`op` 的结果或块参数）缓冲化后的类型（上游 `getBufferType`）；`stack` 是正在求的值，防止递归绕圈
    fn buffer_type(&self, a: &BufferAnalysis<'_, 'a>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        a.default_buffer_type(op, v, stack)
    }

    /// 改写成缓冲区上的 op（上游 `bufferize`）；出错时返回诊断
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, 'a>) -> Result<(), String>;
}

/// 表里的一项：知道具体类型 `T`，取出结构体后调 `T` 的实现
pub trait Handler: Send + Sync {
    fn reads(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool;
    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias>;
    fn buffer_type(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String>;
    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), String>;
}

impl<T: for<'a> Bufferize<'a>> Handler for Typed<T> {
    fn reads(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_none_or(|t| t.reads(a, op, i))
    }

    fn writes(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> bool {
        a.ssa().op(op).get::<T>().is_none_or(|t| t.writes(a, op, i))
    }

    fn aliases(&self, a: &BufferAnalysis<'_, '_>, op: OpId, i: usize) -> Vec<Alias> {
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.aliases(a, op, i),
            None => a.unknown_aliases(op),
        }
    }

    fn buffer_type(&self, a: &BufferAnalysis<'_, '_>, op: OpId, v: ValueId, stack: &mut Vec<ValueId>) -> Result<Type<'static>, String> {
        match a.ssa().op(op).get::<T>() {
            Some(t) => t.buffer_type(a, op, v, stack),
            None => a.default_buffer_type(op, v, stack),
        }
    }

    fn bufferize(&self, op: OpId, b: &mut Bufferizer<'_, '_, '_>) -> Result<(), String> {
        let Some(t) = b.ssa().op(op).get::<T>() else { return Err(String::from("op 结构体与登记的类型不符")) };
        t.bufferize(op, b)
    }
}

impl<T: for<'a> Bufferize<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

/// "可缓冲化"的注册表：完整 op 名 → 实现
#[derive(Default)]
pub struct BufferizeTable {
    table: Table<dyn Handler>,
}

impl core::ops::Deref for BufferizeTable {
    type Target = Table<dyn Handler>;

    fn deref(&self) -> &Table<dyn Handler> {
        &self.table
    }
}

impl core::ops::DerefMut for BufferizeTable {
    fn deref_mut(&mut self) -> &mut Table<dyn Handler> {
        &mut self.table
    }
}

impl BufferizeTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        t.add::<dialects::arith::Constant>().add::<dialects::arith::IndexCast>().add::<dialects::arith::Select>();
        t.add::<dialects::bufferization::AllocTensorOp>().add::<dialects::bufferization::ToBufferOp>().add::<dialects::bufferization::ToTensorOp>();
        t.add::<dialects::vector::TransferReadOp>().add::<dialects::vector::TransferWriteOp>();
        t.add::<dialects::vector::GatherOp>().add::<dialects::vector::ScatterOp>();
        t
    }
}
