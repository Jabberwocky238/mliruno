//! `ScfForLoopCanonicalization`：结合循环范围的规范化（MLIR 的 `-scf-for-loop-canonicalization`，
//! `SCF/Transforms/LoopCanonicalization.cpp`）。规则同上游 `populateSCFForLoopCanonicalizationPatterns`：
//!
//! - `affine.min` / `affine.max`（上游 `canonicalizeMinMaxOpInLoop`）：操作数里的循环变量（`scf.for` / `scf.parallel` /
//!   `scf.forall`）取值在 `[lb, lb + step·⌊(ub − lb − 1) / step⌋]` 内的整数（同上游加的约束：不用"与 lb 同余"）。
//!   其余操作数是常量、各循环的上下界与步长也是常量时，逐个整数点求值：某个结果处处不大于（max 为不小于）其余结果，
//!   就把 op 换成只有这个结果的 `affine.apply`；范围为空（无效循环）、点太多、有不是常量的其它操作数时不动。
//!   上游用 Presburger 做整数判空，常量范围下与逐点求值等价；符号范围上游也多半证不出（步长须是常量）。
//! - `tensor.dim` / `memref.dim` 的源是 `scf.for` 的迭代参数或结果、且循环保形状（yield 的值沿 `insert_slice` 的 dest、
//!   内层保形状的 `scf.for` 回溯到这个迭代参数）时，改成对应的 init。

use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, ValueId, AttrTrait};
use mlirformat::AffineMap;
use mlirformat::dialects::{affine, memref, scf, tensor};
use mlircontext::{Def, StaticSingleAssignment};

use super::Canonicalize;
use crate::passes::affine_apply::Ofr;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

pub struct ScfForLoopCanonicalization {
    driver: Canonicalize,
}

impl Default for ScfForLoopCanonicalization {
    fn default() -> Self {
        let mut rules = RuleTable::new();
        rules.add(MinInLoop).add(MaxInLoop).add(TensorDimOfLoop).add(MemRefDimOfLoop);
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = rules;
        Self { driver }
    }
}

impl ScfForLoopCanonicalization {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Pass for ScfForLoopCanonicalization {
    fn name(&self) -> &str {
        "scf-for-loop-canonicalization"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

/// 逐点求值最多试这么多个点
const MAX_POINTS: u64 = 1 << 16;

/// 循环变量 `iv` 的（下界, 上界, 步长）
fn loop_range(rw: &Rewriter<'_, '_>, iv: ValueId) -> Option<(Ofr, Ofr, Ofr)> {
    let ctx = rw.ctx();
    let ssa = rw.ssa();
    let Def::Arg(block, k) = ssa.value(iv).def() else { return None };
    let parent = ssa.block(block).parent_op()?;
    let k = k as usize;
    let o = ssa.op(parent);
    if let Some(f) = o.get::<scf::For>() {
        return (k == 0).then_some((Ofr::V(f.lower_bound), Ofr::V(f.upper_bound), Ofr::V(f.step)));
    }
    if let Some(p) = o.get::<scf::ParallelOp>() {
        return Some((Ofr::V(*p.lower_bound.get(k)?), Ofr::V(*p.upper_bound.get(k)?), Ofr::V(*p.step.get(k)?)));
    }
    if let Some(f) = o.get::<scf::ForallOp>() {
        let lb = Ofr::mixed_attr(ctx, f.static_lower_bound, &f.dynamic_lower_bound);
        let ub = Ofr::mixed_attr(ctx, f.static_upper_bound, &f.dynamic_upper_bound);
        let st = Ofr::mixed_attr(ctx, f.static_step, &f.dynamic_step);
        // `scf.forall (%i) in (%n)` 只写上界：下界 0、步长 1
        let lb = lb.get(k).copied().unwrap_or(Ofr::C(0));
        let st = st.get(k).copied().unwrap_or(Ofr::C(1));
        return Some((lb, *ub.get(k)?, st));
    }
    None
}

fn constant(rw: &Rewriter<'_, '_>, x: Ofr) -> Option<i64> {
    match x {
        Ofr::C(k) => Some(k),
        Ofr::V(v) => rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), v)?.scalar_i64(),
    }
}

/// `affine.min`（`min`）/ `affine.max` 的结果里处处最小（最大）的那个的下标
fn extreme_result(rw: &Rewriter<'_, '_>, map: &AffineMap, operands: &[ValueId], min: bool) -> Option<usize> {
    // 各操作数的取值：常量为一个点，循环变量为整数区间
    let mut ranges: Vec<(i64, i64)> = Vec::new();
    for &v in operands {
        if let Some(k) = constant(rw, Ofr::V(v)) {
            ranges.push((k, k));
            continue;
        }
        let (lb, ub, step) = loop_range(rw, v)?;
        let (lb, ub, step) = (constant(rw, lb)?, constant(rw, ub)?, constant(rw, step)?);
        if step <= 0 || lb >= ub {
            return None;
        }
        let last = lb.checked_add(step.checked_mul((ub - lb - 1).div_euclid(step))?)?;
        ranges.push((lb, last));
    }
    let points = ranges.iter().try_fold(1u64, |n, &(a, b)| n.checked_mul(u64::try_from(b - a + 1).ok()?))?;
    if points > MAX_POINTS {
        return None;
    }
    let n = map.results.len();
    let mut candidates: Vec<bool> = vec![true; n];
    let mut point: Vec<i64> = ranges.iter().map(|r| r.0).collect();
    loop {
        let consts: Vec<Option<i64>> = point.iter().map(|&x| Some(x)).collect();
        let values = map.constant_fold(&consts).ok()??;
        let best = if min { values.iter().min()? } else { values.iter().max()? };
        for (c, v) in candidates.iter_mut().zip(&values) {
            *c &= v == best;
        }
        // 下一个点
        let mut i = 0;
        loop {
            if i == point.len() {
                return candidates.iter().position(|&c| c);
            }
            if point[i] < ranges[i].1 {
                point[i] += 1;
                break;
            }
            point[i] = ranges[i].0;
            i += 1;
        }
    }
}

/// 换成只有第 `i` 个结果的 `affine.apply`
fn replace_by_result(rw: &mut Rewriter<'_, '_>, op: OpId, map: &AffineMap, operands: &[ValueId], i: usize) -> bool {
    let ctx = rw.ctx();
    let one = AffineMap { dims: map.dims, syms: map.syms, results: vec![map.results[i].clone()] };
    rw.replace_with(op, &affine::ApplyOp { map: one.attr(ctx), map_operands: operands.to_vec(), result: Ty::INDEX, ..Default::default() });
    true
}

struct MinInLoop;

impl<'a> Rule<'a> for MinInLoop {
    type Root = affine::MinOp;

    fn rewrite(&self, x: &affine::MinOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(map) = AffineMap::of(x.map, ctx) else { return false };
        match extreme_result(rw, &map, &x.operands, true) {
            Some(i) => replace_by_result(rw, op, &map, &x.operands, i),
            None => false,
        }
    }
}

struct MaxInLoop;

impl<'a> Rule<'a> for MaxInLoop {
    type Root = affine::MaxOp;

    fn rewrite(&self, x: &affine::MaxOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let Some(map) = AffineMap::of(x.map, ctx) else { return false };
        match extreme_result(rw, &map, &x.operands, false) {
            Some(i) => replace_by_result(rw, op, &map, &x.operands, i),
            None => false,
        }
    }
}

/// `scf.for` 第 `k` 个迭代参数保形状（上游 `isShapePreserving`）
fn shape_preserving(ssa: &StaticSingleAssignment<'_>, f: OpId, k: usize) -> bool {
    let Some(fo) = ssa.op(f).get::<scf::For>() else { return false };
    let Some(&body) = ssa.region(fo.region).blocks().first() else { return false };
    let Some(&iter_arg) = ssa.block(body).args().get(k + 1) else { return false };
    let Some(term) = ssa.block(body).last_op() else { return false };
    let Some(&yielded) = ssa.op(term).operands().get(k) else { return false };
    let mut value = yielded;
    loop {
        if value == iter_arg {
            return true;
        }
        let Def::Result(d, r) = ssa.value(value).def() else { return false };
        let o = ssa.op(d);
        if let Some(s) = o.get::<tensor::InsertSliceOp>() {
            value = s.dest;
        } else if let Some(inner) = o.get::<scf::For>() {
            if !shape_preserving(ssa, d, r as usize) {
                return false;
            }
            let Some(&init) = inner.init_args.get(r as usize) else { return false };
            value = init;
        } else {
            return false;
        }
    }
}

/// `dim` 的源是 `scf.for` 保形状的迭代参数或结果时对应的 init（上游 `DimOfIterArgFolder` / `DimOfLoopResultFolder`）
fn init_of(ssa: &StaticSingleAssignment<'_>, source: ValueId) -> Option<ValueId> {
    let (f, k) = match ssa.value(source).def() {
        Def::Arg(b, k) => {
            let f = ssa.block(b).parent_op()?;
            ssa.op(f).get::<scf::For>()?;
            (f, (k as usize).checked_sub(1)?)
        }
        Def::Result(f, k) => {
            ssa.op(f).get::<scf::For>()?;
            (f, k as usize)
        }
        Def::Forward(_) => return None,
    };
    if !shape_preserving(ssa, f, k) {
        return None;
    }
    ssa.op(f).get::<scf::For>()?.init_args.get(k).copied()
}

struct TensorDimOfLoop;

impl<'a> Rule<'a> for TensorDimOfLoop {
    type Root = tensor::DimOp;

    fn rewrite(&self, x: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(init) = init_of(rw.ssa(), x.source) else { return false };
        rw.set_operand(op, 0, init);
        true
    }
}

struct MemRefDimOfLoop;

impl<'a> Rule<'a> for MemRefDimOfLoop {
    type Root = memref::DimOp;

    fn rewrite(&self, x: &memref::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(init) = init_of(rw.ssa(), x.source) else { return false };
        rw.set_operand(op, 0, init);
        true
    }
}
