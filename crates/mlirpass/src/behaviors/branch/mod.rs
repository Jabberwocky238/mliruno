//! 行为"分支"：终结符把哪些操作数传给各个后继的块参数（MLIR 的 `BranchOpInterface::getSuccessorOperands`）。
//!
//! 查询不到实现的终结符按最坏情况处理：传给后继的是什么不知道，也改不了。

#[cfg(feature = "dialect-aarch64")]
mod aarch64;
mod cf;
mod llvm;

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::marker::PhantomData;

use super::{Behaviors, OpRow, Typed};
use crate::consts::CtxBuild;
use mlircontext::{Attr, Op, OpId, ValueId, Context};
use mlirformat::Const;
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
        let Some(mut t) = ssa.op(op).get::<T>() else { return false };
        if !t.accepts(i, vs.len()) {
            return false;
        }
        t.set_successor_operands(ssa.ctx(), i, vs);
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

/// 按操作数的常量值走哪个后继
enum Next {
    /// 只有一个后继
    Always,
    /// 条件值为真走后继 0，为假走后继 1
    When(ValueId),
    /// 定不了
    Unknown,
}

/// 每个后继的操作数各在 op `T` 的一个字段里（无条件跳转一个、两路跳转两个）的一项：字段 `args` 与走法 `next` 登记时给，
/// 不各写一份 [`Branch`]
struct Arms<T, F, G> {
    args: F,
    next: G,
    _o: PhantomData<fn() -> T>,
}

impl<T: Op, F, G> Handler for Arms<T, F, G>
where
    F: Fn(&mut T, usize) -> &mut Vec<ValueId> + Send + Sync,
    G: Fn(&T) -> Next + Send + Sync,
{
    fn operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        Some(core::mem::take((self.args)(&mut ssa.op(op).get::<T>()?, i)))
    }

    fn all_operands(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Vec<ValueId>>> {
        let mut t = ssa.op(op).get::<T>()?;
        Some((0..ssa.op(op).successors().len()).map(|i| (self.args)(&mut t, i).clone()).collect())
    }

    fn set_operands(&self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        let Some(mut t) = ssa.op(op).get::<T>() else { return false };
        *(self.args)(&mut t, i) = vs;
        ssa.op_mut(op).update(&t).is_ok()
    }

    fn accepts(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, _: usize, _: usize) -> bool {
        ssa.op(op).get::<T>().is_some()
    }

    fn taken(&self, ssa: &StaticSingleAssignment<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        match (self.next)(&ssa.op(op).get::<T>()?) {
            Next::Always => Some(0),
            Next::When(c) => Some(usize::from(Const::of(ssa.ctx(), konst(c)?)?.values.first()?.int()?.is_zero())),
            Next::Unknown => None,
        }
    }

    fn condition(&self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        match (self.next)(&ssa.op(op).get::<T>()?) {
            Next::When(c) => Some(c),
            _ => None,
        }
    }
}

/// switch 一类（后继 0 是默认分支，之后依次是各个分支；分支的操作数平铺在 `operands`，个数记在 `segments`）的各分支的个数
fn case_sizes(ctx: &Context, segments: Attr) -> Vec<usize> {
    Const::ints_of(ctx, segments).unwrap_or_default().into_iter().map(|n| n as usize).collect()
}

/// 第 `case` 个分支的操作数在平铺里的位置
fn case_range(sizes: &[usize], case: usize) -> core::ops::Range<usize> {
    let at = |k: usize| sizes.iter().take(k).sum::<usize>();
    at(case)..at(case + 1)
}

/// 改写第 `case` 个分支的操作数
fn set_case(ctx: &Context, segments: &mut Attr, operands: &mut Vec<ValueId>, case: usize, vs: Vec<ValueId>) {
    let mut sizes = case_sizes(ctx, *segments);
    let r = case_range(&sizes, case);
    sizes[case] = vs.len();
    operands.splice(r, vs);
    *segments = ctx.dense_array(32, &sizes);
}

/// "分支"一列的视图
#[derive(Clone, Copy)]
pub struct Branches<'b>(&'b Behaviors);

impl Behaviors {
    /// "分支"一列
    #[inline]
    pub fn branch(&self) -> Branches<'_> {
        Branches(self)
    }
}

impl<T: Op + 'static> OpRow<'_, T> {
    /// 登记跳转
    pub fn branch(self) -> Self
    where
        T: for<'a> Branch<'a>,
    {
        self.set(|r| r.branch = Some(Box::new(Typed::<T>::new())))
    }

    fn arms(self, args: impl Fn(&mut T, usize) -> &mut Vec<ValueId> + Send + Sync + 'static, next: impl Fn(&T) -> Next + Send + Sync + 'static) -> Self {
        self.set(|r| r.branch = Some(Box::new(Arms { args, next, _o: PhantomData })))
    }

    /// 登记无条件跳转 / 落空：传的操作数在字段 `args`
    fn jump(self, args: impl Fn(&mut T) -> &mut Vec<ValueId> + Send + Sync + 'static) -> Self {
        self.arms(move |o, _| args(o), |_| Next::Always)
    }

    /// 登记两路跳转：传给后继 0、1 的操作数各在一个字段
    fn two_way(self, args: impl Fn(&mut T) -> [&mut Vec<ValueId>; 2] + Send + Sync + 'static, next: impl Fn(&T) -> Next + Send + Sync + 'static) -> Self {
        self.arms(
            move |o, i| {
                let [a, b] = args(o);
                if i == 0 { a } else { b }
            },
            next,
        )
    }
}

/// 登记上游方言与编进来的机器方言（riscv、aarch64、x86，寄存器分配用）的跳转。机器方言的无条件跳转 / 落空传一组实参；
/// 条件跳转的后继 0 是跳转目标、1 是落空目标，`invoke` 的 0 是正常返回（落空）、1 是落地块，各传一组
pub(super) fn register(b: &mut Behaviors) {
    use dialects::{cf, llvm};
    b.op::<cf::Switch>().branch();
    b.op::<llvm::SwitchOp>().branch();
    b.op::<cf::Br>().jump(|o| &mut o.dest_operands);
    b.op::<llvm::BrOp>().jump(|o| &mut o.dest_operands);
    b.op::<cf::CondBr>().two_way(|o| [&mut o.true_dest_operands, &mut o.false_dest_operands], |o| Next::When(o.condition));
    b.op::<llvm::CondBrOp>().two_way(|o| [&mut o.true_dest_operands, &mut o.false_dest_operands], |o| Next::When(o.condition));
    // 后继 0 是正常出口、1 是落地块（展开，SPEC 12.22）；调用的结果只在正常出口可用。不会只走一边
    b.op::<llvm::InvokeOp>().two_way(|o| [&mut o.normal_dest_operands, &mut o.unwind_dest_operands], |_| Next::Unknown);
    #[cfg(feature = "dialect-riscv")]
    {
        use dialects::riscv;
        b.op::<riscv::J>().jump(|o| &mut o.dest_args);
        b.op::<riscv::Fallthrough>().jump(|o| &mut o.dest_args);
        b.op::<riscv::Bcond>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<riscv::Invoke>().two_way(|o| [&mut o.dest_args, &mut o.unwind_args], |_| Next::Unknown);
    }
    #[cfg(feature = "dialect-aarch64")]
    {
        use dialects::aarch64;
        b.op::<aarch64::B>().jump(|o| &mut o.dest_args);
        b.op::<aarch64::Fallthrough>().jump(|o| &mut o.dest_args);
        b.op::<aarch64::BCond>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<aarch64::Cbz>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<aarch64::Cbnz>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<aarch64::Tbz>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<aarch64::Tbnz>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<aarch64::Invoke>().two_way(|o| [&mut o.dest_args, &mut o.unwind_args], |_| Next::Unknown);
        b.op::<aarch64::BrTable>().branch();
    }
    #[cfg(feature = "dialect-x86")]
    {
        use dialects::x86;
        b.op::<x86::JmpRel32>().jump(|o| &mut o.dest_args);
        b.op::<x86::Fallthrough>().jump(|o| &mut o.dest_args);
        b.op::<x86::JccRel32>().two_way(|o| [&mut o.dest_args, &mut o.fall_args], |_| Next::Unknown);
        b.op::<x86::Invoke>().two_way(|o| [&mut o.dest_args, &mut o.unwind_args], |_| Next::Unknown);
    }
}

impl<'b> Branches<'b> {
    /// `op` 登记的实现
    pub(crate) fn handler(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<&'b dyn Handler> {
        self.0.row(ssa, op)?.branch.as_deref()
    }

    /// `op` 登记了实现
    pub(crate) fn is_branch(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> bool {
        self.handler(ssa, op).is_some()
    }

    /// `op` 传给第 `i` 个后继的操作数；不知道时为 `None`
    pub(crate) fn operands(self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize) -> Option<Vec<ValueId>> {
        self.handler(ssa, op)?.operands(ssa, op, i)
    }

    /// `op` 传给各个后继的操作数（按后继次序）；不知道时为 `None`。一次转换、一次取全，比逐个后继调 [`Self::operands`] 省
    pub(crate) fn all_operands(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<Vec<Vec<ValueId>>> {
        self.handler(ssa, op)?.all_operands(ssa, op)
    }

    /// `op` 的第 `i` 个后继能改成传 `n` 个操作数（登记过、且接受）
    pub(crate) fn can_pass(self, ssa: &StaticSingleAssignment<'_>, op: OpId, i: usize, n: usize) -> bool {
        self.handler(ssa, op).is_some_and(|h| h.accepts(ssa, op, i, n))
    }

    /// 改写 `op` 传给第 `i` 个后继的操作数；改不了返回 `false`
    pub(crate) fn set_operands(self, ssa: &mut StaticSingleAssignment<'_>, op: OpId, i: usize, vs: Vec<ValueId>) -> bool {
        match self.handler(ssa, op) {
            Some(h) => h.set_operands(ssa, op, i, vs),
            None => false}
    }

    /// 条件跳转 `op` 的条件值（为真走后继 0，为假走后继 1）；不是或没登记为 `None`
    pub(crate) fn condition(self, ssa: &StaticSingleAssignment<'_>, op: OpId) -> Option<ValueId> {
        self.handler(ssa, op)?.condition(ssa, op)
    }

    /// `op` 按操作数常量值一定走的后继；定不了（或没登记）为 `None`
    pub(crate) fn taken_successor(self, ssa: &StaticSingleAssignment<'_>, op: OpId, konst: &dyn Fn(ValueId) -> Option<Attr>) -> Option<usize> {
        self.handler(ssa, op)?.taken(ssa, op, konst)
    }
}
