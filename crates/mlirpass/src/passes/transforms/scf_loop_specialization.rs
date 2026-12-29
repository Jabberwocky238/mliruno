//! `ForLoopSpecialization`（`scf-for-loop-specialization`）与 `ParallelLoopSpecialization`
//! （`scf-parallel-loop-specialization`）：上界由带常量结果的 `affine.min` 给出时，复制出一份上界就是这个常量的循环，
//! 用 `scf.if` 按"上界 == 常量"二选一（上游 `LoopSpecialization.cpp`）。常量上界的那份之后好完全展开、向量化。
//!
//! - 常量取 `affine.min` 映射里常量结果的最小值；没有常量结果的不动。`scf.parallel` 要求每一维都这样。
//! - 同上游：then 里是把上界换成常量的克隆，else 里是原样的克隆；比较与常量放在循环前。
//! - 上游不处理有结果的循环（`scf.if` 没有结果），这里也跳过。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, RegionId, Ty, TypeData, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::{affine, arith, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::passes::conversions::Build;
use crate::{Pass, PassCx, PassError};

/// `bound` 由 `affine.min` 定义时，它映射里常量结果的最小值
fn min_constant(ssa: &StaticSingleAssignment<'_>, bound: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    let m = ssa.value(bound).defining_op().and_then(|d| ssa.op(d).get::<affine::MinOp>())?;
    let map = AffineMap::of(m.map, ctx)?;
    map.results.iter().filter_map(|e| if let AffineExpr::Const(c) = e { Some(c) } else { None }).min()
}

/// 在 `op` 前建 `scf.if cond`，then 放带 `map` 的克隆、else 放原样的克隆，再删掉 `op`
fn split(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, cond: ValueId, mut map: Mapping) {
    let if_op = Build::new(ssa, cx.dialects()).op(&scf::If { condition: cond, ..Default::default() }, At::Before(op));
    let regions: Vec<RegionId> = ssa.op(if_op).regions().to_vec();
    for (i, r) in regions.into_iter().enumerate() {
        let b = ssa.region_mut(r).add_block();
        let c = if i == 0 { ssa.op_mut(op).clone_op(&mut map) } else { ssa.op_mut(op).clone_op(&mut Mapping::new()) };
        ssa.op_mut(c).insert(At::End(b));
        Build::new(ssa, cx.dialects()).op(&scf::YieldOp::default(), At::End(b));
    }
    ssa.op_mut(op).erase();
}

/// 常量 `c`（类型 `ty`）与 `bound` 相等的比较，放在 `op` 前；返回（比较，常量）
fn compare(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, bound: ValueId, c: i64) -> (ValueId, ValueId) {
    let ctx = cx.ctx();
    let ty = ssa.value(bound).ty().clone();
    let ty: Ty = ty;
    let mut b = Build::new(ssa, cx.dialects());
    let h_result = ty;
    let k = b.value(&arith::Constant { value: ctx.attr(AttrData::int(c.into(), Some(ty.clone()))), result: h_result, ..Default::default() }, At::Before(op));
    let cmp = b.value(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: bound, rhs: k, result: Ty::I1, ..Default::default() }, At::Before(op));
    (cmp, k)
}

/// `scf-for-loop-specialization`
#[derive(Default)]
pub struct ForLoopSpecialization;

impl ForLoopSpecialization {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for ForLoopSpecialization {
    fn name(&self) -> &str {
        "scf-for-loop-specialization"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        for op in ssa.op(root).postorder() {
            let Some(f) = ssa.op(op).get::<scf::For>() else { continue };
            if !ssa.op(op).results().is_empty() {
                continue;
            }
            let Some(c) = min_constant(ssa, f.upper_bound) else { continue };
            let (cond, k) = compare(cx, ssa, op, f.upper_bound, c);
            let mut map = Mapping::new();
            map.map_value(f.upper_bound, k);
            split(cx, ssa, op, cond, map);
        }
        Ok(())
    }
}

/// `scf-parallel-loop-specialization`
#[derive(Default)]
pub struct ParallelLoopSpecialization;

impl ParallelLoopSpecialization {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for ParallelLoopSpecialization {
    fn name(&self) -> &str {
        "scf-parallel-loop-specialization"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        for op in ssa.op(root).postorder() {
            let Some(p) = ssa.op(op).get::<scf::ParallelOp>() else { continue };
            if !ssa.op(op).results().is_empty() {
                continue;
            }
            let Some(consts) = p.upper_bound.iter().map(|&u| min_constant(ssa, u)).collect::<Option<Vec<i64>>>() else { continue };
            let mut map = Mapping::new();
            let mut cond: Option<ValueId> = None;
            for (&u, &c) in p.upper_bound.iter().zip(&consts) {
                let (cmp, k) = compare(cx, ssa, op, u, c);
                cond = Some(match cond {
                    Some(prev) => Build::new(ssa, cx.dialects()).value(&arith::AndI { lhs: prev, rhs: cmp, result: Ty::I1, ..Default::default() }, At::Before(op)),
                    None => cmp,
                });
                map.map_value(u, k);
            }
            let Some(cond) = cond else { continue };
            split(cx, ssa, op, cond, map);
        }
        Ok(())
    }
}

/// `scf-for-loop-range-folding`：归纳变量只被一个 `arith.addi` / `arith.muli` 用、另一个操作数在循环外定义时，
/// 把这个运算折进循环的界（乘法还折进步长，且乘数要是正的常量），反复做到不动为止（上游 `LoopRangeFolding.cpp`）。
#[derive(Default)]
pub struct ForLoopRangeFolding;

impl ForLoopRangeFolding {
    pub fn new() -> Self {
        Self
    }
}

/// `v` 在循环 `lp` 外定义
fn outside(ssa: &StaticSingleAssignment<'_>, v: ValueId, lp: OpId) -> bool {
    let Some(b) = ssa.value(v).block() else { return true };
    let parent = ssa.block(b).parent_op();
    parent != Some(lp) && parent.is_none_or(|p| !ssa.op(p).ancestors().any(|a| a == lp))
}

/// `v` 是正的整数常量
fn positive_const(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> bool {
    let ctx = ssa.ctx();
    let Some(c) = ssa.value(v).defining_op().and_then(|d| ssa.op(d).get::<arith::Constant>()) else { return false };
    ctx.attr_data(c.value).as_i64().is_some_and(|i| i > 0)
}

impl Pass for ForLoopRangeFolding {
    fn name(&self) -> &str {
        "scf-for-loop-range-folding"
    }

    fn run<'a>(&self, _cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, _exec: &MultiThreadExecutor) -> Result<(), PassError> {
        for lp in ssa.op(root).postorder() {
            let Some(f) = ssa.op(lp).get::<scf::For>() else { continue };
            let Some(&body) = ssa.region(f.region).blocks().first() else { continue };
            let iv = ssa.block(body).args()[0];
            loop {
                let Some(f) = ssa.op(lp).get::<scf::For>() else { break };
                let [u] = ssa.value(iv).uses() else { break };
                let user = u.op;
                let is_add = ssa.op(user).is::<arith::AddI>();
                if !is_add && !ssa.op(user).is::<arith::MulI>() {
                    break;
                }
                let operands = ssa.op(user).operands().to_vec();
                if !operands.iter().all(|&v| v == iv || outside(ssa, v, lp)) {
                    break;
                }
                if !is_add {
                    let m = if operands[0] == iv { operands[1] } else { operands[0] };
                    if !positive_const(ssa, m) {
                        break;
                    }
                }
                let mut fold = |to: ValueId| {
                    let mut map = Mapping::new();
                    map.map_value(iv, to);
                    let c = ssa.op_mut(user).clone_op(&mut map);
                    ssa.op_mut(c).insert(At::Before(lp));
                    ssa.op(c).results()[0]
                };
                let mut nf = f.clone();
                nf.lower_bound = fold(f.lower_bound);
                nf.upper_bound = fold(f.upper_bound);
                if !is_add {
                    nf.step = fold(f.step);
                }
                ssa.op_mut(lp).update(&nf).expect("同一个 scf.for");
                let r = ssa.op(user).results()[0];
                ssa.value_mut(r).replace_all_uses(iv);
                ssa.op_mut(user).erase();
            }
        }
        Ok(())
    }
}
