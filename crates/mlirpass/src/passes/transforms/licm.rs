//! `LoopInvariantCodeMotion`：把循环里与循环无关的纯 op 提到循环前面（MLIR 的 `-loop-invariant-code-motion`，
//! `LoopInvariantCodeMotion.cpp` / `LoopInvariantCodeMotionUtils.cpp`）。
//!
//! - 循环：上游实现 `LoopLikeOpInterface` 的 op 及其循环 region（`scf.while` 前后两个 region 都是）。
//! - 由内而外处理每个循环（后序遍历）：工作表先放循环 region 顶层的 op（先进先出）；一个 op 是纯的
//!   （可推测执行且没有内存副作用）、不是终结符、它和它内部的 op 用到的值都定义在循环外（或在它自己内部），
//!   就挪到循环前面，再把它在循环顶层的使用者放回工作表。
//! - 可推测执行：带 `AlwaysSpeculatableImplTrait`；带 `RecursivelySpeculatableImplTrait` 且内部都可推测；
//!   另照上游各 op 的 `getSpeculatability`：arith / llvm 的除法、取余在除数是非零常量（有符号除法还不能是 -1）时
//!   （上游用整数范围分析，这里只认常量，只会少提、不会多提）；步长为 1 的 `affine.for` / `scf.for` 可递归推测；
//!   `memref.dim` / `tensor.dim` 在下标是常量且小于秩时。linalg、vector 等暂按不可推测。

use alloc::collections::VecDeque;
use alloc::vec::Vec;

use mlircontext::{Context, OpId, RegionId, Traits, ValueId};
use mlirformat::{At, Def, Exec, SsaCfg};

use crate::{Behaviors, Pass, PassCx, PassError};

/// 循环不变量外提
pub struct LoopInvariantCodeMotion {
    behaviors: Behaviors,
}

impl Default for LoopInvariantCodeMotion {
    fn default() -> Self {
        Self { behaviors: Behaviors::upstream() }
    }
}

impl LoopInvariantCodeMotion {
    /// 循环 op 的循环 region：上游实现 `LoopLikeOpInterface` 的 op 按 [`upstream_loop_regions`](Self::upstream_loop_regions)；
    /// 其余登记了 region 分支行为的 op，能绕回自身的 region 都算（外部方言的循环由此认出）
    fn loop_regions(&self, ssa: &SsaCfg<'_>, op: OpId) -> Vec<RegionId> {
        let named = Self::upstream_loop_regions(ssa, op);
        if !named.is_empty() {
            return named;
        }
        let table = self.behaviors.region();
        if !table.is_branch_op(ssa, op) {
            return Vec::new();
        }
        let regions = ssa.op(op).regions();
        (0..regions.len()).filter(|&i| table.region_reaches(ssa, op, i, i)).map(|i| regions[i]).collect()
    }

    /// 上游循环 op 的循环 region（上游 `getLoopRegions`）；不是循环为空
    pub(super) fn upstream_loop_regions(ssa: &SsaCfg<'_>, op: OpId) -> Vec<RegionId> {
        let regions = ssa.op(op).regions();
        match &**ssa.op(op).data().name() {
            "scf.for" | "scf.forall" | "scf.parallel" | "affine.for" | "affine.parallel" => regions.iter().take(1).copied().collect(),
            "scf.while" => regions.iter().take(2).copied().collect(),
            _ => Vec::new(),
        }
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// 行为表：外部方言在这里登记 region 分支（认循环）、折叠等
    pub fn behaviors_mut(&mut self) -> &mut Behaviors {
        &mut self.behaviors
    }
}

impl Pass for LoopInvariantCodeMotion {
    fn name(&self) -> &str {
        "loop-invariant-code-motion"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let mut loops = Vec::new();
        self.post_order_loops(ssa, op, &mut loops);
        for l in loops {
            if ssa.op(l).exists() {
                self.hoist(ctx, cx.dialects(), ssa, l);
            }
        }
        Ok(())
    }
}

impl LoopInvariantCodeMotion {
    /// `op` 之下（含自身）的循环，后序：内层先于外层
    fn post_order_loops(&self, ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<OpId>) {
        for &r in ssa.op(op).regions() {
            for &b in ssa.region(r).blocks() {
                for c in ssa.block(b).ops() {
                    self.post_order_loops(ssa, c, out);
                }
            }
        }
        if !self.loop_regions(ssa, op).is_empty() {
            out.push(op);
        }
    }
}

/// `anc` 是 `op` 自身或它的某层外层 op
fn is_ancestor(ssa: &SsaCfg<'_>, anc: OpId, op: OpId) -> bool {
    let mut cur = Some(op);
    while let Some(c) = cur {
        if c == anc {
            return true;
        }
        cur = ssa.op(c).parent_op();
    }
    false
}

/// 定义 `v` 的 region 所属的 op（结果：定义 op 所在 region 的父 op；块参数：块所在 region 的父 op）
fn value_scope_op(ssa: &SsaCfg<'_>, v: ValueId) -> Option<OpId> {
    match ssa.value(v).def() {
        Def::Result(d, _) => ssa.op(d).parent_op(),
        Def::Arg(b, _) => ssa.region(ssa.block(b).parent()?).parent(),
        Def::Forward => None,
    }
}

/// op 所在的 region
fn region_of(ssa: &SsaCfg<'_>, op: OpId) -> Option<RegionId> {
    ssa.block(ssa.op(op).parent_block()?).parent()
}

impl LoopInvariantCodeMotion {
    /// 上游 `moveLoopInvariantCode(LoopLikeOpInterface)`
    fn hoist(&self, ctx: &Context, dialects: &mlirformat::Dialects, ssa: &mut SsaCfg<'_>, l: OpId) {
        for r in self.loop_regions(ssa, l) {
            let mut work: VecDeque<OpId> = VecDeque::new();
            for &b in ssa.region(r).blocks() {
                work.extend(ssa.block(b).ops());
            }
            while let Some(o) = work.pop_front() {
                if !ssa.op(o).exists() || region_of(ssa, o) != Some(r) {
                    continue;
                }
                if !self.behaviors.speculation().pure(ctx, dialects, ssa, o) || !can_be_hoisted(ctx, ssa, o, l) {
                    continue;
                }
                ssa.op_mut(o).move_to(At::Before(l));
                for &v in ssa.op(o).results() {
                    for u in ssa.value(v).uses() {
                        if region_of(ssa, u.op) == Some(r) {
                            work.push_back(u.op);
                        }
                    }
                }
            }
        }
    }

}

/// 上游 `canBeHoisted`：不是终结符；它和内部的 op 用到的值，除了定义在它内部的，都定义在循环 `l` 外面
fn can_be_hoisted(ctx: &Context, ssa: &SsaCfg<'_>, o: OpId, l: OpId) -> bool {
    if ctx.has_trait(ssa.op(o).data(), Traits::IS_TERMINATOR) {
        return false;
    }
    ssa.op(o).preorder().all(|c| {
        ssa.op(c).operands().iter().all(|&v| {
            // 定义在顶层块（不在任何 op 的 region 里）的值必在循环外
            let Some(scope) = value_scope_op(ssa, v) else { return true };
            is_ancestor(ssa, o, scope) || !is_ancestor(ssa, l, scope)
        })
    })
}
