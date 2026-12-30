//! `gpu.all_reduce`（uniform）展开成子组内 xor 洗牌归约 + 工作组共享缓冲二次归约（MLIR `AllReduceLowering.cpp`，
//! `GpuAllReduceRewrite`）。控制流照上游拆块：`cf.cond_br` 到 then / else 块，再 `cf.br` 汇合到带参数的后继块。
//! 只做按 `op` 属性归约的形式；带归约体的形式不改。

use mlirformat::dialects::vector::CombiningKind;
use crate::consts::CtxBuild;
use crate::consts::IrBuild;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{AttrData, TypeData, OpId, ShapedKind, Ty, ValueId, AttrTrait};
use mlirformat::Shaped;
use mlircontext::At;
use mlirformat::dialects::{arith, cf, gpu, memref};

use crate::behaviors::vector_combine;
use crate::{Rewriter, Rule, RuleTable};

const SUBGROUP: i64 = 32;

/// gpu 的归约种类换成 vector 的同名种类
fn combining_kind(k: gpu::AllReduceOperation) -> CombiningKind {
    use gpu::AllReduceOperation as A;
    match k {
        A::add => CombiningKind::add,
        A::mul => CombiningKind::mul,
        A::minui => CombiningKind::minui,
        A::minsi => CombiningKind::minsi,
        A::minnumf => CombiningKind::minnumf,
        A::maxui => CombiningKind::maxui,
        A::maxsi => CombiningKind::maxsi,
        A::maxnumf => CombiningKind::maxnumf,
        A::and => CombiningKind::and,
        A::or => CombiningKind::or,
        A::xor => CombiningKind::xor,
        A::minimumf => CombiningKind::minimumf,
        A::maximumf => CombiningKind::maximumf,
    }
}

pub(super) fn register(t: &mut RuleTable) {
    t.add(AllReduce);
}

/// 在 `at` 之前建，`at` 一直留在当前插入块里
struct Gen<'r, 's, 'a> {
    rw: &'r mut Rewriter<'s, 'a>,
    i32: Ty,
    value: Ty,
    kind: CombiningKind,
    /// 带归约体时：原 `all_reduce` op（克隆它的体）
    body: Option<OpId>,
}

impl Gen<'_, '_, '_> {
    fn dim(&mut self, block: bool, dimension: gpu::Dimension, at: OpId) -> ValueId {
        let v = if block {
            self.rw.create_value(&gpu::BlockDimOp { dimension, result: Ty::INDEX, ..Default::default() }, at)
        } else {
            self.rw.create_value(&gpu::ThreadIdOp { dimension, result: Ty::INDEX, ..Default::default() }, at)
        };
        self.rw.create_value(&arith::IndexCast { input: v, out: self.i32, ..Default::default() }, at)
    }

    fn mul(&mut self, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        self.rw.create_value(&arith::MulI { lhs: a, rhs: b, result: self.i32, ..Default::default() }, at)
    }

    fn add(&mut self, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        self.rw.create_value(&arith::AddI { lhs: a, rhs: b, result: self.i32, ..Default::default() }, at)
    }

    fn sub(&mut self, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        self.rw.create_value(&arith::SubI { lhs: a, rhs: b, result: self.i32, ..Default::default() }, at)
    }

    fn cmp(&mut self, p: arith::CmpIPredicate, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        self.rw.create_value(&arith::CmpI { predicate: p, lhs: a, rhs: b, result: mlircontext::Ty::I1, ..Default::default() }, at)
    }

    fn div_subgroup(&mut self, v: ValueId, at: OpId) -> ValueId {
        let ctx = self.rw.ctx();
        let n = self.rw.int_const(ctx, 32, SUBGROUP, At::Before(at));
        self.rw.create_value(&arith::DivSI { lhs: v, rhs: n, result: self.i32, ..Default::default() }, at)
    }

    /// 条件分支（MLIR `createIf`）：`at` 所在块在 `at` 处拆成 当前 | then | else | 后继（`at` 在后继里），返回后继块参数
    fn branch(&mut self, cond: ValueId, at: OpId, then_f: &mut dyn FnMut(&mut Self, OpId) -> Vec<ValueId>, else_f: &mut dyn FnMut(&mut Self, OpId) -> Vec<ValueId>) -> Vec<ValueId> {
        let Some(cur) = self.rw.ssa().op(at).parent_block() else { return Vec::new() };
        let then_b = self.rw.split_block(at);
        let else_b = self.rw.split_block(at);
        let cont = self.rw.split_block(at);
        self.rw.create_at(&cf::CondBr { condition: cond, true_dest: then_b, false_dest: else_b, ..Default::default() }, At::End(cur));
        let bt = self.rw.create_at(&cf::Br { dest: cont, ..Default::default() }, At::End(then_b));
        let vt = then_f(self, bt);
        self.rw.update(bt, &cf::Br { dest: cont, dest_operands: vt.clone(), ..Default::default() });
        let be = self.rw.create_at(&cf::Br { dest: cont, ..Default::default() }, At::End(else_b));
        let ve = else_f(self, be);
        self.rw.update(be, &cf::Br { dest: cont, dest_operands: ve, ..Default::default() });
        vt.iter().map(|&v| {
            let t = self.rw.ssa().value(v).ty();
            self.rw.add_arg(cont, t)
        }).collect()
    }

    fn accum(&mut self, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        if let Some(src) = self.body {
            return self.accum_body(src, a, b, at);
        }
        vector_combine(self.rw, self.kind, a, b, None, None, at).unwrap_or(a)
    }

    /// 把归约体克隆进来（MLIR 的 `getFactory(Region &)`）：当前块在 `at` 处拆开，体的各块放在中间，
    /// 参数换成 `a`、`b`，`gpu.yield` 换成带值跳到后半块；返回后半块的参数
    fn accum_body(&mut self, src: OpId, a: ValueId, b: ValueId, at: OpId) -> ValueId {
        let Some(cur) = self.rw.ssa().op(at).parent_block() else { return a };
        let split = self.rw.split_block(at);
        let copy = self.rw.clone(src, &mut mlircontext::Mapping::default(), At::Before(at));
        let region = self.rw.ssa().op(copy).regions()[0];
        let blocks = self.rw.ssa().region(region).blocks().to_vec();
        self.rw.inline_region_before(region, split);
        self.rw.erase(copy);
        let Some(&entry) = blocks.first() else { return a };
        let args = self.rw.ssa().block(entry).args().to_vec();
        if args.len() == 2 {
            self.rw.replace_all_uses(args[0], a);
            self.rw.replace_all_uses(args[1], b);
            self.rw.erase_block_args(entry, &[0, 1]);
        }
        self.rw.create_at(&cf::Br { dest: entry, ..Default::default() }, At::End(cur));
        for blk in blocks {
            let Some(t) = self.rw.ssa().block(blk).last_op() else { continue };
            let Some(y) = self.rw.ssa().op(t).get::<gpu::YieldOp>() else { continue };
            let v = y.values.first().copied().unwrap_or(a);
            self.rw.create(&cf::Br { dest: split, dest_operands: vec![v], ..Default::default() }, t);
            self.rw.erase(t);
        }
        let ty = self.rw.ssa().value(a).ty();
        self.rw.add_arg(split, ty)
    }

    fn shuffle(&mut self, v: ValueId, offset: ValueId, width: ValueId, at: OpId) -> (ValueId, ValueId) {
        let s = gpu::ShuffleOp { value: v, offset, width, mode: gpu::ShuffleMode::xor, shuffle_result: self.value, valid: mlircontext::Ty::I1, ..Default::default() };
        let o = self.rw.create(&s, at);
        (self.rw.ssa().op(o).results()[0], self.rw.ssa().op(o).results()[1])
    }

    /// 子组内归约（MLIR `createSubgroupReduce`）
    fn subgroup_reduce(&mut self, active: ValueId, operand: ValueId, at: OpId) -> ValueId {
        let ctx = self.rw.ctx();
        let size = self.rw.int_const(ctx, 32, SUBGROUP, At::Before(at));
        let partial = self.cmp(arith::CmpIPredicate::slt, active, size, at);
        let r = self.branch(
            partial,
            at,
            &mut |g, at| {
                let mut value = operand;
                let mut i = 1;
                while i < SUBGROUP {
                    let off = g.rw.int_const(ctx, 32, i, At::Before(at));
                    let (sv, valid) = g.shuffle(value, off, active, at);
                    let cur = value;
                    let r = g.branch(valid, at, &mut |g, at| vec![g.accum(cur, sv, at)], &mut |_, _| vec![cur]);
                    value = r[0];
                    i <<= 1;
                }
                vec![value]
            },
            &mut |g, at| {
                let mut value = operand;
                let mut i = 1;
                while i < SUBGROUP {
                    let off = g.rw.int_const(ctx, 32, i, At::Before(at));
                    let (sv, _) = g.shuffle(value, off, size, at);
                    value = g.accum(value, sv, at);
                    i <<= 1;
                }
                vec![value]
            },
        );
        r[0]
    }

    fn barrier(&mut self, at: OpId) {
        let ctx = self.rw.ctx();
        let spaces = AttrData::Array((vec![gpu::AddressSpace::workgroup.attr(ctx)]).into());
        self.rw.create(&gpu::BarrierOp { address_spaces: Some(ctx.attr(spaces)), ..Default::default() }, at);
    }
}

/// 给 `gpu.func` 加一个工作组共享缓冲（MLIR `addWorkgroupAttribution`）
fn workgroup_buffer(rw: &mut Rewriter<'_, '_>, func: OpId, ty: Ty) -> Option<ValueId> {
    let ctx = rw.ctx();
    let f = rw.ssa().op(func).get::<gpu::Func>()?;
    let entry = *rw.ssa().region(f.body).blocks().first()?;
    let h_ty = ty;
    let v = rw.add_arg(entry, h_ty);
    let n = f.workgroup_attributions.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()).map_or(0, i128::from) + 1;
    rw.update(func, &gpu::Func { workgroup_attributions: Some(ctx.integer(n, Ty::I64)), ..f });
    Some(v)
}

/// 整个 `gpu.func` 里的 uniform `all_reduce` 一起改（MLIR `GpuAllReduceRewrite`）
struct AllReduce;

impl<'a> Rule<'a> for AllReduce {
    type Root = gpu::Func;

    fn rewrite(&self, _: &gpu::Func, func: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let reduces: Vec<OpId> = rw.ssa().op(func).preorder().filter(|&o| rw.ssa().op(o).is::<gpu::AllReduceOp>()).collect();
        if reduces.is_empty() || reduces.iter().any(|&o| rw.ssa().op(o).get::<gpu::AllReduceOp>().is_some_and(|r| !r.uniform)) {
            return false;
        }
        let mut changed = false;
        for o in reduces {
            changed |= lower(rw, func, o);
        }
        changed
    }
}

fn lower(rw: &mut Rewriter<'_, '_>, func: OpId, op: OpId) -> bool {
    let ctx = rw.ctx();
    let Some(r) = rw.ssa().op(op).get::<gpu::AllReduceOp>() else { return false };
    let has_body = rw.ssa().region(r.body).blocks().first().is_some();
    let kind = r.op.map(combining_kind);
    if kind.is_none() && !has_body {
        return false;
    }
    let value_ty = r.result.clone();
    let value_t = value_ty.clone();
    let mut g = Gen { rw, i32: Ty::I32, value: value_t.clone(), kind: kind.unwrap_or_default(), body: has_body.then_some(op) };
    let at = op;
    let dim_x = g.dim(true, gpu::Dimension::x, at);
    let dim_y = g.dim(true, gpu::Dimension::y, at);
    let dim_z = g.dim(true, gpu::Dimension::z, at);
    let tid_x = g.dim(false, gpu::Dimension::x, at);
    let tid_y = g.dim(false, gpu::Dimension::y, at);
    let tid_z = g.dim(false, gpu::Dimension::z, at);
    let t1 = g.mul(tid_z, dim_y, at);
    let t2 = g.add(t1, tid_y, at);
    let t3 = g.mul(t2, dim_x, at);
    let t4 = g.mul(dim_x, dim_y, at);
    let inv = g.add(t3, tid_x, at);
    let wg = g.mul(t4, dim_z, at);
    let mask = g.rw.int_const(ctx, 32, SUBGROUP - 1, At::Before(at));
    let lane = g.rw.create_value(&arith::AndI { lhs: inv, rhs: mask, result: Ty::I32, ..Default::default() }, at);
    let zero = g.rw.int_const(ctx, 32, 0, At::Before(at));
    let first = g.cmp(arith::CmpIPredicate::eq, lane, zero, at);
    let smaller = g.sub(inv, lane, at);
    let active = g.sub(wg, smaller, at);
    let sub = g.subgroup_reduce(active, r.value, at);
    let space = gpu::AddressSpace::workgroup.attr(ctx);
    let buf_ty = ctx.ty(TypeData::Shaped { kind: ShapedKind::MemRef, shape: Some(vec![Shaped::dim(SUBGROUP)].into()), elem: value_t, extras: vec![space].into() });
    let Some(buf) = workgroup_buffer(g.rw, func, buf_ty) else { return false };
    g.branch(
        first,
        at,
        &mut |g, at| {
            let id = g.div_subgroup(inv, at);
            let idx = g.rw.create_value(&arith::IndexCast { input: id, out: Ty::INDEX, ..Default::default() }, at);
            g.rw.create(&memref::StoreOp { value: sub, memref: buf, indices: vec![idx], ..Default::default() }, at);
            Vec::new()
        },
        &mut |_, _| Vec::new(),
    );
    g.barrier(at);
    let biased = g.add(wg, mask, at);
    let nsub = g.div_subgroup(biased, at);
    let valid = g.cmp(arith::CmpIPredicate::slt, inv, nsub, at);
    let zero_idx = g.rw.create_value(&arith::Constant { value: ctx.integer(0, Ty::INDEX), result: Ty::INDEX, ..Default::default() }, at);
    g.branch(
        valid,
        at,
        &mut |g, at| {
            let idx = g.rw.create_value(&arith::IndexCast { input: inv, out: Ty::INDEX, ..Default::default() }, at);
            let v = g.rw.create_value(&memref::LoadOp { memref: buf, indices: vec![idx], result: value_ty, ..Default::default() }, at);
            let res = g.subgroup_reduce(nsub, v, at);
            g.rw.create(&memref::StoreOp { value: res, memref: buf, indices: vec![zero_idx], ..Default::default() }, at);
            Vec::new()
        },
        &mut |_, _| Vec::new(),
    );
    g.barrier(at);
    let result = g.rw.create_value(&memref::LoadOp { memref: buf, indices: vec![zero_idx], result: value_ty, ..Default::default() }, at);
    g.rw.replace(op, &[result]);
    true
}

