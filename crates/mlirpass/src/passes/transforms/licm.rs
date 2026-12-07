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

use mlircontext::{Attribute, Const, Context, MemRefType, OpId, RegionId, Traits, ValueId};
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
    /// 循环 op 的循环 region（上游 `getLoopRegions`）；不是循环为空
    pub(super) fn loop_regions(ssa: &SsaCfg<'_>, op: OpId) -> Vec<RegionId> {
        let regions = ssa.op_ref(op).regions();
        match &**ssa.op_ref(op).data().name() {
            "scf.for" | "scf.forall" | "scf.parallel" | "affine.for" | "affine.parallel" => regions.iter().take(1).copied().collect(),
            "scf.while" => regions.iter().take(2).copied().collect(),
            _ => Vec::new(),
        }
    }

    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for LoopInvariantCodeMotion {
    fn name(&self) -> &str {
        "loop-invariant-code-motion"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        let mut loops = Vec::new();
        post_order_loops(ssa, op, &mut loops);
        for l in loops {
            if ssa.op_ref(l).exists() {
                self.hoist(ctx, ssa, l);
            }
        }
        Ok(())
    }
}

/// `op` 之下（含自身）的循环，后序：内层先于外层
fn post_order_loops(ssa: &SsaCfg<'_>, op: OpId, out: &mut Vec<OpId>) {
    for &r in ssa.op_ref(op).regions() {
        for &b in ssa.region_ref(r).blocks() {
            for c in ssa.block(b).ops() {
                post_order_loops(ssa, c, out);
            }
        }
    }
    if !LoopInvariantCodeMotion::loop_regions(ssa, op).is_empty() {
        out.push(op);
    }
}

/// `anc` 是 `op` 自身或它的某层外层 op
fn is_ancestor(ssa: &SsaCfg<'_>, anc: OpId, op: OpId) -> bool {
    let mut cur = Some(op);
    while let Some(c) = cur {
        if c == anc {
            return true;
        }
        cur = ssa.op_ref(c).parent_op();
    }
    false
}

/// 定义 `v` 的 region 所属的 op（结果：定义 op 所在 region 的父 op；块参数：块所在 region 的父 op）
fn value_scope_op(ssa: &SsaCfg<'_>, v: ValueId) -> Option<OpId> {
    match ssa.value(v).def() {
        Def::Result(d, _) => ssa.op_ref(d).parent_op(),
        Def::Arg(b, _) => ssa.region_ref(ssa.block(b).parent()?).parent(),
        Def::Forward => None,
    }
}

/// op 所在的 region
fn region_of(ssa: &SsaCfg<'_>, op: OpId) -> Option<RegionId> {
    ssa.block(ssa.op_ref(op).parent_block()?).parent()
}

impl LoopInvariantCodeMotion {
    /// 上游 `moveLoopInvariantCode(LoopLikeOpInterface)`
    fn hoist(&self, ctx: &Context, ssa: &mut SsaCfg<'_>, l: OpId) {
        for r in Self::loop_regions(ssa, l) {
            let mut work: VecDeque<OpId> = VecDeque::new();
            for &b in ssa.region_ref(r).blocks() {
                work.extend(ssa.block(b).ops());
            }
            while let Some(o) = work.pop_front() {
                if !ssa.op_ref(o).exists() || region_of(ssa, o) != Some(r) {
                    continue;
                }
                if !self.pure(ctx, ssa, o) || !can_be_hoisted(ctx, ssa, o, l) {
                    continue;
                }
                ssa.op_mut(o).move_to(At::Before(l));
                for &v in ssa.op_ref(o).results() {
                    for u in ssa.value(v).uses() {
                        if region_of(ssa, u.op) == Some(r) {
                            work.push_back(u.op);
                        }
                    }
                }
            }
        }
    }

    /// 上游 `isPure`：可推测执行且没有内存副作用
    fn pure(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        self.speculatable(ctx, ssa, o) && self.behaviors.effects().is_free(ctx, ssa, o)
    }

    /// 上游 `isSpeculatable`
    fn speculatable(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        let op = ssa.op_ref(o).data();
        if ctx.has_trait(op, Traits::ALWAYS_SPECULATABLE_IMPL_TRAIT) {
            return true;
        }
        if ctx.has_trait(op, Traits::RECURSIVELY_SPECULATABLE_IMPL_TRAIT) {
            return self.region_speculatable(ctx, ssa, o);
        }
        let constant = |i: usize| ssa.op_ref(o).operands().get(i).and_then(|&v| ssa.value(v).defining_op()).and_then(|d| self.behaviors.fold().constant_value(ctx, ssa, d)).and_then(|k| int_of(&k));
        match &**op.name() {
            // 除数（第二个操作数）是非零常量；有符号除法还不能是 -1（上游用整数范围分析，这里只认常量）
            "arith.divui" | "arith.ceildivui" | "arith.remui" | "llvm.udiv" => constant(1).is_some_and(|n| n != 0),
            "arith.divsi" | "arith.ceildivsi" | "llvm.sdiv" => constant(1).is_some_and(|n| n != 0 && n != -1),
            "arith.remsi" => constant(1).is_some_and(|n| n != 0),
            // 步长为 1 的循环一定会结束：可递归推测
            "affine.for" => op.prop("step").and_then(|a| a.value.as_ref()).and_then(int_of) == Some(1) && self.region_speculatable(ctx, ssa, o),
            "scf.for" => constant(2) == Some(1) && self.region_speculatable(ctx, ssa, o),
            // 下标是常量且小于有秩源的秩
            "memref.dim" | "tensor.dim" => {
                let rank = ssa.op_ref(o).operands().first().and_then(|&v| ssa.value(v).ty().shape().map(<[_]>::len));
                matches!((constant(1), rank), (Some(i), Some(r)) if i >= 0 && (i as usize) < r)
            }
            // 纯张量语义（不涉及 memref）的 vector 读写可推测
            "vector.transfer_read" | "vector.transfer_write" => tensor_semantics(ssa, o),
            // pack / unpack：纯张量语义，且分块都是常量、相关维静态（这里要求没有动态分块、形状全静态）；
            // pack 带填充值时直接可推测
            "linalg.pack" => tensor_semantics(ssa, o) && (op.operand_group(2).len() == 1 || (op.operand_group(3).is_empty() && all_static(ssa, o))),
            "linalg.unpack" => tensor_semantics(ssa, o) && op.operand_group(2).is_empty() && all_static(ssa, o),
            "linalg.index" | "linalg.yield" => false,
            // 其余 linalg 结构化 op：纯张量语义时可递归推测
            n if n.starts_with("linalg.") => tensor_semantics(ssa, o) && self.region_speculatable(ctx, ssa, o),
            _ => false,
        }
    }

    /// 各 region 顶层的 op 都可推测
    fn region_speculatable(&self, ctx: &Context, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        ssa.op_ref(o).regions().iter().all(|&r| ssa.region_ref(r).blocks().iter().all(|&b| ssa.block(b).ops().all(|x| self.speculatable(ctx, ssa, x))))
    }
}

/// 操作数、结果里都没有 memref（上游 `hasPureTensorSemantics`）
fn tensor_semantics(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let memref = |v: &ValueId| MemRefType::try_from(ssa.value(*v).ty()).is_ok();
    !ssa.op_ref(o).operands().iter().any(memref) && !ssa.op_ref(o).results().iter().any(memref)
}

/// 张量操作数、结果的形状都是静态的
fn all_static(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    ssa.op_ref(o).operands().iter().chain(ssa.op_ref(o).results()).all(|&v| {
        let ty = ssa.value(v).ty();
        ty.shaped().is_none() || ty.shape().is_some_and(|d| d.iter().all(|x| matches!(x, mlircontext::Dim::Static(_))))
    })
}

/// 整数常量（标量或 splat）的有符号值
fn int_of(a: &Attribute<'_>) -> Option<i128> {
    let k = Const::try_from(a).ok()?;
    let v = *k.values.first()?;
    if k.values.iter().any(|x| *x != v) {
        return None;
    }
    Some(v.int()?.signed())
}

/// 上游 `canBeHoisted`：不是终结符；它和内部的 op 用到的值，除了定义在它内部的，都定义在循环 `l` 外面
fn can_be_hoisted(ctx: &Context, ssa: &SsaCfg<'_>, o: OpId, l: OpId) -> bool {
    if ctx.has_trait(ssa.op_ref(o).data(), Traits::IS_TERMINATOR) {
        return false;
    }
    ssa.op_ref(o).preorder().all(|c| {
        ssa.op_ref(c).operands().iter().all(|&v| {
            // 定义在顶层块（不在任何 op 的 region 里）的值必在循环外
            let Some(scope) = value_scope_op(ssa, v) else { return true };
            is_ancestor(ssa, o, scope) || !is_ancestor(ssa, l, scope)
        })
    })
}
