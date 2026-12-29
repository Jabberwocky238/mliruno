//! `ForToWhileLoop`：`scf.for` 改写成 `scf.while`（MLIR 的 `-scf-for-to-while`，`ForToWhile.cpp`）：
//!
//! ```mlir
//! %r:2 = scf.while (%i = %lb, %a = %init) : (index, f32) -> (index, f32) {
//!   %c = arith.cmpi slt, %i, %ub : index          // `unsigned` 时为 ult
//!   scf.condition(%c) %i, %a : index, f32
//! } do {
//! ^bb0(%i: index, %a: f32):
//!   %next = arith.addi %i, %step : index
//!   ..                                            // 原循环体
//!   scf.yield %next, %v : index, f32
//! }
//! ```
//!
//! 同上游：规则交给贪心驱动（同时折叠、删死代码，region 化简为 aggressive）；`scf.while` 带上原 `scf.for` 的属性。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{OpId, Ty, TypeData};
use mlirformat::dialects::{arith, scf};
use mlircontext::{At, StaticSingleAssignment};

use super::Canonicalize;
use crate::{Pass, PassCx, PassError, RegionSimplify, Rewriter, Rule, RuleTable};

/// `scf.for` → `scf.while`
pub struct ForToWhileLoop {
    driver: Canonicalize,
}

impl Default for ForToWhileLoop {
    fn default() -> Self {
        Self::new()
    }
}

impl ForToWhileLoop {
    pub fn new() -> Self {
        let mut driver = Canonicalize::new().region_simplify(RegionSimplify::Aggressive);
        let rules = driver.rules_mut();
        *rules = RuleTable::new();
        rules.add(ForLoopLowering);
        Self { driver }
    }
}

impl Pass for ForToWhileLoop {
    fn name(&self) -> &str {
        "scf-for-to-while"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, root: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, root, exec)
    }
}

/// 上游 `ForLoopLoweringPattern`
struct ForLoopLowering;

impl<'a> Rule<'a> for ForLoopLowering {
    type Root = scf::For;

    fn rewrite(&self, r: &scf::For, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(&body) = rw.ssa().region(r.region).blocks().first() else { return false };
        let iv_ty = rw.ssa().value(rw.ssa().block(body).args()[0]).ty().clone().into_static();
        let mut types: Vec<Ty> = alloc::vec![iv_ty];
        types.extend(r.init_args.iter().map(|&v| rw.ssa().value(v).ty().clone().into_static()));
        let mut inits = alloc::vec![r.lower_bound];
        inits.extend_from_slice(&r.init_args);
        let results_ty: Vec<Ty> = (&types).iter().map(|t| rw.ssa().cfg().interners().legacy_ty(t)).collect();
        let w = rw.create(&scf::While { inits, results: results_ty, attrs: r.attrs.clone(), ..Default::default() }, op);
        let (before_r, after_r) = { let rs = rw.ssa().op(w).regions(); (rs[0], rs[1]) };
        // before：比较归纳变量与上界，把参数原样交给 after
        let before = rw.add_block(before_r);
        let bargs: Vec<_> = types.iter().map(|t| { let h_ty = rw.ssa().cfg().interners().legacy_ty(&t); rw.add_arg(before, h_ty) }).collect();
        let predicate = if r.unsigned_cmp { arith::CmpIPredicate::ult } else { arith::CmpIPredicate::slt };
        let cmp = rw.create_at(&arith::CmpI { predicate, lhs: bargs[0], rhs: r.upper_bound, result: Ty::I1, ..Default::default() }, At::End(before));
        let cond = rw.ssa().op(cmp).result(0);
        rw.create_at(&scf::ConditionOp { condition: cond, args: bargs, ..Default::default() }, At::End(before));
        // after：先算下一个归纳变量，再接上原循环体
        let after = rw.add_block(after_r);
        let aargs: Vec<_> = types.iter().map(|t| { let h_ty = rw.ssa().cfg().interners().legacy_ty(&t); rw.add_arg(after, h_ty) }).collect();
        let result_ty = rw.ssa().cfg().interners().legacy_ty(&types[0]);
        let inc = rw.create_at(&arith::AddI { lhs: aargs[0], rhs: r.step, result: result_ty, ..Default::default() }, At::End(after));
        let next = rw.ssa().op(inc).result(0);
        rw.merge_blocks(body, after, &aargs);
        let yields: Vec<OpId> = rw.ssa().block(after).ops().filter(|&o| rw.ssa().op(o).is::<scf::YieldOp>()).collect();
        for y in yields {
            let Some(old) = rw.ssa().op(y).get::<scf::YieldOp>() else { continue };
            let mut results = alloc::vec![next];
            results.extend_from_slice(&old.results);
            rw.update(y, &scf::YieldOp { results, ..old.clone() });
        }
        let results: Vec<_> = rw.ssa().op(w).results()[1..].to_vec();
        rw.replace(op, &results);
        true
    }
}
