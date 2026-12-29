//! `scf.forall` 的规范化规则（MLIR `SCF.cpp`）。
//!
//! 并行合并 op（MLIR 问 `ParallelCombiningOpInterface`）目前只有 `tensor.parallel_insert_slice`：
//! 它的目标操作数是第 1 个。

use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, BlockId, OpId, Ty, TypeData, ValueId};
use mlirformat::dialects::{scf, tensor};
use mlircontext::{At, Def, Mapping, StaticSingleAssignment};

use crate::behaviors::region_branch::Bound;
use super::bounds::{bound_value, fold_constants, mixed, preserves_static_information, split, trips};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(DimOfForallOp);
    t.add(FoldTensorCastOfOutputIntoForallOp);
    t.add(ForallOpControlOperandsFolder);
    t.add(ForallOpIterArgsFolder);
    t.add(ForallOpSingleOrZeroIterationDimsFolder);
    t.add(ForallOpReplaceConstantInductionVar);
}

/// `scf.forall` 拆开看：三列界、循环体块、归纳变量个数
struct Parts {
    lb: Vec<Bound>,
    ub: Vec<Bound>,
    step: Vec<Bound>,
    body: BlockId,
}

fn parts(ssa: &StaticSingleAssignment<'_>, r: &scf::ForallOp) -> Option<Parts> {
    Some(Parts {
        lb: mixed(&r.static_lower_bound, &r.dynamic_lower_bound),
        ub: mixed(&r.static_upper_bound, &r.dynamic_upper_bound),
        step: mixed(&r.static_step, &r.dynamic_step),
        body: *ssa.region(r.region).blocks().first()?,
    })
}

/// 循环体末尾的 `scf.forall.in_parallel` 与它里面的 op
fn yielding_ops(ssa: &StaticSingleAssignment<'_>, body: BlockId) -> (Option<OpId>, Vec<OpId>) {
    let Some(t) = ssa.block(body).last_op() else { return (None, Vec::new()) };
    let Some(term) = ssa.op(t).get::<scf::InParallelOp>() else { return (None, Vec::new()) };
    let ops = ssa.region(term.region).blocks().first().map(|&b| ssa.block(b).ops().collect()).unwrap_or_default();
    (Some(t), ops)
}

/// 写到共享输出块参数 `arg` 的并行合并 op（MLIR 的 `getCombiningOps`）
fn combining_ops(ssa: &StaticSingleAssignment<'_>, body: BlockId, arg: ValueId) -> Vec<OpId> {
    yielding_ops(ssa, body)
        .1
        .into_iter()
        .filter(|&o| ssa.op(o).is::<tensor::ParallelInsertSliceOp>() && ssa.op(o).operand(1) == arg)
        .collect()
}

fn type_of(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Ty {
    ssa.value(v).ty().clone().into_static()
}

/// 按三列界与共享输出新建 `scf.forall`（region 为空）
fn create_forall(rw: &mut Rewriter<'_, '_>, lb: &[Bound], ub: &[Bound], step: &[Bound], outputs: Vec<ValueId>, mapping: Option<Attr>, before: OpId) -> OpId {
    let (dynamic_lower_bound, static_lower_bound) = split(lb);
    let (dynamic_upper_bound, static_upper_bound) = split(ub);
    let (dynamic_step, static_step) = split(step);
    let results = outputs.iter().map(|&v| rw.ssa().cfg().interners().legacy_ty(&type_of(rw.ssa(), v))).collect();
    rw.create(
        &scf::ForallOp {
            dynamic_lower_bound,
            dynamic_upper_bound,
            dynamic_step,
            outputs,
            static_lower_bound,
            static_upper_bound,
            static_step,
            mapping,
            results,
            ..Default::default()
        },
        before,
    )
}

/// `tensor.dim(forall 的结果)` 改问对应的共享输出（MLIR 的 `DimOfForallOp`）
struct DimOfForallOp;

impl<'a> Rule<'a> for DimOfForallOp {
    type Root = tensor::DimOp;

    fn rewrite(&self, r: &tensor::DimOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Def::Result(f, k) = rw.ssa().value(r.source).def() else { return false };
        let Some(forall) = rw.ssa().op(f).get::<scf::ForallOp>() else { return false };
        rw.set_operand(op, 0, forall.outputs[k as usize]);
        true
    }
}

/// 共享输出是去掉静态信息的 `tensor.cast` 时，把 cast 挪进循环（MLIR 的 `FoldTensorCastOfOutputIntoForallOp`）
struct FoldTensorCastOfOutputIntoForallOp;

impl<'a> Rule<'a> for FoldTensorCastOfOutputIntoForallOp {
    type Root = scf::ForallOp;

    fn rewrite(&self, r: &scf::ForallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(p) = parts(rw.ssa(), r) else { return false };
        let mut casts: Vec<(usize, Ty)> = Vec::new();
        let mut outputs = r.outputs.clone();
        for (i, out) in outputs.iter_mut().enumerate() {
            let Some(c) = rw.ssa().value(*out).defining::<tensor::CastOp>() else { continue };
            let src_ty = type_of(rw.ssa(), c.source);
            if !preserves_static_information(rw.ssa().cfg().interners().legacy_type(c.dest), &src_ty) {
                continue;
            }
            casts.push((i, rw.ssa().cfg().interners().legacy_type(c.dest).clone()));
            *out = c.source;
        }
        if casts.is_empty() {
            return false;
        }

        let rank = p.lb.len();
        let new_op = create_forall(rw, &p.lb, &p.ub, &p.step, outputs.clone(), r.mapping.clone(), op);
        let nr = rw.ssa().op(new_op).region(0);
        let nb = rw.add_block(nr);
        let ivs: Vec<ValueId> = (0..rank).map(|_| rw.add_arg(nb, mlircontext::Ty::INDEX)).collect();
        let iter_args: Vec<ValueId> = outputs.iter().map(|&v| type_of(rw.ssa(), v)).collect::<Vec<_>>().into_iter().map(|ty| { let h_ty = rw.ssa().cfg().interners().legacy_ty(&ty); rw.add_arg(nb, h_ty) }).collect();
        let mut cast_args = iter_args.clone();
        for (i, dst) in &casts {
            let c = rw.create_at(
                &tensor::CastOp {
                    source: cast_args[*i],
                    dest: rw.ssa().cfg().interners().legacy_ty(&dst),
                    ..Default::default()
                },
                At::End(nb),
            );
            cast_args[*i] = rw.ssa().op(c).result(0);
        }
        let mut args = ivs;
        args.extend(cast_args);
        rw.merge_blocks(p.body, nb, &args);

        // 并行合并 op 的目标若是包着新块参数的 cast，直接写到块参数
        for y in yielding_ops(rw.ssa(), nb).1 {
            if !rw.ssa().op(y).is::<tensor::ParallelInsertSliceOp>() {
                continue;
            }
            let dest = rw.ssa().op(y).operand(1);
            if let Some(c) = rw.ssa().value(dest).defining::<tensor::CastOp>()
                && iter_args.contains(&c.source)
            {
                rw.set_operand(y, 1, c.source);
            }
        }

        // 结果再 cast 回原来的类型
        let mut results = rw.ssa().op(new_op).results().to_vec();
        for (i, dst) in &casts {
            let c = rw.create(
                &tensor::CastOp {
                    source: results[*i],
                    dest: rw.ssa().cfg().interners().legacy_ty(&dst),
                    ..Default::default()
                },
                op,
            );
            results[*i] = rw.ssa().op(c).result(0);
        }
        rw.replace(op, &results);
        true
    }
}

/// 常量的动态界换成静态的（MLIR 的 `ForallOpControlOperandsFolder`）
struct ForallOpControlOperandsFolder;

impl<'a> Rule<'a> for ForallOpControlOperandsFolder {
    type Root = scf::ForallOp;

    fn rewrite(&self, r: &scf::ForallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(mut p) = parts(rw.ssa(), r) else { return false };
        let a = fold_constants(rw, &mut p.lb, false, false);
        let b = fold_constants(rw, &mut p.ub, false, false);
        let c = fold_constants(rw, &mut p.step, false, false);
        if !(a || b || c) {
            return false;
        }
        let mut n = r.clone();
        (n.dynamic_lower_bound, n.static_lower_bound) = split(&p.lb);
        (n.dynamic_upper_bound, n.static_upper_bound) = split(&p.ub);
        (n.dynamic_step, n.static_step) = split(&p.step);
        rw.update(op, &n)
    }
}

/// 结果没人用、或循环里没人写的共享输出去掉（MLIR 的 `ForallOpIterArgsFolder`）
struct ForallOpIterArgsFolder;

impl<'a> Rule<'a> for ForallOpIterArgsFolder {
    type Root = scf::ForallOp;

    fn rewrite(&self, r: &scf::ForallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(p) = parts(rw.ssa(), r) else { return false };
        let rank = p.lb.len();
        let ssa = rw.ssa();
        let args = ssa.block(p.body).args().to_vec();
        let results = ssa.op(op).results().to_vec();
        let mut dead: Vec<usize> = Vec::new();
        let mut outs = Vec::new();
        for (k, &res) in results.iter().enumerate() {
            if !ssa.value(res).has_uses() || combining_ops(ssa, p.body, args[rank + k]).is_empty() {
                dead.push(k);
            } else {
                outs.push(r.outputs[k]);
            }
        }
        if dead.is_empty() {
            return false;
        }
        for &k in &dead {
            for c in combining_ops(rw.ssa(), p.body, args[rank + k]) {
                rw.erase(c);
            }
        }
        for &k in &dead {
            rw.replace_all_uses(args[rank + k], r.outputs[k]);
            rw.replace_all_uses(results[k], r.outputs[k]);
        }
        let arg_idxs: Vec<usize> = dead.iter().map(|k| rank + k).collect();
        rw.erase_block_args(p.body, &arg_idxs);
        rw.erase_results(op, &dead);
        rw.set_operand_group(op, 3, &outs);
        true
    }
}

/// 只迭代 0 次的维让循环消失；只迭代 1 次的维去掉、归纳变量换成下界；全部只迭代 1 次时把循环体提出来
/// （MLIR 的 `ForallOpSingleOrZeroIterationDimsFolder`；映射到处理单元的循环不动）
struct ForallOpSingleOrZeroIterationDimsFolder;

impl<'a> Rule<'a> for ForallOpSingleOrZeroIterationDimsFolder {
    type Root = scf::ForallOp;

    fn rewrite(&self, r: &scf::ForallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.mapping.as_ref().is_some_and(|m| !matches!(m, AttrData::Array(xs) if xs.is_empty())) {
            return false;
        }
        let Some(p) = parts(rw.ssa(), r) else { return false };
        let rank = p.lb.len();
        let ivs = rw.ssa().block(p.body).args()[..rank].to_vec();
        let mut map = Mapping::default();
        let (mut lbs, mut ubs, mut steps) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..rank {
            match trips(rw, p.lb[i], p.ub[i], p.step[i]) {
                Some(0) => {
                    rw.replace(op, &r.outputs);
                    return true;
                }
                Some(1) => {
                    let v = bound_value(rw, p.lb[i], op);
                    map.map_value(ivs[i], v);
                    continue;
                }
                _ => {}
            }
            lbs.push(p.lb[i]);
            ubs.push(p.ub[i]);
            steps.push(p.step[i]);
        }
        if lbs.is_empty() {
            promote(rw, r, op, &p);
            return true;
        }
        if lbs.len() == rank {
            return false;
        }
        let new_op = create_forall(rw, &lbs, &ubs, &steps, r.outputs.clone(), r.mapping.clone(), op);
        if let Some(mut n) = rw.ssa().op(new_op).get::<scf::ForallOp>() {
            n.attrs = r.attrs.clone();
            rw.update(new_op, &n);
        }
        let nr = rw.ssa().op(new_op).region(0);
        rw.clone_region(r.region, nr, &mut map);
        let res = rw.ssa().op(new_op).results().to_vec();
        rw.replace(op, &res);
        true
    }
}

/// 把只迭代一次的 `scf.forall` 的循环体提到外面，`tensor.parallel_insert_slice` 换成 `tensor.insert_slice`
/// （MLIR 的 `scf::promote`）
fn promote(rw: &mut Rewriter<'_, '_>, r: &scf::ForallOp, op: OpId, p: &Parts) {
    let (term, yielding) = yielding_ops(rw.ssa(), p.body);
    let mut repl: Vec<ValueId> = p.lb.iter().map(|&b| bound_value(rw, b, op)).collect();
    repl.extend_from_slice(&r.outputs);
    rw.inline_block_before(p.body, op, &repl);

    let mut results = Vec::new();
    let mut at = op;
    for y in yielding {
        let Some(s) = rw.ssa().op(y).get::<tensor::ParallelInsertSliceOp>() else { continue };
        let n = rw.create_at(
            &tensor::InsertSliceOp {
                source: s.source,
                dest: s.dest,
                offsets: s.offsets,
                sizes: s.sizes,
                strides: s.strides,
                static_offsets: s.static_offsets,
                static_sizes: s.static_sizes,
                static_strides: s.static_strides,
                result: rw.ssa().cfg().interners().legacy_ty(&type_of(rw.ssa(), s.dest)),
                ..Default::default()
            },
            At::After(at),
        );
        at = n;
        results.push(rw.ssa().op(n).result(0));
    }
    for (old, new) in rw.ssa().op(op).results().to_vec().into_iter().zip(results) {
        rw.replace_all_uses(old, new);
    }
    if let Some(t) = term {
        rw.erase(t);
    }
    rw.erase(op);
}

/// 只迭代一次的维的归纳变量换成下界（MLIR 的 `ForallOpReplaceConstantInductionVar`）
struct ForallOpReplaceConstantInductionVar;

impl<'a> Rule<'a> for ForallOpReplaceConstantInductionVar {
    type Root = scf::ForallOp;

    fn rewrite(&self, r: &scf::ForallOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(p) = parts(rw.ssa(), r) else { return false };
        let rank = p.lb.len();
        let ivs = rw.ssa().block(p.body).args()[..rank].to_vec();
        let mut changed = false;
        for i in 0..rank {
            if !rw.ssa().value(ivs[i]).has_uses() || trips(rw, p.lb[i], p.ub[i], p.step[i]) != Some(1) {
                continue;
            }
            let v = bound_value(rw, p.lb[i], op);
            rw.replace_all_uses(ivs[i], v);
            changed = true;
        }
        changed
    }
}
