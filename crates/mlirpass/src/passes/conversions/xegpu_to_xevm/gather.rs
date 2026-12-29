//! 逐 lane 的 load / store / prefetch（上游 `LoadStoreToXeVMPattern`、`PrefetchToXeVMPattern`）：
//! 基址加偏移字节数后 `llvm.inttoptr`；读写按掩码包进 `scf.if`，`llvm.load` / `llvm.store` 带 `cache_control`
//! （由 convert-xevm-to-llvm 换成指针注解）

use alloc::vec;

use mlircontext::{Attr, AttrData, Sym, OpId, Ty, TypeData, ValueId, Context};
use mlirformat::{Shaped, Const, Scalar};
use mlircontext::At;
use mlirformat::dialects::{arith, llvm, scf, xegpu, xevm};

use crate::passes::conversions::Build;
use super::{Conv, bits, load_cc, store_cc};

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId) -> bool {
    if let Some(r) = b.ssa.op(o).get::<xegpu::LoadGatherOp>() {
        return load(c, b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<xegpu::StoreScatterOp>() {
        return store(c, b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<xegpu::PrefetchOp>() {
        return prefetch(c, b, o, &r);
    }
    false
}

/// memref 的整数地址空间（不是 0 的才用），否则全局（1）
fn ptr_ty(ctx: &Context, t: Ty) -> Ty {
    let space = Shaped::memref(t, ctx).and_then(|m| m.memory_space(ctx).and_then(|s| ctx.attr_data(s).as_i64())).filter(|&s| s != 0).unwrap_or(1);
    mlirformat::Cursor::fixed_type(ctx, &alloc::format!("!llvm.ptr<{space}>"))
}

/// 基址转成 i64
fn base64(b: &mut Build<'_, '_>, v: ValueId, at: At) -> ValueId {
    if b.ty(v) == Ty::I64 { v } else { b.value(&arith::ExtUI { input: v, out: mlircontext::Ty::I64, ..Default::default() }, at) }
}

/// 基址加 `offset * bytes`（同上游 `addOffsetToBaseAddr`）
fn add_offset(b: &mut Build<'_, '_>, base: ValueId, offset: ValueId, bytes: i64, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let t = b.ty(base);
    let h_result = t;
    let size = b.value(&arith::Constant { value: ctx.attr(AttrData::int(bytes.into(), Some(t.clone()))), result: h_result, ..Default::default() }, at);
    let result_ty = t;
    let off = b.value(&arith::MulI { lhs: offset, rhs: size, result: result_ty, ..Default::default() }, at);
    b.value(&arith::AddI { lhs: base, rhs: off, result: t, ..Default::default() }, at)
}

/// 元素的位宽（标量即自身）
fn elem_bits(ctx: &Context, t: Ty) -> i64 {
    bits(ctx, if Shaped::of(t, ctx).and_then(|s| s.shape).is_some() { ctx.elem(t) } else { t })
}

fn with_cc(ctx: &Context, name: &str, cc: Attr) -> alloc::vec::Vec<(Sym, Attr)> {
    vec![(ctx.sym(&alloc::string::String::from(name)), cc)]
}

fn load(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &xegpu::LoadGatherOp) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let src = c.operand(b, r.source);
    let off = c.operand(b, r.offsets);
    let mask = c.operand(b, r.mask);
    let res = c.convert(ctx, r.value).unwrap_or_else(|| r.value.clone());
    let eb = elem_bits(ctx, res);
    if eb % 8 != 0 || Shaped::of(b.ty(off), ctx).and_then(|s| s.shape).is_some() || Shaped::of(b.ty(mask), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let at = At::Before(o);
    let base = base64(b, src, at);
    let addr = add_offset(b, base, off, eb / 8, at);
    let h_res = ptr_ty(ctx, b.ty(r.source));
    let ptr = b.value(&llvm::IntToPtrOp { arg: addr, res: h_res, ..Default::default() }, at);
    let results_ty: Vec<Ty> = vec![res];
    let n = b.op(&scf::If { condition: mask, results: results_ty, ..Default::default() }, at);
    let regions = b.ssa.op(n).regions().to_vec();
    let then_b = b.ssa.region_mut(regions[0]).add_block();
    let else_b = b.ssa.region_mut(regions[1]).add_block();
    let h_res = res;
    let l = b.op(&llvm::LoadOp { addr: ptr, res: h_res, ..Default::default() }, At::End(then_b));
    b.ssa.op_mut(l).edit(|o, ctx| o.extend_attrs(ctx, with_cc(ctx, "cache_control", load_cc(&r.l1_hint, &r.l3_hint))));
    let lv = b.ssa.op(l).results()[0];
    b.op(&scf::YieldOp { results: vec![lv], ..Default::default() }, At::End(then_b));
    let e = Shaped::of(res, ctx).and_then(|s| s.shape).map_or(res.clone(), |_| ctx.elem(res).clone());
    let zero = if let TypeData::Float(kind) = ctx.ty_data(e) { Const::scalar(Scalar::Float(mlirformat::ApFloat { *kind, bits: 0 }), e.clone()).into_attr(ctx) } else { ctx.attr(AttrData::int(i128::from(0), Some(ctx.int(bits(ctx, e) as u32)))) };
    let zero = if Shaped::of(res, ctx).and_then(|s| s.shape).is_some() { AttrData::Builtin { name: "dense".into(), body: alloc::format!("<{}>", if matches!(ctx.ty_data(e), TypeData::Float(_)) { "0.000000e+00" } else { "0" }).into(), ty: Some(res.clone()) } } else { zero };
    let h_result = res;
    let z = b.value(&arith::Constant { value: zero, result: h_result, ..Default::default() }, At::End(else_b));
    b.op(&scf::YieldOp { results: vec![z], ..Default::default() }, At::End(else_b));
    let v = b.ssa.op(n).results()[0];
    Conv::replace(b, o, v);
    true
}

fn store(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &xegpu::StoreScatterOp) -> bool {
    let val = c.operand(b, r.value);
    let dst = c.operand(b, r.dest);
    let off = c.operand(b, r.offsets);
    let mask = c.operand(b, r.mask);
    let eb = elem_bits(ctx, b.ty(val));
    if eb % 8 != 0 || Shaped::of(b.ty(off), ctx).and_then(|s| s.shape).is_some() || Shaped::of(b.ty(mask), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let at = At::Before(o);
    let base = base64(b, dst, at);
    let addr = add_offset(b, base, off, eb / 8, at);
    let h_res = ptr_ty(ctx, b.ty(r.dest));
    let ptr = b.value(&llvm::IntToPtrOp { arg: addr, res: h_res, ..Default::default() }, at);
    let n = b.op(&scf::If { condition: mask, results: vec![], ..Default::default() }, at);
    let regions = b.ssa.op(n).regions().to_vec();
    let then_b = b.ssa.region_mut(regions[0]).add_block();
    let s = b.op(&llvm::StoreOp { value: val, addr: ptr, ..Default::default() }, At::End(then_b));
    b.ssa.op_mut(s).edit(|o, ctx| o.extend_attrs(ctx, with_cc(ctx, "cache_control", store_cc(&r.l1_hint, &r.l3_hint))));
    b.op(&scf::YieldOp { results: vec![], ..Default::default() }, At::End(then_b));
    b.ssa.op_mut(o).erase();
    true
}

fn prefetch(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &xegpu::PrefetchOp) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let src = c.operand(b, r.source);
    let off = c.operand(b, r.offsets);
    let at = At::Before(o);
    let mut base = base64(b, src, at);
    if Shaped::of(b.ty(off), ctx).and_then(|s| s.shape).is_some() {
        return false;
    }
    let st = b.ty(r.source);
    let bytes = match Shaped::memref(st, ctx) {
        Some(m) => bits(ctx, m.elem()) / 8,
        None => match r.offset_align_byte.as_ref().and_then(|a| ctx.attr_data(*a).as_i64()) {
            Some(n) => n as i64,
            None => return false,
        },
    };
    base = add_offset(b, base, off, bytes, at);
    let h_res = ptr_ty(ctx, st);
    let ptr = b.value(&llvm::IntToPtrOp { arg: base, res: h_res, ..Default::default() }, at);
    b.op(&xevm::PrefetchOp { ptr, cache_control: Some(load_cc(&r.l1_hint, &r.l3_hint)), ..Default::default() }, at);
    b.ssa.op_mut(o).erase();
    true
}
