//! `ForLoopSpecialization`（`scf-for-loop-specialization`）与 `ParallelLoopSpecialization`
//! （`scf-parallel-loop-specialization`）：上界由带常量结果的 `affine.min` 给出时，复制出一份上界就是这个常量的循环，
//! 用 `scf.if` 按"上界 == 常量"二选一（上游 `LoopSpecialization.cpp`）。常量上界的那份之后好完全展开、向量化。
//!
//! - 常量取 `affine.min` 映射里常量结果的最小值；没有常量结果的不动。`scf.parallel` 要求每一维都这样。
//! - 同上游：then 里是把上界换成常量的克隆，else 里是原样的克隆；比较与常量放在循环前。
//! - 上游不处理有结果的循环（`scf.if` 没有结果），这里也跳过。

use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, RegionId, Ty, ValueId, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::{affine, arith, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use crate::{Pass, PassRewriter, PassError};

/// `bound` 由 `affine.min` 定义时，它映射里常量结果的最小值
fn min_constant(ssa: &StaticSingleAssignment<'_>, bound: ValueId) -> Option<i64> {
    let ctx = ssa.ctx();
    let m = ssa.value(bound).defining_op().and_then(|d| ssa.op(d).get::<affine::MinOp>())?;
    let map = AffineMap::of(m.map, ctx)?;
    map.results.iter().filter_map(|e| if let AffineExpr::Const(c) = e { Some(*c) } else { None }).min()
}

/// 在 `op` 前建 `scf.if cond`，then 放带 `map` 的克隆、else 放原样的克隆，再删掉 `op`
fn split(rw: &mut PassRewriter<'_, '_>, op: OpId, cond: ValueId, mut map: Mapping) {
    let if_op = rw.create_at(&scf::If { condition: cond, ..Default::default() }, At::Before(op));
    let regions: Vec<RegionId> = rw.ssa().op(if_op).regions().to_vec();
    for (i, r) in regions.into_iter().enumerate() {
        let b = rw.add_block(r);
        if i == 0 {
            rw.clone(op, &mut map, At::End(b));
        } else {
            rw.clone(op, &mut Mapping::new(), At::End(b));
        }
        rw.create_at(&scf::YieldOp::default(), At::End(b));
    }
    rw.erase(op);
}

/// 常量 `c`（类型 `ty`）与 `bound` 相等的比较，放在 `op` 前；返回（比较，常量）
fn compare(rw: &mut PassRewriter<'_, '_>, op: OpId, bound: ValueId, c: i64) -> (ValueId, ValueId) {
    let ctx = rw.ctx();
    let ty = rw.ssa().value(bound).ty();
    let ty: Ty = ty;
    let k = rw.new_value(&arith::Constant { value: ctx.attr(AttrData::int(c.into(), Some(ty))), result: ty, ..Default::default() }, At::Before(op));
    let cmp = rw.new_value(&arith::CmpI { predicate: arith::CmpIPredicate::eq, lhs: bound, rhs: k, result: Ty::I1, ..Default::default() }, At::Before(op));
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

impl<E: Executor + Sync> Pass<E> for ForLoopSpecialization {
    fn name(&self) -> &str {
        "scf-for-loop-specialization"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        for op in rw.ssa().op(root).postorder() {
            let Some(f) = rw.ssa().op(op).get::<scf::For>() else { continue };
            if !rw.ssa().op(op).results().is_empty() {
                continue;
            }
            let Some(c) = min_constant(rw.ssa(), f.upper_bound) else { continue };
            let (cond, k) = compare(rw, op, f.upper_bound, c);
            let mut map = Mapping::new();
            map.map_value(f.upper_bound, k);
            split(rw, op, cond, map);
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

impl<E: Executor + Sync> Pass<E> for ParallelLoopSpecialization {
    fn name(&self) -> &str {
        "scf-parallel-loop-specialization"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        for op in rw.ssa().op(root).postorder() {
            let Some(p) = rw.ssa().op(op).get::<scf::ParallelOp>() else { continue };
            if !rw.ssa().op(op).results().is_empty() {
                continue;
            }
            let Some(consts) = p.upper_bound.iter().map(|&u| min_constant(rw.ssa(), u)).collect::<Option<Vec<i64>>>() else { continue };
            let mut map = Mapping::new();
            let mut cond: Option<ValueId> = None;
            for (&u, &c) in p.upper_bound.iter().zip(&consts) {
                let (cmp, k) = compare(rw, op, u, c);
                cond = Some(match cond {
                    Some(prev) => rw.new_value(&arith::AndI { lhs: prev, rhs: cmp, result: Ty::I1, ..Default::default() }, At::Before(op)),
                    None => cmp,
                });
                map.map_value(u, k);
            }
            let Some(cond) = cond else { continue };
            split(rw, op, cond, map);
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

impl<E: Executor + Sync> Pass<E> for ForLoopRangeFolding {
    fn name(&self) -> &str {
        "scf-for-loop-range-folding"
    }

    fn run(&self, _: &E, rw: &mut PassRewriter<'_, '_>, root: OpId) -> Result<(), PassError> {
        for lp in rw.ssa().op(root).postorder() {
            let Some(f) = rw.ssa().op(lp).get::<scf::For>() else { continue };
            let Some(&body) = rw.ssa().region(f.region).blocks().first() else { continue };
            let iv = rw.ssa().block(body).args()[0];
            loop {
                let Some(f) = rw.ssa().op(lp).get::<scf::For>() else { break };
                let [u] = rw.ssa().value(iv).uses() else { break };
                let user = u.op;
                let is_add = rw.ssa().op(user).is::<arith::AddI>();
                if !is_add && !rw.ssa().op(user).is::<arith::MulI>() {
                    break;
                }
                let operands = rw.ssa().op(user).operands().to_vec();
                if !operands.iter().all(|&v| v == iv || outside(rw.ssa(), v, lp)) {
                    break;
                }
                if !is_add {
                    let m = if operands[0] == iv { operands[1] } else { operands[0] };
                    if !positive_const(rw.ssa(), m) {
                        break;
                    }
                }
                let mut fold = |to: ValueId| {
                    let mut map = Mapping::new();
                    map.map_value(iv, to);
                    let c = rw.clone(user, &mut map, At::Before(lp));
                    rw.ssa().op(c).results()[0]
                };
                let mut nf = f.clone();
                nf.lower_bound = fold(f.lower_bound);
                nf.upper_bound = fold(f.upper_bound);
                if !is_add {
                    nf.step = fold(f.step);
                }
                assert!(rw.update(lp, &nf), "同一个 scf.for");
                let r = rw.ssa().op(user).results()[0];
                rw.replace_all_uses(r, iv);
                rw.erase(user);
            }
        }
        Ok(())
    }
}
