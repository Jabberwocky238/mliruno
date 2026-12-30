//! 寄存器分配拆开的几步，各目标共用，都由分配器的配置构造（`PreRegAlloc::from(Aarch64RegAlloc::new())`）：
//! [`PreRegAlloc`](super::PreRegAlloc) → [`RegAllocOnly`] → [`PostRaForward`]、[`DeadSlotElim`]。
//! 分配器自己当 pass 跑（`Aarch64RegAlloc` 等）就是把这几步按那个目标的次序都做完；要在中间插别的 pass 才用拆开的。

use alloc::string::String;
use core::marker::PhantomData;

use functable::Executor;
use mlircontext::{OpId, Ty};
use mlircontext::StaticSingleAssignment;

use crate::analysis::Accesses;
use super::machine::{copy_prop, dead_slot_stores, drop_outgoing_args, redundant_slot_loads, redundant_slot_stores};
use super::regalloc::{Config, Isa, bodies, sp_class};
use crate::{Pass, PassCx, PassError};

/// 对 `op` 里的函数做什么；只问 [`Config`]，不认具体目标
pub(super) trait Step: 'static {
    const NAME: &str;

    fn run(exec: (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config) -> Result<(), String>;
}

/// 步骤 `K` 用在目标 `C` 上
pub struct TargetPass<K, C> {
    target: C,
    step: PhantomData<fn() -> K>,
}

impl<K: Step, C: Config> From<C> for TargetPass<K, C> {
    fn from(target: C) -> Self {
        Self { target, step: PhantomData }
    }
}

impl<K: Step, C: Config + Send + Sync, E: Executor + Sync> Pass<E> for TargetPass<K, C> {
    fn name(&self) -> &str {
        K::NAME
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, exec: (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        K::run(exec, ssa, op, &self.target).map_err(|e| PassError::new(K::NAME, e))
    }
}

/// 只分配、建栈帧（各目标的 [`Config::allocate`]），不做前后的优化
pub type RegAllocOnly<C> = TargetPass<RegAllocStep, C>;

/// [`RegAllocOnly`] 做的
pub struct RegAllocStep;

impl Step for RegAllocStep {
    const NAME: &str = "regalloc-only";

    fn run((exec, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config) -> Result<(), String> {
        target.allocate((exec, cx), ssa, op)
    }
}

/// 看栈槽的几步都跑完：删掉分配器记在函数上给它们用的出参区
pub(super) fn finish(ssa: &mut StaticSingleAssignment<'_>, op: OpId) {
    for r in bodies(ssa, op) {
        drop_outgoing_args(ssa, r);
    }
}

/// 分配后删掉死的写栈槽（[`dead_slot_stores`]）
pub type DeadSlotElim<C> = TargetPass<DeadSlotElimStep, C>;

/// [`DeadSlotElim`] 做的
pub struct DeadSlotElimStep;

impl Step for DeadSlotElimStep {
    const NAME: &str = "dead-slot-elim";

    fn run((_, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config) -> Result<(), String> {
        let ctx = cx.ctx();
        let isa = &target.isa();
        for region in bodies(ssa, op) {
            let accesses = Accesses::new(ssa, region, cx, |t| isa.reg_of(ctx, t) == sp_class(ctx, isa));
            dead_slot_stores(ssa, region, cx.behaviors().roles(), &accesses);
        }
        Ok(())
    }
}

/// 分配后的转发：复制传播并删死拷贝（[`copy_prop`]），再删多余的写栈槽、读栈槽
pub type PostRaForward<C> = TargetPass<PostRaForwardStep, C>;

/// [`PostRaForward`] 做的
pub struct PostRaForwardStep;

impl Step for PostRaForwardStep {
    const NAME: &str = "post-ra-forward";

    fn run((_, cx): (&(impl Executor + Sync), PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId, target: &impl Config) -> Result<(), String> {
        let ctx = cx.ctx();
        let isa = &target.isa();
        let (roles, regs) = (cx.behaviors().roles(), isa.regs(ctx, true));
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
