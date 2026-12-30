//! 行为"分支"：终结符把哪些操作数传给各个后继的块参数（MLIR 的 `BranchOpInterface::getSuccessorOperands`）。
//!
//! 查询不到实现的终结符按最坏情况处理：传给后继的是什么不知道，也改不了。

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
mod cf;
mod llvm;
#[cfg(feature = "dialect-riscv")]
mod riscv;
#[cfg(feature = "dialect-x86")]
mod x86;

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::{Entry, Table, Typed};
use mlircontext::{Attr, Op, OpId, ValueId, Context};
use mlirformat::dialects;
use mlircontext::StaticSingleAssignment;

/// 行为"分支"：按具体 op 实现；后继按 op 的后继平铺后的序号
pub trait Branch<'a>: Op {
    /// 传给第 `i` 个后继的操作数（依次对应它的块参数）
    fn successor_operands(&self, ctx: &Context, i: usize) -> &[ValueId];

    /// 改写传给第 `i` 个后继的操作数
    fn set_successor_operands(&mut self, ctx: &Context, i: usize, vs: Vec<ValueId>);

    /// 传给前 `n` 个后继的操作数，一次取全（逐个后继各取一次时，llvm.switch 每次都要从头解析分段：几百个分支的 switch 是
    /// 平方级）。缺省逐个调 [`Self::successor_operands`]
    fn all_successor_operands(&self, ctx: &Context, n: usize) -> Vec<Vec<ValueId>> {
        (0..n).map(|i| self.successor_operands(ctx, i).to_vec()).collect()
    }

    /// 第 `i` 个后继能传 `n` 个操作数（跳转表的各项不传实参）
    fn accepts(&self, _i: usize, _n: usize) -> bool {
        true
    }

    /// 条件跳转的条件值：为真走后继 0，为假走后继 1（`cf.cond_br` 一类）。不是这种跳转为 `None`
    fn condition(&self) -> Option<ValueId> {
        None
    }

    /// 按操作数的常量值确定一定走哪个后继（MLIR 的 `getSuccessorForOperands`）；`konst(v)`：`v` 的常量值。定不了返回 `None`
    fn taken_successor(&self, _ctx: &Context, _konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        None
    }
}

/// 表里的一项：知道具体类型 `T`
pub trait Handler: Send + Sync {
    fn operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>>;
    fn all_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Vec<ValueId>>>;
    fn set_operands(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool;
    fn accepts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize, n: usize) -> bool;
    fn taken(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize>;
    fn condition(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId>;
}

impl<T: for<'a> Branch<'a>> Handler for Typed<T> {
    fn operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        let ctx = ssa.ctx();
        Some(ssa.op(op).get::<T>()?.successor_operands(ctx, i).to_vec())
    }

    fn all_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Vec<ValueId>>> {
        let ctx = ssa.ctx();
        let n = ssa.op(op).successors().len();
        Some(ssa.op(op).get::<T>()?.all_successor_operands(ctx, n))
    }

    fn set_operands(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        let ctx = &ssa.ctx().clone();
        let Some(mut t) = ssa.op(op).get::<T>() else { return false };
        if !t.accepts(i, vs.len()) {
            return false;
        }
        t.set_successor_operands(ctx, i, vs);
        ssa.op_mut(op).update(&t).is_ok()
    }

    fn taken(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        let ctx = ssa.ctx();
        ssa.op(op).get::<T>()?.taken_successor(ctx, konst)
    }

    fn condition(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        ssa.op(op).get::<T>()?.condition()
    }

    fn accepts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize, n: usize) -> bool {
        ssa.op(op).get::<T>().is_some_and(|t| t.accepts(i, n))
    }
}

/// "分支"的注册表：完整 op 名 → 实现。由用到它的 pass 保存
#[derive(Default)]
pub struct BranchTable {
    table: Table<dyn Handler>,
}

impl core::ops::Deref for BranchTable {
    type Target = Table<dyn Handler>;

    fn deref(&self) -> &Table<dyn Handler> {
        &self.table
    }
}

impl core::ops::DerefMut for BranchTable {
    fn deref_mut(&mut self) -> &mut Table<dyn Handler> {
        &mut self.table
    }
}

impl<T: for<'a> Branch<'a> + 'static> Entry<T> for dyn Handler {
    fn entry() -> Box<Self> {
        Box::new(Typed::<T>::new())
    }
}

impl BranchTable {
    /// 空表
    pub fn new() -> Self {
        Self::default()
    }

    /// 登记跳转 op `T`（同名的旧登记被替换）：外部方言的跳转由此登记
    pub fn add<T: for<'a> Branch<'a> + 'static>(&mut self) -> &mut Self {
        self.table.add::<T>();
        self
    }

    /// 登记了上游方言全部实现的表
    pub fn upstream() -> Self {
        let mut t = Self::default();
        t.add::<dialects::cf::Br>().add::<dialects::cf::CondBr>().add::<dialects::cf::Switch>();
        t.add::<dialects::llvm::BrOp>().add::<dialects::llvm::CondBrOp>().add::<dialects::llvm::SwitchOp>().add::<dialects::llvm::InvokeOp>();
        t
    }

    /// 机器方言（riscv、aarch64、x86，只含编进来的）的跳转：寄存器分配用
    pub(crate) fn machine() -> Self {
        let mut t = Self::default();
        #[cfg(feature = "dialect-riscv")]
        {
            t.add::<dialects::riscv::J>().add::<dialects::riscv::Fallthrough>().add::<dialects::riscv::Bcond>().add::<dialects::riscv::Invoke>();
        }
        #[cfg(feature = "dialect-aarch64")]
        {
            t.add::<dialects::aarch64::B>().add::<dialects::aarch64::Fallthrough>().add::<dialects::aarch64::BCond>();
            t.add::<dialects::aarch64::Cbz>().add::<dialects::aarch64::Cbnz>().add::<dialects::aarch64::Invoke>().add::<dialects::aarch64::BrTable>();
            t.add::<dialects::aarch64::Tbz>().add::<dialects::aarch64::Tbnz>();
        }
        #[cfg(feature = "dialect-x86")]
        {
            t.add::<dialects::x86::JmpRel32>().add::<dialects::x86::Fallthrough>().add::<dialects::x86::JccRel32>().add::<dialects::x86::Invoke>();
        }
        t
    }

    /// `op` 登记了实现
    pub(crate) fn is_branch(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some()
    }

    /// `op` 传给第 `i` 个后继的操作数；不知道时为 `None`
    pub(crate) fn operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        self.handler(ssa, op)?.operands(ssa, op, i)
    }

    /// `op` 传给各个后继的操作数（按后继次序）；不知道时为 `None`。一次转换、一次取全，比逐个后继调 [`Self::operands`] 省
    pub(crate) fn all_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Vec<ValueId>>> {
        self.handler(ssa, op)?.all_operands(ssa, op)
    }

    /// `op` 的第 `i` 个后继能改成传 `n` 个操作数（登记过、且接受）
    pub(crate) fn can_pass(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize, n: usize) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.accepts(ssa, op, i, n))
    }

    /// 改写 `op` 传给第 `i` 个后继的操作数；改不了返回 `false`
    pub(crate) fn set_operands(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        match self.handler(ssa, op) {
            Some(h) => h.set_operands(ssa, op, i, vs),
            None => false}
    }

    /// 条件跳转 `op` 的条件值（为真走后继 0，为假走后继 1）；不是或没登记为 `None`
    pub(crate) fn condition(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        self.handler(ssa, op)?.condition(ssa, op)
    }

    /// `op` 按操作数常量值一定走的后继；定不了（或没登记）为 `None`
    pub(crate) fn taken_successor(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        self.handler(ssa, op)?.taken(ssa, op, konst)
    }
}
