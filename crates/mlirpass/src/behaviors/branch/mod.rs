//! 行为"分支"：终结符把哪些操作数传给各个后继的块参数（MLIR 的 `BranchOpInterface::getSuccessorOperands`）。
//!
//! 查询不到实现的终结符按最坏情况处理：传给后继的是什么不知道，也改不了。

mod cf;
mod llvm;

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Attribute, IdMap, Op, OpId, ValueId};
use mlirformat::SsaCfg;

/// 行为"分支"：按具体 op 实现；后继按 op 的后继平铺后的序号
pub trait Branch<'a>: Op<'a> {
    /// 传给第 `i` 个后继的操作数（依次对应它的块参数）
    fn successor_operands(&self, i: usize) -> &[ValueId];

    /// 改写传给第 `i` 个后继的操作数
    fn set_successor_operands(&mut self, i: usize, vs: Vec<ValueId>);

    /// 按操作数的常量值确定一定走哪个后继（MLIR 的 `getSuccessorForOperands`）；`konst(v)`：`v` 的常量值。定不了返回 `None`
    fn taken_successor(&self, _konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        None
    }
}

/// 表里的一项：知道具体类型 `T`
trait Handler: Send + Sync {
    fn operands(&self, ssa: &SsaCfg<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>>;
    fn set_operands(&self, ssa: &mut SsaCfg<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool;
    fn taken(&self, ssa: &SsaCfg<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize>;
}

struct Typed<T>(PhantomData<fn() -> T>);

impl<T: for<'a> Branch<'a>> Handler for Typed<T> {
    fn operands(&self, ssa: &SsaCfg<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        Some(ssa.get::<T>(op)?.successor_operands(i).to_vec())
    }

    fn set_operands(&self, ssa: &mut SsaCfg<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        let Some(mut t) = ssa.get::<T>(op) else { return false };
        t.set_successor_operands(i, vs);
        ssa.update(op, &t).is_ok()
    }

    fn taken(&self, ssa: &SsaCfg<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        ssa.get::<T>(op)?.taken_successor(konst)
    }
}

/// "分支"的注册表：完整 op 名 → 实现。由用到它的 pass 保存
#[derive(Default)]
pub struct BranchTable {
    by_name: IdMap<String, Box<dyn Handler>>,
}

impl BranchTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::new();
        cf::register(&mut t);
        llvm::register(&mut t);
        t
    }

    /// 登记 `T`（同名的旧登记被替换）
    pub fn add<T: for<'a> Branch<'a> + 'static>(&mut self) -> &mut Self {
        let name = alloc::format!("{}.{}", <T as Op<'static>>::DIALECT, <T as Op<'static>>::NAME);
        self.by_name.insert(name, Box::new(Typed::<T>(PhantomData)));
        self
    }

    fn handler(&self, ssa: &SsaCfg<'_>, op: OpId) -> Option<&dyn Handler> {
        self.by_name.get(&**ssa.op(op).name()).map(|h| &**h)
    }

    /// `op` 登记了实现
    pub(crate) fn is_branch(&self, ssa: &SsaCfg<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some()
    }

    /// `op` 传给第 `i` 个后继的操作数；不知道时为 `None`
    pub(crate) fn operands(&self, ssa: &SsaCfg<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        self.handler(ssa, op)?.operands(ssa, op, i)
    }

    /// 改写 `op` 传给第 `i` 个后继的操作数；改不了返回 `false`
    pub(crate) fn set_operands(&self, ssa: &mut SsaCfg<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        match self.by_name.get(&**ssa.op(op).name()) {
            Some(h) => h.set_operands(ssa, op, i, vs),
            None => false,
        }
    }

    /// `op` 按操作数常量值一定走的后继；定不了（或没登记）为 `None`
    pub(crate) fn taken_successor(&self, ssa: &SsaCfg<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attribute<'static>>) -> Option<usize> {
        self.handler(ssa, op)?.taken(ssa, op, konst)
    }
}
