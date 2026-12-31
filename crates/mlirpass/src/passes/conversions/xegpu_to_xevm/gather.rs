//! 逐 lane 的 load / store / prefetch（上游 `LoadStoreToXeVMPattern`、`PrefetchToXeVMPattern`）：
//! 基址加偏移字节数后 `llvm.inttoptr`；读写按掩码包进 `scf.if`，`llvm.load` / `llvm.store` 带 `cache_control`
//! （由 convert-xevm-to-llvm 换成指针注解）

use mlircontext::AttrTrait;
use alloc::vec;

use mlircontext::{AttrData, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{Shaped, Const, Scalar};
use mlircontext::At;
use mlirformat::dialects::{arith, llvm, scf, xegpu, xevm};

use super::{Conv, bits, load_cc, store_cc};
use crate::PassRewriter;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId) -> bool {
    if let Some(r) = rw.ssa().op(o).get::<xegpu::LoadGatherOp>() {
        return load(c, rw, o, &r);
    }
    if let Some(r) = rw.ssa().op(o).get::<xegpu::StoreScatterOp>() {
        return store(c, rw, o, &r);
    }
    if let Some(r) = rw.ssa().op(o).get::<xegpu::PrefetchOp>() {
        return prefetch(c, rw, o, &r);
    }
    false
}

/// memref 的整数地址空间（不是 0 的才用），否则全局（1）
fn ptr_ty(ctx: &Context, t: Ty) -> Ty {
    let space = Shaped::memref(t, ctx).and_then(|m| m.memory_space(ctx).and_then(|s| ctx.attr_data(s).as_i64())).filter(|&s| s != 0).unwrap_or(1);
    mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.ptr<{space}>"))
}

/// 基址转成 i64
fn base64(rw: &mut PassRewriter<'_, '_>, v: ValueId, at: At) -> ValueId {
    if rw.ty_of(v) == Ty::I64 { v } else { rw.new_value(&arith::ExtUI { input: v, out: mlircontext::Ty::I64, ..Default::default() }, at) }
}

/// 基址加 `offset * bytes`（同上游 `addOffsetToBaseAddr`）
fn add_offset(rw: &mut PassRewriter<'_, '_>, base: ValueId, offset: ValueId, bytes: i64, at: At) -> ValueId {
    let ctx = rw.ctx();
    let t = rw.ty_of(base);
    let size = rw.new_value(&arith::Constant { value: ctx.attr(AttrData::int(bytes.into(), Some(t))), result: t, ..Default::default() }, at);
    let off = rw.new_value(&arith::MulI { lhs: offset, rhs: size, result: t, ..Default::default() }, at);
    rw.new_value(&arith::AddI { lhs: base, rhs: off, result: t, ..Default::default() }, at)
}

/// 元素的位宽（标量即自身）
fn elem_bits(ctx: &Context, t: Ty) -> i64 {
    bits(ctx, if Shaped::of(t, ctx).and_then(|s| s.shape).is_some() { ctx.elem(t) } else { t })
}

fn load(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xegpu::LoadGatherOp) -> bool {
    let ctx = rw.ctx();
    let src = c.operand(rw, r.source);
    let off = c.operand(rw, r.offsets);
    let mask = c.operand(rw, r.mask);
    let res = c.convert(ctx, r.value).unwrap_or(r.value);
    let eb = elem_bits(ctx, res);
    if eb % 8 != 0 || Shaped::of(rw.ty_of(off), ctx).and_then(|s| s.shape).is_some() || Shaped::of(rw.ty_of(mask), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let at = At::Before(o);
    let base = base64(rw, src, at);
    let addr = add_offset(rw, base, off, eb / 8, at);
    let ptr = rw.new_value(&llvm::IntToPtrOp { arg: addr, res: ptr_ty(ctx, rw.ty_of(r.source)), ..Default::default() }, at);
    let n = rw.create_at(&scf::If { condition: mask, results: vec![res], ..Default::default() }, at);
    let regions = rw.ssa().op(n).regions().to_vec();
    let then_b = rw.add_block(regions[0]);
    let else_b = rw.add_block(regions[1]);
    let l = rw.create_at(&llvm::LoadOp { addr: ptr, res, ..Default::default() }, At::End(then_b));
    rw.edit_op(l, |o, ctx| o.set_attr(ctx.sym("cache_control"), load_cc(r.l1_hint, r.l3_hint).attr(ctx)));
    let lv = rw.ssa().op(l).results()[0];
    rw.create_at(&scf::YieldOp { results: vec![lv], ..Default::default() }, At::End(then_b));
    let e = Shaped::of(res, ctx).and_then(|s| s.shape).map_or(res, |_| ctx.elem(res));
    let zero = if let TypeData::Float(kind) = ctx.ty_data(e) { Const::scalar(Scalar::Float(mlirformat::ApFloat { kind: *kind, bits: 0 }), e).into_attr(ctx) } else { ctx.attr(AttrData::int(i128::from(0), Some(ctx.int(bits(ctx, e) as u32)))) };
    let zero = if Shaped::of(res, ctx).and_then(|s| s.shape).is_some() { ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(&alloc::format!("<{}>", if matches!(ctx.ty_data(e), TypeData::Float(_)) { "0.000000e+00" } else { "0" })), ty: Some(res) }) } else { zero };
    let z = rw.new_value(&arith::Constant { value: zero, result: res, ..Default::default() }, At::End(else_b));
    rw.create_at(&scf::YieldOp { results: vec![z], ..Default::default() }, At::End(else_b));
    let v = rw.ssa().op(n).results()[0];
    Conv::replace(rw, o, v);
    true
}

fn store(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xegpu::StoreScatterOp) -> bool {
    let ctx = rw.ctx();
    let val = c.operand(rw, r.value);
    let dst = c.operand(rw, r.dest);
    let off = c.operand(rw, r.offsets);
    let mask = c.operand(rw, r.mask);
    let eb = elem_bits(ctx, rw.ty_of(val));
    if eb % 8 != 0 || Shaped::of(rw.ty_of(off), ctx).and_then(|s| s.shape).is_some() || Shaped::of(rw.ty_of(mask), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let at = At::Before(o);
    let base = base64(rw, dst, at);
    let addr = add_offset(rw, base, off, eb / 8, at);
    let ptr = rw.new_value(&llvm::IntToPtrOp { arg: addr, res: ptr_ty(ctx, rw.ty_of(r.dest)), ..Default::default() }, at);
    let n = rw.create_at(&scf::If { condition: mask, results: vec![], ..Default::default() }, at);
    let regions = rw.ssa().op(n).regions().to_vec();
    let then_b = rw.add_block(regions[0]);
    let s = rw.create_at(&llvm::StoreOp { value: val, addr: ptr, ..Default::default() }, At::End(then_b));
    rw.edit_op(s, |o, ctx| o.set_attr(ctx.sym("cache_control"), store_cc(r.l1_hint, r.l3_hint).attr(ctx)));
    rw.create_at(&scf::YieldOp { results: vec![], ..Default::default() }, At::End(then_b));
    rw.erase(o);
    true
}

fn prefetch(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xegpu::PrefetchOp) -> bool {
    let ctx = rw.ctx();
    let src = c.operand(rw, r.source);
    let off = c.operand(rw, r.offsets);
    let at = At::Before(o);
    let mut base = base64(rw, src, at);
    if Shaped::of(rw.ty_of(off), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let st = rw.ty_of(r.source);
    let bytes = match Shaped::memref(st, ctx) {
        Some(m) => bits(ctx, m.elem) / 8,
        None => match r.offset_align_byte.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()) {
            Some(n) => n,
            None => return false,
        },
    };
    base = add_offset(rw, base, off, bytes, at);
    let ptr = rw.new_value(&llvm::IntToPtrOp { arg: base, res: ptr_ty(ctx, st), ..Default::default() }, at);
    rw.create_at(&xevm::PrefetchOp { ptr, cache_control: Some(load_cc(r.l1_hint, r.l3_hint)), ..Default::default() }, at);
    rw.erase(o);
    true
}
