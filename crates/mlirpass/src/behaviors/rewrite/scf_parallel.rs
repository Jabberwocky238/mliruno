//! `scf.parallel` 的规范化规则（MLIR `SCF.cpp`）

use alloc::vec::Vec;

use mlircontext::{IntoStatic, OpId, ValueId};
use mlirformat::dialects::scf;
use mlirformat::{At, Mapping};

use crate::behaviors::region_branch::Bound;
use super::bounds::trips;
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(ParallelOpSingleOrZeroIterationDimsFolder);
    t.add(MergeNestedParallelLoops);
}

/// 循环体块
fn body(rw: &Rewriter<'_, '_>, region: mlircontext::RegionId) -> Option<mlircontext::BlockId> {
    rw.ssa().region(region).blocks().first().copied()
}

/// 只迭代 0 次的维让整个循环消失；只迭代 1 次的维去掉、归纳变量换成下界（MLIR 的
/// `ParallelOpSingleOrZeroIterationDimsFolder`）
struct ParallelOpSingleOrZeroIterationDimsFolder;

impl<'a> Rule<'a> for ParallelOpSingleOrZeroIterationDimsFolder {
    type Root = scf::ParallelOp;

    fn rewrite(&self, r: &scf::ParallelOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(b) = body(rw, r.region) else { return false };
        let ivs = rw.ssa().block(b).args().to_vec();
        let mut map = Mapping::default();
        let (mut lbs, mut ubs, mut steps) = (Vec::new(), Vec::new(), Vec::new());
        for (i, &iv) in ivs.iter().enumerate().take(r.lower_bound.len()) {
            let (lb, ub, step) = (r.lower_bound[i], r.upper_bound[i], r.step[i]);
            match trips(rw, Bound::Value(lb), Bound::Value(ub), Bound::Value(step)) {
                Some(0) => {
                    rw.replace(op, &r.init_vals);
                    return true;
                }
                Some(1) => {
                    map.map_value(iv, lb);
                    continue;
                }
                _ => {}
            }
            lbs.push(lb);
            ubs.push(ub);
            steps.push(step);
        }
        if lbs.len() == r.lower_bound.len() {
            return false;
        }

        if lbs.is_empty() {
            // 每一维都只迭代一次：把循环体与各归约块依次克隆到循环前
            let ops: Vec<OpId> = rw.ssa().block(b).ops().collect();
            let (&term, body_ops) = ops.split_last().expect("循环体以 scf.reduce 结尾");
            for &o in body_ops {
                rw.clone(o, &mut map, At::Before(op));
            }
            let Some(reduce) = rw.ssa().op(term).get::<scf::ReduceOp>() else { return false };
            let mut results = Vec::with_capacity(r.init_vals.len());
            for (i, &red) in reduce.reductions.iter().enumerate() {
                let rb = body(rw, red).expect("归约 region 有块");
                let args = rw.ssa().block(rb).args().to_vec();
                map.map_value(args[0], r.init_vals[results.len()]);
                map.map_value(args[1], map.value(reduce.operands[i]));
                let ops: Vec<OpId> = rw.ssa().block(rb).ops().collect();
                let (&ret, red_ops) = ops.split_last().expect("归约块以 scf.reduce.return 结尾");
                for &o in red_ops {
                    rw.clone(o, &mut map, At::Before(op));
                }
                let Some(ret) = rw.ssa().op(ret).get::<scf::ReduceReturnOp>() else { return false };
                results.push(map.value(ret.result));
            }
            rw.replace(op, &results);
            return true;
        }

        // 换成低维的 scf.parallel：克隆循环体，去掉的维的归纳变量已映射到下界
        let results = r.results.clone();
        let new_op = rw.create(
            &scf::ParallelOp {
                lower_bound: lbs,
                upper_bound: ubs,
                step: steps,
                init_vals: r.init_vals.clone(),
                results,
                ..Default::default()
            },
            op,
        );
        let nr = rw.ssa().op(new_op).region(0);
        rw.clone_region(r.region, nr, &mut map);
        let res = rw.ssa().op(new_op).results().to_vec();
        rw.replace(op, &res);
        true
    }
}

/// 外层循环体里只有一个内层 `scf.parallel`（都没有归约、内层界不用外层归纳变量）时合成一个（MLIR 的
/// `MergeNestedParallelLoops`）
struct MergeNestedParallelLoops;

impl<'a> Rule<'a> for MergeNestedParallelLoops {
    type Root = scf::ParallelOp;

    fn rewrite(&self, r: &scf::ParallelOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(outer_body) = body(rw, r.region) else { return false };
        if ssa.block(outer_body).len() != 2 {
            return false;
        }
        let Some(inner_op) = ssa.block(outer_body).first_op() else { return false };
        let Some(inner) = ssa.op(inner_op).get::<scf::ParallelOp>() else { return false };
        let outer_args = ssa.block(outer_body).args().to_vec();
        if outer_args.iter().any(|a| inner.lower_bound.contains(a) || inner.upper_bound.contains(a) || inner.step.contains(a)) {
            return false;
        }
        if !r.init_vals.is_empty() || !inner.init_vals.is_empty() {
            return false;
        }
        let Some(inner_body) = body(rw, inner.region) else { return false };
        let inner_args = rw.ssa().block(inner_body).args().to_vec();

        let cat = |a: &[ValueId], b: &[ValueId]| -> Vec<ValueId> { a.iter().chain(b).copied().collect() };
        let new_op = rw.create(
            &scf::ParallelOp {
                lower_bound: cat(&r.lower_bound, &inner.lower_bound),
                upper_bound: cat(&r.upper_bound, &inner.upper_bound),
                step: cat(&r.step, &inner.step),
                ..Default::default()
            },
            op,
        );
        let nr = rw.ssa().op(new_op).region(0);
        let nb = rw.add_block(nr);
        let index = mlircontext::Type::Index.into_static();
        let ivs: Vec<ValueId> = (0..outer_args.len() + inner_args.len()).map(|_| { let h_ty = rw.ssa().interners().legacy_ty(&index); rw.add_arg(nb, h_ty) }).collect();
        let mut map = Mapping::default();
        for (&a, &v) in outer_args.iter().chain(&inner_args).zip(&ivs) {
            map.map_value(a, v);
        }
        let ops: Vec<OpId> = rw.ssa().block(inner_body).ops().collect();
        for &o in &ops[..ops.len().saturating_sub(1)] {
            rw.clone(o, &mut map, At::End(nb));
        }
        rw.create_at(&scf::ReduceOp::default(), At::End(nb));
        rw.replace(op, &[]);
        true
    }
}
