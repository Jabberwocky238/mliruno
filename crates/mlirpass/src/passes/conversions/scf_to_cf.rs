//! `ScfToCf`：scf 的结构化控制流 → cf 的块与跳转（对应 MLIR 的 `-convert-scf-to-cf`）。
//!
//! 每个 scf op 把它所在的块从自己这里切开（后半截叫 `cont`，scf op 的结果成为 `cont` 的块参数），
//! region 里的块挪到 `cont` 之前，`scf.yield` / `scf.condition` 换成跳转：
//! - `scf.for`：加一个条件块 `cond(iv, iter..)`：`iv < ub` 进循环体，否则带着迭代值去 `cont`；
//!   循环体的 `scf.yield` 换成 `iv + step` 后跳回 `cond`。比较按 `unsignedCmp` 选有符号 / 无符号。
//! - `scf.if`：`cf.cond_br` 到 then / else 的入口（没有 else 时直接到 `cont`），两边的 yield 跳到 `cont`。
//! - `scf.while`：先跳到 before 的入口；`scf.condition` 换成 `cf.cond_br` 到 after 的入口或 `cont`；
//!   after 的 yield 跳回 before 的入口。
//! - `scf.execute_region`：跳到入口，yield 跳到 `cont`。
//! - `scf.index_switch`：操作数 `index_cast` 成 `i32` 后 `cf.switch`。
//! - `scf.parallel`（没有归约时）：先换成嵌套的 `scf.for`，再按上面转。
//!
//! 有归约的 `scf.parallel` 与 `scf.forall` 不转，留下报错。

use alloc::vec::Vec;

use mlircontext::{Attribute, BlockId, OpId, Type, ValueId};
use mlirformat::dialects::{arith, cf, scf};
use mlirformat::{At, Exec, SsaCfg};

use super::{Build, Split};
use crate::{Pass, PassCx, PassError};

/// scf → cf
#[derive(Debug, Default, Clone, Copy)]
pub struct ScfToCf;

impl ScfToCf {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for ScfToCf {
    fn name(&self) -> &str {
        "convert-scf-to-cf"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let name = self.name();
        Split::run(name, cx, ssa, op, exec, &|ssa: &mut SsaCfg<'a>, root: OpId, skip: &[OpId]| Self::work(name, cx, ssa, root, skip))
    }
}

impl ScfToCf {
    /// 一个任务：转换 `root` 内部（`skip` 的内部除外）的 scf op
    fn work(pass: &str, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, root: OpId, skip: &[OpId]) -> Result<(), PassError> {
        let mut work: Vec<OpId> = Split::ops_within(ssa, root, skip).into_iter().filter(|&o| ssa.name(o).starts_with("scf.")).collect();
        work.reverse();
        let mut b = Build::new(ssa, cx.dialects());
        while let Some(o) = work.pop() {
            if !b.ssa.contains(o) {
                continue;
            }
            if let Some(f) = b.ssa.get::<scf::For>(o) {
                lower_for(&mut b, o, &f);
            } else if let Some(i) = b.ssa.get::<scf::If>(o) {
                lower_if(&mut b, o, &i);
            } else if let Some(w) = b.ssa.get::<scf::While>(o) {
                lower_while(&mut b, o, &w);
            } else if let Some(e) = b.ssa.get::<scf::ExecuteRegion>(o) {
                lower_execute_region(&mut b, o, &e);
            } else if let Some(s) = b.ssa.get::<scf::IndexSwitch>(o) {
                lower_index_switch(&mut b, o, &s);
            } else if let Some(p) = b.ssa.get::<scf::ParallelOp>(o) {
                if p.init_vals.is_empty() {
                    work.extend(parallel_to_for(&mut b, o, &p));
                }
            }
        }
        if let Some(o) = Split::ops_within(ssa, root, skip).into_iter().find(|&o| ssa.name(o).starts_with("scf.")) {
            return Err(PassError::new(pass, alloc::format!("`{}` 没能转换", ssa.name(o))));
        }
        Ok(())
    }
}

/// `cf.br dest(args)`，插在 `at`
fn br(b: &mut Build<'_, '_>, dest: BlockId, args: Vec<ValueId>, at: At) {
    b.op(&cf::Br { dest, dest_operands: args, ..Default::default() }, at);
}

/// `cf.cond_br c, t(ta), f(fa)`，插在 `at`
fn cond_br(b: &mut Build<'_, '_>, condition: ValueId, t: BlockId, ta: Vec<ValueId>, f: BlockId, fa: Vec<ValueId>, at: At) {
    b.op(
        &cf::CondBr {
            condition,
            true_dest: t,
            true_dest_operands: ta,
            false_dest: f,
            false_dest_operands: fa,
            ..Default::default()
        },
        at,
    );
}

/// `blocks` 里以 `scf.yield` 结尾的块：yield 换成跳到 `dest`（带 yield 的值）
fn yields_to(b: &mut Build<'_, '_>, blocks: &[BlockId], dest: BlockId) {
    for &blk in blocks {
        let Some(t) = b.ssa.last_op(blk) else { continue };
        if b.ssa.get::<scf::YieldOp>(t).is_none() {
            continue;
        }
        let vals = b.ssa.operands(t).to_vec();
        br(b, dest, vals, At::Before(t));
        b.ssa.erase(t);
    }
}

fn lower_for(b: &mut Build<'_, '_>, op: OpId, f: &scf::For) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let region = b.ssa.block_parent(pre).expect("块在 region 里");
    let cont = b.split_at(op);
    let body = b.move_region_before(f.region, cont);
    let entry = body[0];
    let index = b.index_of(entry);
    let cond = b.ssa.insert_block(region, index);
    let bound_ty = b.ty(f.lower_bound);
    let iv = b.ssa.add_arg(cond, bound_ty.clone(), None);
    let iters: Vec<ValueId> = f.init_args.iter().map(|&v| {
        let ty = b.ty(v);
        b.ssa.add_arg(cond, ty, None)
    }).collect();
    // 循环体的 yield：iv + step，跳回 cond
    let body_iv = b.ssa.args(entry)[0];
    for &blk in &body {
        let Some(t) = b.ssa.last_op(blk) else { continue };
        if b.ssa.get::<scf::YieldOp>(t).is_none() {
            continue;
        }
        let next = b.value(&arith::AddI { lhs: body_iv, rhs: f.step, result: bound_ty.clone(), ..Default::default() }, At::Before(t));
        let mut args = alloc::vec![next];
        args.extend_from_slice(b.ssa.operands(t));
        br(b, cond, args, At::Before(t));
        b.ssa.erase(t);
    }
    // cond：iv < ub ? 循环体 : cont
    let predicate = if f.unsigned_cmp { arith::CmpIPredicate::ult } else { arith::CmpIPredicate::slt };
    let c = b.value(&arith::CmpI { predicate, lhs: iv, rhs: f.upper_bound, result: Type::I1, ..Default::default() }, At::End(cond));
    let mut into = alloc::vec![iv];
    into.extend_from_slice(&iters);
    cond_br(b, c, entry, into, cont, iters, At::End(cond));
    // 前半块跳进 cond
    let mut start = alloc::vec![f.lower_bound];
    start.extend_from_slice(&f.init_args);
    br(b, cond, start, At::End(pre));
    b.ssa.erase(op);
}

fn lower_if(b: &mut Build<'_, '_>, op: OpId, i: &scf::If) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let cont = b.split_at(op);
    let then = b.move_region_before(i.then_region, cont);
    let els = b.move_region_before(i.else_region, cont);
    yields_to(b, &then, cont);
    yields_to(b, &els, cont);
    let t = then.first().copied().unwrap_or(cont);
    let e = els.first().copied().unwrap_or(cont);
    cond_br(b, i.condition, t, Vec::new(), e, Vec::new(), At::End(pre));
    b.ssa.erase(op);
}

fn lower_while(b: &mut Build<'_, '_>, op: OpId, w: &scf::While) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let cont = b.split_at(op);
    let before = b.move_region_before(w.before, cont);
    let after = b.move_region_before(w.after, cont);
    let (head, body) = (before[0], after[0]);
    for &blk in &before {
        let Some(t) = b.ssa.last_op(blk) else { continue };
        let Some(c) = b.ssa.get::<scf::ConditionOp>(t) else { continue };
        cond_br(b, c.condition, body, c.args.clone(), cont, c.args.clone(), At::Before(t));
        b.ssa.erase(t);
    }
    yields_to(b, &after, head);
    br(b, head, w.inits.clone(), At::End(pre));
    b.ssa.erase(op);
}

fn lower_execute_region(b: &mut Build<'_, '_>, op: OpId, e: &scf::ExecuteRegion) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let cont = b.split_at(op);
    let blocks = b.move_region_before(e.region, cont);
    yields_to(b, &blocks, cont);
    br(b, blocks[0], Vec::new(), At::End(pre));
    b.ssa.erase(op);
}

fn lower_index_switch(b: &mut Build<'_, '_>, op: OpId, s: &scf::IndexSwitch) {
    let pre = b.ssa.parent_block(op).expect("op 在块里");
    let cont = b.split_at(op);
    let mut dests = Vec::with_capacity(s.case_regions.len());
    for &r in &s.case_regions {
        let blocks = b.move_region_before(r, cont);
        yields_to(b, &blocks, cont);
        dests.push(blocks[0]);
    }
    let default = b.move_region_before(s.default_region, cont);
    yields_to(b, &default, cont);
    let flag_ty = Type::int(32);
    let flag = b.value(&arith::IndexCast { input: s.arg, out: flag_ty.clone(), ..Default::default() }, At::End(pre));
    let values: Vec<i64> = s.cases.dense_values().unwrap_or_default();
    let case_values = (!values.is_empty()).then(|| {
        let vs: Vec<alloc::string::String> = values.iter().map(|v| alloc::format!("{v}")).collect();
        Attribute::Builtin {
            name: "dense".into(),
            body: alloc::format!("<[{}]>", vs.join(", ")).into(),
            ty: Some(mlirformat::fixed_type(&alloc::format!("vector<{}xi32>", vs.len()))),
        }
    });
    let sizes = alloc::vec![0usize; dests.len()];
    b.op(
        &cf::Switch {
            flag,
            default_destination: default[0],
            case_destinations: dests,
            case_values,
            case_operand_segments: mlirformat::segment_sizes("case_operand_segments", &sizes).value.expect("一个 dense array"),
            ..Default::default()
        },
        At::End(pre),
    );
    b.ssa.erase(op);
}

/// 没有归约的 `scf.parallel` → 嵌套的 `scf.for`（外层是第一维）；返回新建的 `scf.for`
fn parallel_to_for(b: &mut Build<'_, '_>, op: OpId, p: &scf::ParallelOp) -> Vec<OpId> {
    let body = b.ssa.blocks(p.region)[0];
    let mut made = Vec::with_capacity(p.lower_bound.len());
    let mut at = At::Before(op);
    let mut ivs = Vec::with_capacity(p.lower_bound.len());
    for d in 0..p.lower_bound.len() {
        let f = b.op(
            &scf::For {
                lower_bound: p.lower_bound[d],
                upper_bound: p.upper_bound[d],
                step: p.step[d],
                ..Default::default()
            },
            at,
        );
        let r = b.ssa.region(f, 0);
        let blk = b.ssa.add_block(r);
        ivs.push(b.ssa.add_arg(blk, Type::Index, None));
        b.op(&scf::YieldOp::default(), At::End(blk));
        at = At::Before(b.ssa.last_op(blk).expect("刚加的 yield"));
        made.push(f);
    }
    // 循环体的 op 挪进最内层，块参数换成各层的 iv；结尾的 scf.reduce（没有操作数）删掉
    for (&a, &iv) in b.ssa.args(body).to_vec().iter().zip(&ivs) {
        b.ssa.replace_all_uses(a, iv);
    }
    for o in b.ssa.block_ops(body).collect::<Vec<_>>() {
        if b.ssa.name(o) == "scf.reduce" {
            b.ssa.erase(o);
            continue;
        }
        b.ssa.move_op(o, at);
    }
    b.ssa.erase(op);
    made
}
