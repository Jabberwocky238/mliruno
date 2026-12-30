//! 寄存器分配拆开的几步，各目标共用，都由分配器的配置构造（`PreRegAlloc::from(Aarch64RegAlloc::new())`）：
//! [`PreRegAlloc`](super::PreRegAlloc) → [`RegAllocOnly`] → [`PostRaForward`]、[`DeadSlotElim`]。
//! 分配器自己当 pass 跑（`Aarch64RegAlloc` 等）就是把这几步按那个目标的次序都做完；要在中间插别的 pass 才用拆开的。

use alloc::boxed::Box;
use alloc::string::String;
use core::marker::PhantomData;

use functable::MultiThreadExecutor;
use mlircontext::{OpId, Ty};
use mlircontext::StaticSingleAssignment;

use crate::analysis::Accesses;
use super::machine::{copy_prop, dead_slot_stores, drop_outgoing_args, redundant_slot_loads, redundant_slot_stores};
use super::regalloc::{Config, Isa, bodies, sp_class};
use crate::{Pass, PassCx, PassError};

/// 对 `op` 里的函数做什么；只问 [`Config`]，不认具体目标
pub(super) trait Step: 'static {
    const NAME: &str;

    fn run(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config, exec: &MultiThreadExecutor) -> Result<(), String>;
}

type Run = dyn Fn(PassCx<'_>, &mut StaticSingleAssignment<'_>, OpId, &MultiThreadExecutor) -> Result<(), String> + Send + Sync;

/// 步骤 `K` 用在某个目标上；目标收在闭包里，类型不带目标
pub struct TargetPass<K> {
    run: Box<Run>,
    step: PhantomData<fn() -> K>,
}

impl<K: Step, C: Config + 'static> From<C> for TargetPass<K> {
    fn from(c: C) -> Self {
        Self { run: Box::new(move |cx, ssa, op, exec| K::run(cx, ssa, op, &c, exec)), step: PhantomData }
    }
}

impl<K: Step> Pass for TargetPass<K> {
    fn name(&self) -> &str {
        K::NAME
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        (self.run)(cx, ssa, op, exec).map_err(|e| PassError::new(K::NAME, e))
    }
}

/// 只分配、建栈帧（各目标的 [`Config::allocate`]），不做前后的优化
pub type RegAllocOnly = TargetPass<RegAllocStep>;

/// [`RegAllocOnly`] 做的
pub struct RegAllocStep;

impl Step for RegAllocStep {
    const NAME: &str = "regalloc-only";

    fn run(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config, exec: &MultiThreadExecutor) -> Result<(), String> {
        target.allocate(cx, ssa, op, exec)
    }
}

/// 看栈槽的几步都跑完：删掉分配器记在函数上给它们用的出参区
pub(super) fn finish(ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    for r in bodies(ssa, op) {
        drop_outgoing_args(ssa, r);
    }
}

/// 分配后删掉死的写栈槽（[`dead_slot_stores`]）
pub type DeadSlotElim = TargetPass<DeadSlotElimStep>;

/// [`DeadSlotElim`] 做的
pub struct DeadSlotElimStep;

impl Step for DeadSlotElimStep {
    const NAME: &str = "dead-slot-elim";

    fn run(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config, _exec: &MultiThreadExecutor) -> Result<(), String> {
        let ctx = cx.ctx();
        let isa = &target.isa();
        for region in bodies(ssa, op) {
            let accesses = Accesses::new(ssa, region, cx, |t| isa.reg_of(ctx, t) == sp_class(ctx, isa));
            dead_slot_stores(ssa, region, isa.roles(), &accesses);
        }
        Ok(())
    }
}

/// 分配后的转发：复制传播并删死拷贝（[`copy_prop`]），再删多余的写栈槽、读栈槽
pub type PostRaForward = TargetPass<PostRaForwardStep>;

/// [`PostRaForward`] 做的
pub struct PostRaForwardStep;

impl Step for PostRaForwardStep {
    const NAME: &str = "post-ra-forward";

    fn run(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config, _exec: &MultiThreadExecutor) -> Result<(), String> {
        let ctx = cx.ctx();
        let isa = &target.isa();
        let (roles, regs) = (isa.roles(), isa.regs(ctx, true));
        let phys = |t: Ty| isa.reg_of(ctx, t).and_then(|(c, n)| Some((c, n?)));
        for region in bodies(ssa, op) {
            let plain = |ssa: &StaticSingleAssignment<'_>, o| roles.plain_operands(ssa, o);
            let saved = |(c, n)| regs.is_callee(c, n);
            copy_prop(ssa, region, roles, phys, plain, regs.sp, saved);
            // 复制传播可能换掉访存的基址，之后再查；删多余的写不影响其余 op 的
            let accesses = Accesses::new(ssa, region, cx, |t| isa.reg_of(ctx, t) == sp_class(ctx, isa));
            redundant_slot_stores(ssa, region, roles, &accesses, |t| isa.narrow(ctx, t));
            redundant_slot_loads(ssa, region, roles, &accesses, phys, isa.branch_scratch(), plain, saved);
        }
        Ok(())
    }
}
