//! `SparseBufferRewrite`：稀疏缓冲区的辅助 op 改写成普通的 memref / scf（MLIR 的 `--sparse-buffer-rewrite`，
//! `SparseBufferRewriting.cpp`）。
//!
//! - `sparse_tensor.push_back`：新大小 = 当前大小 + n；不是 `inbounds` 时容量不够就翻倍（n 不是常量 1 时循环翻倍）后
//!   `memref.realloc`（`enable-buffer-initialization` 时把新增的空位填零）；n 为 1 时 `memref.store`，否则对子视图 `linalg.fill`。
//!
//! 同上游用贪心驱动（顺带折叠）。

use crate::consts::CtxBuild;
use alloc::vec;
use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{Attr, AttrData, OpId, Ty, TypeData, ValueId};
use mlirformat::{ApInt, Const, Scalar, Shaped};
use mlirformat::dialects::arith::{self, CmpIPredicate};
use mlirformat::dialects::{linalg, memref, scf, sparse_tensor};
use mlircontext::{At, StaticSingleAssignment};

use crate::behaviors::ViewTypes;
use crate::Canonicalize;
use crate::{Pass, PassCx, PassError, Rewriter, Rule, RuleTable};

/// 稀疏缓冲区辅助 op 的改写
pub struct SparseBufferRewrite {
    driver: Canonicalize,
}

impl SparseBufferRewrite {
    pub fn new(enable_buffer_initialization: bool) -> Self {
        let mut t = RuleTable::new();
        t.add(PushBack { init: enable_buffer_initialization });
        let mut driver = Canonicalize::new();
        *driver.rules_mut() = t;
        Self { driver }
    }
}

impl Default for SparseBufferRewrite {
    fn default() -> Self {
        Self::new(false)
    }
}

impl Pass for SparseBufferRewrite {
    fn name(&self) -> &str {
        "sparse-buffer-rewrite"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        self.driver.run(cx, ssa, op, exec)
    }
}

fn index(rw: &mut Rewriter<'_, '_>, k: i64, at: At) -> ValueId {
    let ctx = rw.ctx();
    let value = Const::int(ApInt::new(64, i128::from(k)), Ty::INDEX).into_attr(ctx);
    let c = rw.create_at(&arith::Constant { value, result: Ty::INDEX, ..Default::default() }, at);
    rw.ssa().op(c).results()[0]
}

fn zero(rw: &mut Rewriter<'_, '_>, ty: Ty, at: At) -> ValueId {
    let ctx = rw.ctx();
    let s = match ctx.ty_data(ty) {
        TypeData::Float(k) => Scalar::Float(mlirformat::ApFloat::from_f64(*k, 0.0).expect("能表示 0")),
        t => Scalar::Int(ApInt::new(Shaped::int_width_of(t, ctx).map_or(64, |(w, _)| w), 0)),
    };
    let h_result = ty;
    let c = rw.create_at(&arith::Constant { value: Const::scalar(s, ty.clone()).into_attr(ctx), result: h_result, ..Default::default() }, at);
    rw.ssa().op(c).results()[0]
}

fn value_at(rw: &mut Rewriter<'_, '_>, t: &impl for<'b> mlircontext::Op, at: At) -> ValueId {
    let o = rw.create_at(t, at);
    rw.ssa().op(o).results()[0]
}

/// `buffer[offset .. offset + size]` 的一维子视图（偏移、大小、步长都按值给，同上游）
fn subview(rw: &mut Rewriter<'_, '_>, buffer: ValueId, offset: ValueId, size: ValueId, at: At) -> Option<ValueId> {
    let ctx = rw.ctx();
    let one = index(rw, 1, at);
    let src = rw.ssa().value(buffer).ty();
    let d = i64::MIN;
    let result = ViewTypes::subview(ctx, src, &[d], &[d], &[d], &[d])?;
    let dynamic = ctx.dense_i64(&[d]);
    let v = memref::SubViewOp {
        source: buffer,
        offsets: vec![offset],
        sizes: vec![size],
        strides: vec![one],
        static_offsets: dynamic.clone(),
        static_sizes: dynamic.clone(),
        static_strides: dynamic,
        result: result,
        ..Default::default()
    };
    Some(value_at(rw, &v, at))
}

fn fill(rw: &mut Rewriter<'_, '_>, value: ValueId, buffer: ValueId, at: At) {
    rw.create_at(&linalg::Fill { inputs: vec![value], outputs: vec![buffer], result_tensors: Vec::new(), ..Default::default() }, at);
}

struct PushBack {
    init: bool,
}

impl<'a> Rule<'a> for PushBack {
    type Root = sparse_tensor::PushBackOp;

    fn rewrite(&self, r: &sparse_tensor::PushBackOp, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let at = At::Before(op);
        let c0 = index(rw, 0, at);
        let mut buffer = r.in_buffer;
        let capacity = value_at(rw, &memref::DimOp { source: buffer, index: c0, result: Ty::INDEX, ..Default::default() }, at);
        let n = match r.n {
            Some(n) => n,
            None => index(rw, 1, at),
        };
        let new_size = value_at(rw, &arith::AddI { lhs: r.cur_size, rhs: n, result: Ty::INDEX, ..Default::default() }, at);
        let n_is_one = rw.ssa().value(n).defining::<arith::Constant>().and_then(|c| Const::of(ctx, c.value)).and_then(|k| k.scalar_i64()) == Some(1);
        let elem = rw.ssa().value(r.value).ty();
        let Some(s) = Shaped::of(ctx.tensor(&[i64::MIN], elem.clone()), ctx) else { return false };
        let buffer_ty = TypeData::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlircontext::ShapedKind::MemRef, ..s }));
        if !r.inbounds {
            let cond = value_at(rw, &arith::CmpI { predicate: CmpIPredicate::ugt, lhs: new_size, rhs: capacity, result: Ty::I1, ..Default::default() }, at);
            let c2 = index(rw, 2, at);
            let results_ty: Vec<Ty> = vec![buffer_ty];
            let if_op = rw.create_at(&scf::If { condition: cond, results: results_ty, ..Default::default() }, at);
            let then_b = rw.add_block(rw.ssa().op(if_op).regions()[0]);
            let else_b = rw.add_block(rw.ssa().op(if_op).regions()[1]);
            let then_at = At::End(then_b);
            let cap = if n_is_one {
                value_at(rw, &arith::MulI { lhs: capacity, rhs: c2, result: Ty::INDEX, ..Default::default() }, then_at)
            } else {
                // 翻倍到放得下为止
                let results_ty: Vec<Ty> = vec![Ty::INDEX];
                let w = rw.create_at(&scf::While { inits: vec![capacity], results: results_ty, ..Default::default() }, then_at);
                let before = rw.add_block(rw.ssa().op(w).regions()[0]);
                let arg = rw.add_arg(before, mlircontext::Ty::INDEX);
                let cap = value_at(rw, &arith::MulI { lhs: arg, rhs: c2, result: Ty::INDEX, ..Default::default() }, At::End(before));
                let c = value_at(rw, &arith::CmpI { predicate: CmpIPredicate::ugt, lhs: new_size, rhs: cap, result: Ty::I1, ..Default::default() }, At::End(before));
                rw.create_at(&scf::ConditionOp { condition: c, args: vec![cap], ..Default::default() }, At::End(before));
                let after = rw.add_block(rw.ssa().op(w).regions()[1]);
                let a = rw.add_arg(after, mlircontext::Ty::INDEX);
                rw.create_at(&scf::YieldOp { results: vec![a], ..Default::default() }, At::End(after));
                rw.ssa().op(w).results()[0]
            };
            let new_buffer = value_at(rw, &memref::ReallocOp { source: buffer, dynamic_result_size: vec![cap], result: buffer_ty, ..Default::default() }, then_at);
            if self.init {
                let fill_size = value_at(rw, &arith::SubI { lhs: cap, rhs: new_size, result: Ty::INDEX, ..Default::default() }, then_at);
                let z = zero(rw, elem, then_at);
                let Some(sub) = subview(rw, new_buffer, new_size, fill_size, then_at) else { return false };
                fill(rw, z, sub, then_at);
            }
            rw.create_at(&scf::YieldOp { results: vec![new_buffer], ..Default::default() }, then_at);
            rw.create_at(&scf::YieldOp { results: vec![buffer], ..Default::default() }, At::End(else_b));
            buffer = rw.ssa().op(if_op).results()[0];
        }
        if n_is_one {
            rw.create_at(&memref::StoreOp { value: r.value, memref: buffer, indices: vec![r.cur_size], ..Default::default() }, at);
        } else {
            let Some(sub) = subview(rw, buffer, r.cur_size, n, at) else { return false };
            fill(rw, r.value, sub, at);
        }
        rw.replace(op, &[buffer, new_size]);
        true
    }
}
