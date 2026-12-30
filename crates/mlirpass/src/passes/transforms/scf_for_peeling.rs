//! `ForLoopPeeling`（`scf-for-loop-peeling`）：把 `scf.for` 的一部分迭代剥成单独的循环（上游 `LoopSpecialization.cpp`）。
//!
//! - `peel-front=true`：剥出第一次迭代（`peelForLoopFirstIteration`）——前一个循环跑 `[lb, lb + step)`，原循环从
//!   `lb + step` 接着跑，迭代参数接上前一个循环的结果。静态知道至多迭代一次的不剥。
//! - 缺省（剥尾）：步长整除不了迭代区间时，主循环跑到 `ub - (ub - lb) mod step`，剩下不满一步的部分剥成后一个循环
//!   （`peelForLoop`）。上游接着用仿射约束化简两个循环里的 `affine.min` / `affine.max`（`rewritePeeledMinMaxOp`），
//!   这里还没有做。
//! - `skip-partial`（缺省开）：剥尾时不再剥已剥出的尾循环里面的循环。
//! - 同上游：规则交给贪心驱动（同时折叠），剥过的循环用属性标记免得再剥，结束后删掉标记。`unsigned` 比较的循环不剥。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, Sym, OpId, Ty, ValueId, Context, AttrTrait};
use mlirformat::{AffineExpr, AffineMap};
use mlirformat::dialects::{affine, scf};
use mlircontext::{At, Mapping, StaticSingleAssignment};

use super::Canonicalize;
use crate::passes::affine_apply::{MapComposer, Ofr};
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 剥过的循环（两个都标）
const PEELED: &str = "__peeled_loop__";
/// 剥出来的那个循环
const PARTIAL: &str = "__partial_iteration__";

/// `scf-for-loop-peeling`
pub struct ForLoopPeeling {
    driver: Canonicalize,
}

impl Default for ForLoopPeeling {
    fn default() -> Self {
        Self::new(false, true)
    }
}

impl ForLoopPeeling {
    /// 选项 `peel-front`、`skip-partial`
    pub fn new(peel_front: bool, skip_partial: bool) -> Self {
        let mut driver = Canonicalize::new();
        let rules = driver.rules_mut();
        *rules = RuleTable::new();
        rules.add(Peel { peel_front, skip_partial });
        Self { driver }
    }
}

impl Pass for ForLoopPeeling {
    fn name(&self) -> &str {
        "scf-for-loop-peeling"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        self.driver.run(cx, ssa, root, exec)?;
        // 删掉标记
        for o in ssa.op(root).preorder().collect::<Vec<_>>() {
            let Some(mut f) = ssa.op(o).get::<scf::For>() else { continue };
            if f.attrs.iter().any(|a| has_label(ctx, a)) {
                f.attrs.retain(|a| !has_label(ctx, a));
                ssa.op_mut(o).update(&f).expect("同一个 scf.for");
            }
        }
        Ok(())
    }
}

fn has_label(ctx: &Context, a: &(Sym, Attr)) -> bool {
    ctx.sym_str(a.0) == PEELED || ctx.sym_str(a.0) == PARTIAL
}

fn label(ctx: &Context, name: &'static str) -> (Sym, Attr) {
    (ctx.sym(&name), ctx.attr(AttrData::Unit))
}

/// 上游 `ForLoopPeelingPattern`
struct Peel {
    peel_front: bool,
    skip_partial: bool,
}

impl Peel {
    /// 常量整数操作数
    fn konst(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<i64> {
        match MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors()).ofr(v) {
            Ofr::C(c) => Some(c),
            Ofr::V(_) => None,
        }
    }

    /// `affine.apply map(operands)`（之后由驱动折叠）
    fn apply(rw: &mut Rewriter<'_, '_>, map: AffineMap, operands: Vec<ValueId>, before: OpId) -> ValueId {
        let ctx = rw.ctx();
        rw.create_value(&affine::ApplyOp { map: map.attr(ctx), map_operands: operands, result: Ty::INDEX, ..Default::default() }, before)
    }

    /// 克隆循环 `op` 放到 `at`
    fn clone_loop(rw: &mut Rewriter<'_, '_>, op: OpId, at: At) -> (OpId, scf::For) {
        let c = rw.clone(op, &mut Mapping::default(), at);
        let f = rw.ssa().op(c).get::<scf::For>().expect("克隆的 scf.for");
        (c, f)
    }

    /// 上游 `peelForLoopFirstIteration`
    fn peel_front(&self, r: &scf::For, op: OpId, rw: &mut Rewriter<'_, '_>) -> Option<OpId> {
        let ctx = rw.ctx();
        let (lb, ub, step) = (Self::konst(rw, r.lower_bound), Self::konst(rw, r.upper_bound), Self::konst(rw, r.step));
        if let (Some(l), Some(u), Some(s)) = (lb, ub, step) {
            if s != 0 && (u - l) as f64 / s as f64 <= 1.0 {
                return None;
            }
        }
        // 新界：lb + step
        let map = AffineMap { dims: 0, syms: 2, results: alloc::vec![AffineExpr::Sym(0).add(AffineExpr::Sym(1))] };
        let split = Self::apply(rw, map, alloc::vec![r.lower_bound, r.step], op);
        let (first, mut f) = Self::clone_loop(rw, op, At::Before(op));
        f.upper_bound = split;
        f.attrs.push(label(ctx, PEELED));
        f.attrs.push(label(ctx, PARTIAL));
        rw.update(first, &f);
        let mut m = r.clone();
        m.init_args = rw.ssa().op(first).results().to_vec();
        m.lower_bound = split;
        m.attrs.push(label(ctx, PEELED));
        rw.update(op, &m);
        Some(first)
    }

    /// 上游 `peelForLoop`（不含之后的 `affine.min` / `affine.max` 化简）
    fn peel_back(&self, r: &scf::For, op: OpId, rw: &mut Rewriter<'_, '_>) -> Option<OpId> {
        let ctx = rw.ctx();
        let (lb, ub, step) = (Self::konst(rw, r.lower_bound), Self::konst(rw, r.upper_bound), Self::konst(rw, r.step));
        if step.is_some_and(|s| s <= 1) {
            return None;
        }
        if let (Some(l), Some(u), Some(s)) = (lb, ub, step) {
            if (u - l) % s == 0 {
                return None;
            }
        }
        let (s0, s1, s2) = (AffineExpr::Sym(0), AffineExpr::Sym(1), AffineExpr::Sym(2));
        let operands = alloc::vec![r.lower_bound, r.upper_bound, r.step];
        let rem = AffineMap { dims: 0, syms: 3, results: alloc::vec![s1.clone().sub(s0.clone()).modulo(s2.clone())] };
        let composer = MapComposer::new(rw.ctx(), rw.dialects(), rw.ssa(), rw.behaviors());
        if composer.fold(&rem, &operands) == Some(Ofr::C(0)) {
            return None;
        }
        // 新上界：ub - (ub - lb) mod step
        let map = AffineMap { dims: 0, syms: 3, results: alloc::vec![s1.clone().sub(s1.sub(s0).modulo(s2))] };
        let split = Self::apply(rw, map, operands, op);
        let (partial, mut p) = Self::clone_loop(rw, op, At::After(op));
        let results = rw.ssa().op(op).results().to_vec();
        let partial_results = rw.ssa().op(partial).results().to_vec();
        for (&a, &b) in results.iter().zip(&partial_results) {
            rw.replace_all_uses(a, b);
        }
        p.lower_bound = split;
        p.init_args = results;
        p.attrs.push(label(ctx, PEELED));
        p.attrs.push(label(ctx, PARTIAL));
        rw.update(partial, &p);
        let mut m = r.clone();
        m.upper_bound = split;
        m.attrs.push(label(ctx, PEELED));
        rw.update(op, &m);
        Some(partial)
    }
}

impl<'a> Rule<'a> for Peel {
    type Root = scf::For;

    fn rewrite(&self, r: &scf::For, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        if r.unsigned_cmp || r.attrs.iter().any(|a| ctx.sym_str(a.0) == PEELED) {
            return false;
        }
        // 界不是 index 时 affine.apply 不能用
        if rw.ssa().value(r.lower_bound).ty() != mlircontext::Ty::INDEX {
            return false;
        }
        if self.peel_front {
            return self.peel_front(r, op, rw).is_some();
        }
        if self.skip_partial {
            let inside_partial = rw.ssa().op(op).ancestors().any(|a| rw.ssa().op(a).get::<scf::For>().is_some_and(|f| f.attrs.iter().any(|x| ctx.sym_str(x.0) == PARTIAL)));
            if inside_partial {
                return false;
            }
        }
        self.peel_back(r, op, rw).is_some()
    }
}
