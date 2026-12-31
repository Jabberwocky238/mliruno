//! `ScfToCf`：scf 的结构化控制流 → cf 的块与跳转（对应 MLIR 的 `-convert-scf-to-cf`）。
//!
//! 规则与块的摆法同 MLIR `populateSCFToControlFlowConversionPatterns`：
//! - `scf.for`：所在块从它这里切开（后半截 `end`）；循环体入口块当条件块 `cond(iv, iter..)`，体从它的第一个 op
//!   切出去；末块的 `scf.yield` 换成 `iv + step` 后跳回 `cond`；`cond` 里 `cmpi slt/ult iv, ub`（按 `unsignedCmp`），
//!   `cf.cond_br` 到体或 `end`；结果就是 `cond` 的迭代参数。
//! - `scf.if`：有结果时另建 `continue(结果..)` 块再跳到后半截；两边的 yield 跳到 `continue`，没有 else 时假分支
//!   直接到 `continue`。
//! - `scf.while`：先跳 before 入口；`scf.condition` 换成 `cf.cond_br` 到 after（带参数）或后半截（不带）；after 的
//!   yield 跳回 before；结果就是 condition 的参数。after 只是原样转发参数时（do-while，优先）不要 after，
//!   condition 直接跳回 before。
//! - `scf.execute_region`：跳入口，yield 跳到后半截（结果成后半截的块参数）。
//! - `scf.index_switch`：操作数 `index_cast` 成 `i64` 后 `cf.switch`（分支值 `i64`）。
//! - `scf.parallel`：换成嵌套的 `scf.for`（外层是第一维），`scf.reduce` 的各归约体内联进最内层，结果经迭代值
//!   逐层带出，再按上面转。
//! - `scf.forall`（没有 `shared_outs`）：先换成 `scf.parallel`（静态边界建 `arith.constant`）。
//!
//! 任务拆分：隔离的子 op（函数）各自一个任务，经 `exec` 并行（[`Split`]）。

use mlirformat::Const;
use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{Attr, AttrData, BlockId, OpId, Ty, ValueId};
use mlirformat::dialects::{arith, cf, scf};
use mlircontext::At;

use super::Split;
use crate::{Pass, PassRewriter, PassError};

/// scf → cf
#[derive(Debug, Default, Clone, Copy)]
pub struct ScfToCf;

impl ScfToCf {
    pub fn new() -> Self {
        Self
    }
}

impl<E: Executor + Sync> Pass<E> for ScfToCf {
    fn name(&self) -> &str {
        "convert-scf-to-cf"
    }

    fn run(&self, exec: &E, rw: &mut PassRewriter<'_, '_>, op: OpId) -> Result<(), PassError> {
        let name = Pass::<E>::name(self);
        Split::run(exec, name, rw, op, &|rw: &mut PassRewriter<'_, '_>, root: OpId, skip: &[OpId]| Self::work(name, rw, root, skip))
    }
}

impl ScfToCf {
    /// 一个任务：转换 `root` 内部（`skip` 的内部除外）的 scf op
    fn work(pass: &str, rw: &mut PassRewriter<'_, '_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let work: Vec<OpId> = Split::ops_within(rw.ssa(), root, skip).into_iter().filter(|&o| rw.ssa().op(o).name().starts_with("scf.")).collect();
        Self::lower(rw, work);
        if let Some(o) = Split::ops_within(rw.ssa(), root, skip).into_iter().find(|&o| rw.ssa().op(o).name().starts_with("scf.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", rw.ssa().op(o).name())).at(o));
        }
        Ok(())
    }

    /// 按先外后内的次序把 `ops`（前序排列的 scf op）降成 cf；`scf.parallel` / `scf.forall` 拆出的循环接着降
    pub(in crate::passes) fn lower(rw: &mut PassRewriter<'_, '_>, mut work: Vec<OpId>) {
        work.reverse();
        while let Some(o) = work.pop() {
            if !rw.ssa().op(o).exists() {
                continue;
            }
            if let Some(f) = rw.ssa().op(o).get::<scf::For>() {
                lower_for(rw, o, &f);
            } else if let Some(i) = rw.ssa().op(o).get::<scf::If>() {
                lower_if(rw, o, &i);
            } else if let Some(w) = rw.ssa().op(o).get::<scf::While>() {
                if !lower_do_while(rw, o, &w) {
                    lower_while(rw, o, &w);
                }
            } else if let Some(e) = rw.ssa().op(o).get::<scf::ExecuteRegion>() {
                lower_execute_region(rw, o, &e);
            } else if let Some(s) = rw.ssa().op(o).get::<scf::IndexSwitch>() {
                lower_index_switch(rw, o, &s);
            } else if let Some(p) = rw.ssa().op(o).get::<scf::ParallelOp>() {
                work.extend(parallel_to_for(rw, o, &p));
            } else if let Some(f) = rw.ssa().op(o).get::<scf::ForallOp>() {
                work.extend(forall_to_parallel(rw, o, &f));
            }
        }
    }
}

/// `cf.br dest(args)`，插在 `at`
fn br(rw: &mut PassRewriter<'_, '_>, dest: BlockId, args: Vec<ValueId>, at: At) -> OpId {
    rw.create_at(&cf::Br { dest, dest_operands: args, ..Default::default() }, at)
}

/// `cf.cond_br c, t(ta), f(fa)`，插在 `at`
fn cond_br(rw: &mut PassRewriter<'_, '_>, condition: ValueId, t: BlockId, ta: Vec<ValueId>, f: BlockId, fa: Vec<ValueId>, at: At) -> OpId {
    rw.create_at(
        &cf::CondBr {
            condition,
            true_dest: t,
            true_dest_operands: ta,
            false_dest: f,
            false_dest_operands: fa,
            ..Default::default()
        },
        at,
    )
}

/// 循环 op 上值属于 llvm 方言的属性（`llvm.loop_annotation` 等）挪到回边的跳转上：LLVM 要求循环元数据挂在
/// latch 的跳转上（同 MLIR `propagateLoopAttrs`）
fn loop_attrs(rw: &mut PassRewriter<'_, '_>, scf: OpId, latch: OpId) {
    let ctx = rw.ctx();
    let llvm: Vec<bool> = rw.ssa().op(scf).data().attr_list(rw.ctx()).map(|(_, v)| matches!(ctx.attr_data(v), AttrData::Extended { name, .. } if ctx.sym_str(*name).starts_with("llvm."))).collect();
    let attrs: Vec<_> = rw.ssa().op(scf).data().attrs().iter().zip(llvm).filter(|(_, k)| *k).map(|(a, _)| *a).collect();
    rw.edit_op(latch, |o, _| o.attrs_mut().extend(attrs));
}

/// `blocks` 里以 `scf.yield` 结尾的块：yield 换成跳到 `dest`（带 yield 的值）；给出新插的跳转
fn yields_to(rw: &mut PassRewriter<'_, '_>, blocks: &[BlockId], dest: BlockId) -> Vec<OpId> {
    let mut brs = Vec::new();
    for &blk in blocks {
        let Some(t) = rw.ssa().block(blk).last_op() else { continue };
        if !rw.ssa().op(t).is::<scf::YieldOp>() {
            continue;
        }
        let vals = rw.ssa().op(t).operands().to_vec();
        brs.push(br(rw, dest, vals, At::Before(t)));
        rw.erase(t);
    }
    brs
}

/// 从 `op` 起拆出后半个块（`op` 在新块开头，结果不动）
fn split(rw: &mut PassRewriter<'_, '_>, op: OpId) -> BlockId {
    rw.split_block(op)
}

/// `op` 的各结果换成 `with` 后删掉 `op`
fn replace(rw: &mut PassRewriter<'_, '_>, op: OpId, with: &[ValueId]) {
    for (r, &v) in rw.ssa().op(op).results().to_vec().into_iter().zip(with) {
        rw.replace_all_uses(r, v);
    }
    rw.erase(op);
}

fn lower_for(rw: &mut PassRewriter<'_, '_>, op: OpId, f: &scf::For) {
    let init = rw.ssa().op(op).parent_block().expect("op 在块里");
    let end = split(rw, op);
    let cond = rw.ssa().region(f.region).blocks()[0];
    let first = rw.ssa().block(cond).first_op().expect("循环体以 scf.yield 结尾");
    let first_body = rw.split_block(first);
    let last_body = *rw.ssa().region(f.region).blocks().last().expect("循环体有块");
    let iv = rw.ssa().block(cond).args()[0];
    // 末块：iv + step，跳回 cond
    let t = rw.ssa().block(last_body).last_op().expect("循环体以 scf.yield 结尾");
    let bound_ty = rw.ty_of(iv);
    let stepped = rw.new_value(&arith::AddI { lhs: iv, rhs: f.step, result: bound_ty, ..Default::default() }, At::Before(t));
    let mut carried = alloc::vec![stepped];
    carried.extend_from_slice(rw.ssa().op(t).operands());
    let latch = br(rw, cond, carried, At::Before(t));
    loop_attrs(rw, op, latch);
    rw.erase(t);
    rw.inline_region_before(f.region, end);
    // 前半块跳进 cond
    let mut start = alloc::vec![f.lower_bound];
    start.extend_from_slice(&f.init_args);
    br(rw, cond, start, At::End(init));
    // cond：iv < ub ? 体 : end
    let predicate = if f.unsigned_cmp { arith::CmpIPredicate::ult } else { arith::CmpIPredicate::slt };
    let c = rw.new_value(&arith::CmpI { predicate, lhs: iv, rhs: f.upper_bound, result: Ty::I1, ..Default::default() }, At::End(cond));
    cond_br(rw, c, first_body, Vec::new(), end, Vec::new(), At::End(cond));
    let iters = rw.ssa().block(cond).args()[1..].to_vec();
    replace(rw, op, &iters);
}

fn lower_if(rw: &mut PassRewriter<'_, '_>, op: OpId, i: &scf::If) {
    let pre = rw.ssa().op(op).parent_block().expect("op 在块里");
    let remaining = split(rw, op);
    let results = rw.ssa().op(op).results().to_vec();
    let cont = if results.is_empty() {
        remaining
    } else {
        let region = rw.ssa().block(remaining).parent().expect("块在 region 里");
        let k = rw.ssa().block(remaining).index();
        let c = rw.insert_block(region, k);
        for &r in &results {
            let ty = rw.ty_of(r);
            rw.add_arg(c, ty);
        }
        br(rw, remaining, Vec::new(), At::End(c));
        c
    };
    let then = rw.inline_region_before(i.then_region, cont);
    yields_to(rw, &then, cont);
    let els = rw.inline_region_before(i.else_region, cont);
    yields_to(rw, &els, cont);
    let t = then[0];
    let e = els.first().copied().unwrap_or(cont);
    cond_br(rw, i.condition, t, Vec::new(), e, Vec::new(), At::End(pre));
    let args = rw.ssa().block(cont).args().to_vec();
    replace(rw, op, &args);
}

fn lower_while(rw: &mut PassRewriter<'_, '_>, op: OpId, w: &scf::While) {
    let pre = rw.ssa().op(op).parent_block().expect("op 在块里");
    let cont = split(rw, op);
    let after = rw.inline_region_before(w.after, cont);
    let before = rw.inline_region_before(w.before, after[0]);
    let (head, body) = (before[0], after[0]);
    br(rw, head, w.inits.clone(), At::End(pre));
    let last = *before.last().expect("before 有块");
    let t = rw.ssa().block(last).last_op().expect("before 以 scf.condition 结尾");
    let c = rw.ssa().op(t).get::<scf::ConditionOp>().expect("before 以 scf.condition 结尾");
    cond_br(rw, c.condition, body, c.args.clone(), cont, Vec::new(), At::Before(t));
    rw.erase(t);
    for latch in yields_to(rw, &after, head) {
        loop_attrs(rw, op, latch);
    }
    replace(rw, op, &c.args);
}

/// do-while：after 只有一个原样转发块参数的 `scf.yield` 时，不要 after，condition 直接跳回 before
fn lower_do_while(rw: &mut PassRewriter<'_, '_>, op: OpId, w: &scf::While) -> bool {
    let after = rw.ssa().region(w.after).blocks().to_vec();
    let [blk] = after[..] else { return false };
    let Some(y) = rw.ssa().block(blk).first_op() else { return false };
    if rw.ssa().block(blk).last_op() != Some(y) || !rw.ssa().op(y).is::<scf::YieldOp>() || rw.ssa().op(y).operands() != rw.ssa().block(blk).args() {
        return false;
    }
    let pre = rw.ssa().op(op).parent_block().expect("op 在块里");
    let cont = split(rw, op);
    let before = rw.inline_region_before(w.before, cont);
    let head = before[0];
    br(rw, head, w.inits.clone(), At::End(pre));
    let last = *before.last().expect("before 有块");
    let t = rw.ssa().block(last).last_op().expect("before 以 scf.condition 结尾");
    let c = rw.ssa().op(t).get::<scf::ConditionOp>().expect("before 以 scf.condition 结尾");
    let latch = cond_br(rw, c.condition, head, c.args.clone(), cont, Vec::new(), At::Before(t));
    loop_attrs(rw, op, latch);
    rw.erase(t);
    replace(rw, op, &c.args);
    true
}

fn lower_execute_region(rw: &mut PassRewriter<'_, '_>, op: OpId, e: &scf::ExecuteRegion) {
    let pre = rw.ssa().op(op).parent_block().expect("op 在块里");
    let cont = rw.split_at(op);
    let blocks = rw.inline_region_before(e.region, cont);
    br(rw, blocks[0], Vec::new(), At::End(pre));
    yields_to(rw, &blocks, cont);
    rw.erase(op);
}

fn lower_index_switch(rw: &mut PassRewriter<'_, '_>, op: OpId, s: &scf::IndexSwitch) {
    let ctx = rw.ctx();
    let pre = rw.ssa().op(op).parent_block().expect("op 在块里");
    let cont = rw.split_at(op);
    let mut dests = Vec::with_capacity(s.case_regions.len());
    for &r in &s.case_regions {
        let blocks = rw.inline_region_before(r, cont);
        yields_to(rw, &blocks, cont);
        dests.push(blocks[0]);
    }
    let default = rw.inline_region_before(s.default_region, cont);
    yields_to(rw, &default, cont);
    // 同 MLIR：转成 i64，免得大的分支值被截断
    let flag_ty = Ty::I64;
    let flag = rw.new_value(&arith::IndexCast { input: s.arg, out: flag_ty, ..Default::default() }, At::End(pre));
    let values: Vec<i64> = Const::ints_of(ctx, s.cases).unwrap_or_default();
    let case_values = (!values.is_empty()).then(|| {
        let vs: Vec<alloc::string::String> = values.iter().map(|v| alloc::format!("{v}")).collect();
        AttrData::Builtin {
            name: ctx.sym("dense"),
            body: ctx.sym(&alloc::format!("<[{}]>", vs.join(", "))),
            ty: Some(mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<{}xi64>", vs.len()))),
        }
    });
    let sizes = alloc::vec![0usize; dests.len()];
    rw.create_at(
        &cf::Switch {
            flag,
            default_destination: default[0],
            case_destinations: dests,
            case_values: case_values.map(|a| ctx.attr(a)),
            case_operand_segments: ctx.dense_array(32, &sizes),
            ..Default::default()
        },
        At::End(pre),
    );
    rw.erase(op);
}

/// `scf.parallel` → 嵌套的 `scf.for`（外层是第一维，同 MLIR `ParallelLowering`）：迭代值是归约的初值，
/// `scf.reduce` 的各归约体（参数：迭代值、本次的值）内联进最内层，它们的 `scf.reduce.return` 值由 yield 带出；
/// 返回新建的 `scf.for`
fn parallel_to_for(rw: &mut PassRewriter<'_, '_>, op: OpId, p: &scf::ParallelOp) -> Vec<OpId> {
    let body = rw.ssa().region(p.region).blocks()[0];
    let Some(term) = rw.ssa().block(body).last_op() else { return Vec::new() };
    let Some(red) = rw.ssa().op(term).get::<scf::ReduceOp>() else { return Vec::new() };
    let mut iter_args = p.init_vals.clone();
    let mut loop_results = iter_args.clone();
    let mut ivs = Vec::with_capacity(p.lower_bound.len());
    let mut made = Vec::with_capacity(p.lower_bound.len());
    let mut at = At::Before(op);
    let mut outer: Option<BlockId> = None;
    for d in 0..p.lower_bound.len() {
        let tys: Vec<Ty> = iter_args.iter().map(|&v| rw.ty_of(v)).collect();
        let f = rw.create_at(
            &scf::For {
                lower_bound: p.lower_bound[d],
                upper_bound: p.upper_bound[d],
                step: p.step[d],
                init_args: iter_args.clone(),
                results: tys.clone(),
                ..Default::default()
            },
            at,
        );
        let r = rw.ssa().op(f).regions()[0];
        let blk = rw.add_block(r);
        ivs.push(rw.add_arg(blk, mlircontext::Ty::INDEX));
        let iters: Vec<ValueId> = tys.into_iter().map(|t| rw.add_arg(blk, t)).collect();
        let results = rw.ssa().op(f).results().to_vec();
        match outer {
            None => loop_results = results,
            // 外层循环把内层的结果 yield 出去
            Some(o) => {
                rw.create_at(&scf::YieldOp { results, ..Default::default() }, At::End(o));
            }
        }
        made.push(f);
        outer = Some(blk);
        at = At::End(blk);
        iter_args = iters;
    }
    let inner = outer.expect("至少一维");
    // 各归约体内联到 scf.reduce 之前
    let mut yields = Vec::with_capacity(red.reductions.len());
    for (i, &rr) in red.reductions.iter().enumerate() {
        let rb = rw.ssa().region(rr).blocks()[0];
        let ret = rw.ssa().block(rb).last_op().expect("归约体以 scf.reduce.return 结尾");
        yields.push(rw.ssa().op(ret).operands()[0]);
        rw.erase(ret);
        let args = rw.ssa().block(rb).args().to_vec();
        rw.replace_all_uses(args[0], iter_args[i]);
        rw.replace_all_uses(args[1], red.operands[i]);
        for o in rw.ssa().block(rb).ops().collect::<Vec<_>>() {
            rw.move_to(o, At::Before(term));
        }
    }
    rw.erase(term);
    // 循环体挪进最内层，块参数换成各层的 iv
    for (&a, &iv) in rw.ssa().block(body).args().to_vec().iter().zip(&ivs) {
        rw.replace_all_uses(a, iv);
    }
    for o in rw.ssa().block(body).ops().collect::<Vec<_>>() {
        rw.move_to(o, At::End(inner));
    }
    rw.create_at(&scf::YieldOp { results: yields, ..Default::default() }, At::End(inner));
    replace(rw, op, &loop_results);
    made
}

/// 没有 `shared_outs` 的 `scf.forall` → `scf.parallel`（同 MLIR `forallToParallelLoop`）；返回新建的 `scf.parallel`
fn forall_to_parallel(rw: &mut PassRewriter<'_, '_>, op: OpId, f: &scf::ForallOp) -> Vec<OpId> {
    if !f.outputs.is_empty() {
        return Vec::new();
    }
    let at = At::Before(op);
    let lower_bound = mixed(rw, f.static_lower_bound, &f.dynamic_lower_bound, at);
    let upper_bound = mixed(rw, f.static_upper_bound, &f.dynamic_upper_bound, at);
    let step = mixed(rw, f.static_step, &f.dynamic_step, at);
    let p = rw.create_at(&scf::ParallelOp { lower_bound, upper_bound, step, ..Default::default() }, at);
    let r = rw.ssa().op(p).regions()[0];
    rw.splice_region(f.region, r, 0);
    let body = rw.ssa().region(r).blocks()[0];
    if let Some(t) = rw.ssa().block(body).last_op() {
        rw.create_at(&scf::ReduceOp::default(), At::Before(t));
        rw.erase(t);
    }
    rw.erase(op);
    alloc::vec![p]
}

/// 静态 / 动态混合的边界：静态的建 `arith.constant`（`i64::MIN` 表示取下一个动态值）
fn mixed(rw: &mut PassRewriter<'_, '_>, statics: Attr, dynamic: &[ValueId], at: At) -> Vec<ValueId> {
    let ctx = rw.ctx();
    let mut dyn_it = dynamic.iter();
    let mut out = Vec::new();
    for v in Const::ints_of(ctx, statics).unwrap_or_default() {
        if v == i64::MIN {
            out.extend(dyn_it.next().copied());
        } else {
            out.push(rw.index_const(ctx, v, at));
        }
    }
    out
}
