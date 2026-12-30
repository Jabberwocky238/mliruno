//! fence、dpas / dpas_mx 与微缩放 arith.extf / arith.truncf（上游 `FenceToXeVMPattern`、`DpasToXeVMPattern`、
//! `DpasMxToXeVMPattern`、`ExtfToXeVMPattern`、`TruncfToXeVMPattern`）

use mlirformat::Shaped;

use mlircontext::{AttrData, FloatKind, OpId, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::{arith, vector, xegpu, xevm};

use crate::passes::conversions::Build;
use crate::passes::dialects::xegpu_chip as chip;
use super::{Conv, bits, lanes, vec_of};

/// 子组宽度与脉动阵列深度
const EXEC: i64 = 16;
const DEPTH: i64 = 8;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId) -> bool {
    if let Some(r) = b.ssa.op(o).get::<xegpu::FenceOp>() {
        return fence(b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<xegpu::DpasOp>() {
        return dpas(b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<xegpu::DpasMxOp>() {
        return dpas_mx(c, b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<arith::ExtF>() {
        return extf(c, b, o, &r);
    }
    if let Some(r) = b.ssa.op(o).get::<arith::TruncF>() {
        return truncf(c, b, o, &r);
    }
    false
}

fn fence(b: &mut Build<'_, '_>, o: OpId, r: &xegpu::FenceOp) -> bool {
    let scope = if r.fence_scope == xegpu::FenceScope::gpu { xevm::MemScope::device } else { xevm::MemScope::workgroup };
    let space = if r.memory_kind == xegpu::MemorySpace::slm { xevm::AddrSpace::shared } else { xevm::AddrSpace::global };
    let m = xevm::MemfenceOp { scope, addrspace: Some(space), ..Default::default() };
    b.op(&m, At::Before(o));
    b.ssa.op_mut(o).erase();
    true
}

/// 元素类型的 xevm 编码（同上游 `encodePrecision`）
fn precision(ctx: &Context, t: Ty) -> Option<xevm::ElemType> {
    use mlircontext::Signedness::{Signed, Signless, Unsigned};
    Some(match ctx.ty_data(t) {
        &TypeData::Float(mlircontext::FloatKind::BF16) => xevm::ElemType::bf16,
        &TypeData::Float(mlircontext::FloatKind::F16) => xevm::ElemType::f16,
        TypeData::Float(FloatKind::TF32) => xevm::ElemType::tf32,
        TypeData::Integer { signedness: Unsigned, width: 8 } => xevm::ElemType::u8,
        TypeData::Integer { signedness: Signless | Signed, width: 8 } => xevm::ElemType::s8,
        &TypeData::Float(mlircontext::FloatKind::F32) => xevm::ElemType::f32,
        TypeData::Integer { signedness: Signless | Signed, width: 32 } => xevm::ElemType::s32,
        _ => return narrow(ctx, t),
    })
}

/// 一个 dword 装几个元素（同上游 `getNumOperandsPerDword`）
fn per_dword(p: xevm::ElemType) -> Option<i64> {
    Some(match p {
        xevm::ElemType::tf32 => 1,
        xevm::ElemType::bf16 | xevm::ElemType::f16 => 2,
        xevm::ElemType::u8 | xevm::ElemType::s8 | xevm::ElemType::f8 | xevm::ElemType::bf8 => 4,
        xevm::ElemType::e2m1 => 8,
        _ => return None,
    })
}

/// `t` 型的零向量常量
fn zeros(b: &mut Build<'_, '_>, t: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let body = if matches!(ctx.ty_data(ctx.elem(t)), TypeData::Float(_)) { "<0.000000e+00>" } else { "<0>" };
    b.value(&arith::Constant { value: ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym(body), ty: Some(t.clone()) }), result: t, ..Default::default() }, at)
}

fn mma_attrs(m: i64, a: xevm::ElemType, b: xevm::ElemType, c: xevm::ElemType, d: xevm::ElemType) -> Option<(xevm::MMAShape, xevm::MMATypes)> {
    let k = DEPTH * per_dword(a)?;
    Some((xevm::MMAShape { m, n: EXEC, k }, xevm::MMATypes { d, a, b, c: Some(c) }))
}

fn dpas(b: &mut Build<'_, '_>, o: OpId, r: &xegpu::DpasOp) -> bool {
    let ctx = &b.ssa.ctx().clone();
    if chip(b.ssa, o).is_none() {
        return false;
    }
    let at = At::Before(o);
    let (Some(pa), Some(pb)) = (precision(ctx, ctx.elem(b.ty(r.lhs))), precision(ctx, ctx.elem(b.ty(r.rhs)))) else { return false };
    let res = r.result.clone();
    let h1 = res.clone();
    let c = match r.acc {
        Some(c) => c,
        None => zeros(b, h1, at),
    };
    let ct = b.ty(c);
    let (Some(pc), Some(pd)) = (precision(ctx, ctx.elem(ct)), precision(ctx, ctx.elem(res))) else { return false };
    let flat = vec_of(ctx, lanes(ctx, ct), ctx.elem(ct).clone());
    let result_ty = flat;
    let cv = if flat != ct { b.value(&vector::ShapeCastOp { source: c, result: result_ty, ..Default::default() }, at) } else { c };
    let Some((shape, types)) = mma_attrs(lanes(ctx, ct), pa, pb, pc, pd) else { return false };
    let mut v = b.value(&xevm::MMAOp { a: r.lhs, b: r.rhs, c: Some(cv), shape, types, d: flat, ..Default::default() }, at);
    if flat != ct {
        v = b.value(&vector::ShapeCastOp { source: v, result: res, ..Default::default() }, at);
    }
    b.ssa.op_mut(o).replace(&[v]);
    true
}

/// 4 位元素的向量按字节重新打包
fn pack4(b: &mut Build<'_, '_>, v: ValueId, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let t = b.ty(v);
    if bits(ctx, ctx.elem(t)) != 4 {
        return v;
    }
    b.value(&vector::BitCastOp { source: v, result: vec_of(ctx, lanes(ctx, t) / 2, Ty::I8), ..Default::default() }, at)
}

fn dpas_mx(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &xegpu::DpasMxOp) -> bool {
    let ctx = &b.ssa.ctx().clone();
    if chip(b.ssa, o).is_none() {
        return false;
    }
    let (Some(sa), Some(sb)) = (r.scale_a, r.scale_b) else { return false };
    let at = At::Before(o);
    let (Some(pa), Some(pb)) = (precision(ctx, ctx.elem(b.ty(r.a))), precision(ctx, ctx.elem(b.ty(r.b)))) else { return false };
    let Some(res) = c.convert(ctx, r.result) else { return false };
    // 同上游适配器：按操作数顺序取转换后的值
    let a = c.operand(b, r.a);
    let bv = c.operand(b, r.b);
    let acc = r.acc.map(|v| c.operand(b, v));
    let sa = c.operand(b, sa);
    let sb = c.operand(b, sb);
    let acc = match acc {
        Some(v) => v,
        None => zeros(b, res, at),
    };
    let a = pack4(b, a, at);
    let bv = pack4(b, bv, at);
    let ct = b.ty(acc);
    let (Some(pc), Some(pd)) = (precision(ctx, ctx.elem(ct)), precision(ctx, ctx.elem(res))) else { return false };
    let Some((shape, types)) = mma_attrs(lanes(ctx, ct), pa, pb, pc, pd) else { return false };
    let v = b.value(&xevm::MMAMxOp { a, b: bv, scale_a: sa, scale_b: sb, c: Some(acc), shape, types, d: res, ..Default::default() }, at);
    Conv::replace(b, o, v);
    true
}

/// 微缩放窄浮点的名字（f8E5M2 / f8E4M3FN / f4E2M1FN）
fn narrow(ctx: &Context, t: Ty) -> Option<xevm::ElemType> {
    Some(match ctx.ty_data(t) {
        TypeData::Float(FloatKind::F8E5M2) => xevm::ElemType::bf8,
        TypeData::Float(FloatKind::F8E4M3FN) => xevm::ElemType::f8,
        TypeData::Float(FloatKind::F4E2M1FN) => xevm::ElemType::e2m1,
        _ => return None,
    })
}

/// 一维、16 个元素的向量
fn rank1(ctx: &Context, t: Ty) -> bool {
    Shaped::of(t, ctx).and_then(|s| s.shape).is_some_and(|s| s.len() == 1)
}

fn extf(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &arith::ExtF) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let st = b.ty(r.input);
    let dt = r.out.clone();
    if !rank1(ctx, st) || !rank1(ctx, dt) || lanes(ctx, dt) != 16 {
        return false;
    }
    let src_etype = xevm::ExtfSrcElemType {
        etype: match narrow(ctx, ctx.elem(st)) {
            Some(xevm::ElemType::bf8) => xevm::ExtfSrcElemTypes::bf8,
            Some(xevm::ElemType::f8) => xevm::ExtfSrcElemTypes::f8,
            Some(xevm::ElemType::e2m1) => xevm::ExtfSrcElemTypes::e2m1,
            _ => return false,
        },
    };
    let dst_etype = xevm::ExtfDstElemType {
        etype: match ctx.elem(dt) {
            Ty::F16 => xevm::ExtfDstElemTypes::f16,
            Ty::BF16 => xevm::ExtfDstElemTypes::bf16,
            _ => return false,
        },
    };
    let at = At::Before(o);
    let src = c.operand(b, r.input);
    let src = pack4(b, src, at);
    let Some(res) = c.convert(ctx, dt) else { return false };
    let v = b.value(&xevm::ExtfOp { src, src_etype, dst_etype, dst: res, ..Default::default() }, at);
    Conv::replace(b, o, v);
    true
}

fn truncf(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &arith::TruncF) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let st = b.ty(r.input);
    let dt = r.out.clone();
    if !rank1(ctx, st) || !rank1(ctx, dt) || lanes(ctx, st) != 16 {
        return false;
    }
    let src_etype = xevm::TruncfSrcElemType {
        etype: match ctx.elem(st) {
            Ty::F16 => xevm::TruncfSrcElemTypes::f16,
            Ty::BF16 => xevm::TruncfSrcElemTypes::bf16,
            _ => return false,
        },
    };
    let dst_etype = xevm::TruncfDstElemType {
        etype: match narrow(ctx, ctx.elem(dt)) {
            Some(xevm::ElemType::bf8) => xevm::TruncfDstElemTypes::bf8,
            Some(xevm::ElemType::f8) => xevm::TruncfDstElemTypes::f8,
            Some(xevm::ElemType::e2m1) => xevm::TruncfDstElemTypes::e2m1,
            _ => return false,
        },
    };
    let at = At::Before(o);
    let src = c.operand(b, r.input);
    let packed = vec_of(ctx, lanes(ctx, dt) * bits(ctx, ctx.elem(dt)) / 8, Ty::I8);
    let mut v = b.value(&xevm::TruncfOp { src, src_etype, dst_etype, dst: packed, ..Default::default() }, at);
    let Some(res) = c.convert(ctx, dt) else { return false };
    if res != packed {
        v = b.value(&vector::BitCastOp { source: v, result: res, ..Default::default() }, at);
    }
    Conv::replace(b, o, v);
    true
}
