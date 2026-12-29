//! fence、dpas / dpas_mx 与微缩放 arith.extf / arith.truncf（上游 `FenceToXeVMPattern`、`DpasToXeVMPattern`、
//! `DpasMxToXeVMPattern`、`ExtfToXeVMPattern`、`TruncfToXeVMPattern`）

use mlirformat::Shaped;
use alloc::format;
use alloc::string::String;

use mlircontext::{Attr, AttrData, FloatKind, OpId, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::{arith, vector, xegpu, xevm};

use crate::passes::conversions::Build;
use crate::passes::dialects::xegpu_chip as chip;
use super::{Conv, bits, ext, lanes, vec_of};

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

/// `xegpu<memory_space global>` 一类属性的取值
fn word(a: Attr) -> String {
    a.inner().and_then(|s| s.split_whitespace().last()).map_or_else(String::new, String::from)
}

fn fence(b: &mut Build<'_, '_>, o: OpId, r: &xegpu::FenceOp) -> bool {
    let ctx = &b.ssa.ctx().clone();
    let scope = if word(&r.fence_scope) == "gpu" { "device" } else { "workgroup" };
    let space = if word(&r.memory_kind) == "slm" { "shared" } else { "global" };
    let m = xevm::MemfenceOp { scope: ext(ctx, "xevm.mem_scope", &format!("<{scope}>")), addrspace: Some(ext(ctx, "xevm.addr_space", &format!("<{space}>"))), ..Default::default() };
    b.op(&m, At::Before(o));
    b.ssa.op_mut(o).erase();
    true
}

/// 元素类型的 xevm 编码（同上游 `encodePrecision`）
fn precision(ctx: &Context, t: Ty) -> Option<&'static str> {
    use mlircontext::Signedness::{Signed, Signless, Unsigned};
    Some(match ctx.ty_data(t) {
        &TypeData::Float(mlircontext::FloatKind::BF16) => "bf16",
        &TypeData::Float(mlircontext::FloatKind::F16) => "f16",
        TypeData::Float(FloatKind::TF32) => "tf32",
        TypeData::Integer { signedness: Unsigned, width: 8 } => "u8",
        TypeData::Integer { signedness: Signless | Signed, width: 8 } => "s8",
        &TypeData::Float(mlircontext::FloatKind::F32) => "f32",
        TypeData::Integer { signedness: Signless | Signed, width: 32 } => "s32",
        _ => return narrow(ctx, t),
    })
}

/// 一个 dword 装几个元素（同上游 `getNumOperandsPerDword`）
fn per_dword(p: &str) -> Option<i64> {
    Some(match p {
        "tf32" => 1,
        "bf16" | "f16" => 2,
        "u8" | "s8" | "f8" | "bf8" => 4,
        "e2m1" => 8,
        _ => return None,
    })
}

/// `t` 型的零向量常量
fn zeros(b: &mut Build<'_, '_>, t: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let body = if matches!(ctx.ty_data(ctx.elem(t)), TypeData::Float(_)) { "<0.000000e+00>" } else { "<0>" };
    b.value(&arith::Constant { value: ctx.attr(AttrData::Builtin { name: "dense".into(), body: body.into(), ty: Some(t.clone()) }), result: t, ..Default::default() }, at)
}

fn mma_attrs(ctx: &Context, m: i64, pa: &str, pb: &str, pc: &str, pd: &str) -> Option<(Attr, Attr)> {
    let k = DEPTH * per_dword(pa)?;
    Some((ext(ctx, "xevm.mma_shape", &format!("<m = {m}, n = {EXEC}, k = {k}>")), ext(ctx, "xevm.mma_types", &format!("<d = {pd}, a = {pa}, b = {pb}, c = {pc}>"))))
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
    let Some((shape, types)) = mma_attrs(ctx, lanes(ctx, ct), pa, pb, pc, pd) else { return false };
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
    let Some((shape, types)) = mma_attrs(ctx, lanes(ctx, ct), pa, pb, pc, pd) else { return false };
    let v = b.value(&xevm::MMAMxOp { a, b: bv, scale_a: sa, scale_b: sb, c: Some(acc), shape, types, d: res, ..Default::default() }, at);
    Conv::replace(b, o, v);
    true
}

/// 微缩放窄浮点的名字（f8E5M2 / f8E4M3FN / f4E2M1FN）
fn narrow(ctx: &Context, t: Ty) -> Option<&'static str> {
    Some(match ctx.ty_data(t) {
        TypeData::Float(FloatKind::F8E5M2) => "bf8",
        TypeData::Float(FloatKind::F8E4M3FN) => "f8",
        TypeData::Float(FloatKind::F4E2M1FN) => "e2m1",
        _ => return None,
    })
}

fn half(t: Ty) -> Option<&'static str> {
    match t {
        Ty::F16 => Some("f16"),
        Ty::BF16 => Some("bf16"),
        _ => None,
    }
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
    let (Some(se), Some(de)) = (narrow(ctx, ctx.elem(st)), half(ctx.elem(dt))) else { return false };
    let at = At::Before(o);
    let src = c.operand(b, r.input);
    let src = pack4(b, src, at);
    let Some(res) = c.convert(ctx, dt) else { return false };
    let v = b.value(&xevm::ExtfOp { src, src_etype: ext(ctx, "xevm", &format!("<ext_src_etype src_etype = {se}>")), dst_etype: ext(ctx, "xevm", &format!("<ext_dst_etype dst_etype = {de}>")), dst: res, ..Default::default() }, at);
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
    let (Some(se), Some(de)) = (half(ctx.elem(st)), narrow(ctx, ctx.elem(dt))) else { return false };
    let at = At::Before(o);
    let src = c.operand(b, r.input);
    let packed = vec_of(ctx, lanes(ctx, dt) * bits(ctx, ctx.elem(dt)) / 8, Ty::I8);
    let mut v = b.value(&xevm::TruncfOp { src, src_etype: ext(ctx, "xevm", &format!("<src_etype src_etype = {se}>")), dst_etype: ext(ctx, "xevm", &format!("<dst_etype dst_etype = {de}>")), dst: packed, ..Default::default() }, at);
    let Some(res) = c.convert(ctx, dt) else { return false };
    if res != packed {
        v = b.value(&vector::BitCastOp { source: v, result: res, ..Default::default() }, at);
    }
    Conv::replace(b, o, v);
    true
}
