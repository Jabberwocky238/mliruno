//! 微缩放浮点：`xevm.truncf` / `xevm.extf` / `xevm.mma_mx` → IGC 内建函数（上游 `TruncfToOCLPattern`、
//! `ExtfToOCLPattern`、`MMAMxToOCLPattern`）。只支持向量；f16 ↔ f8/bf8 一次 16 个元素，e2m1 另走查表 / 降尺度。

use crate::consts::IrBuild;
use alloc::format;


use mlircontext::{Attribute, FloatKind, OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{llvm, xevm};

use crate::passes::conversions::Build;
use super::misc::{lanes, mma_type, repack};
use super::{FuncAttrs, device_call, mangle, no_mem_effects};

/// `src_etype = f16` 一类属性里的元素类型名
fn etype<'s>(a: &'s Attribute<'_>) -> Option<&'s str> {
    Some(a.inner()?.split_once('=')?.1.trim())
}

fn attrs() -> FuncAttrs {
    FuncAttrs { convergent: true, no_unwind: true, will_return: true, mem: Some(no_mem_effects()), ..Default::default() }
}

fn vec_of(n: i64, e: Type<'static>) -> Type<'static> {
    Type::vector(&[n], &[], e)
}

/// 调用 `name(args) -> ret`，返回结果
fn call(b: &mut Build<'_, '_>, o: OpId, name: &str, ret: Type<'static>, args: &[ValueId]) -> Option<ValueId> {
    let tys: alloc::vec::Vec<Type<'static>> = args.iter().map(|&a| b.ty(a)).collect();
    let c = device_call(b, o, name, Some(ret), &tys, args.to_vec(), &[], attrs(), false)?;
    Some(b.ssa.op(c).result(0))
}

fn bitcast(b: &mut Build<'_, '_>, v: ValueId, t: Type<'static>, at: At) -> ValueId {
    b.value(&llvm::BitcastOp { arg: v, res: b.ssa.interners().legacy_ty(&t), ..Default::default() }, at)
}

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId) -> bool {
    let v = if let Some(r) = b.ssa.op(o).get::<xevm::TruncfOp>() {
        truncf(b, o, &r)
    } else if let Some(r) = b.ssa.op(o).get::<xevm::ExtfOp>() {
        extf(b, o, &r)
    } else if let Some(r) = b.ssa.op(o).get::<xevm::MMAMxOp>() {
        mma_mx(b, o, &r)
    } else {
        return false;
    };
    let Some(v) = v else { return false };
    b.ssa.op_mut(o).replace(&[v]);
    true
}

fn truncf(b: &mut Build<'_, '_>, o: OpId, r: &xevm::TruncfOp) -> Option<ValueId> {
    let (se, de) = (etype(&r.src_etype)?, etype(&r.dst_etype)?);
    let dst = b.ssa.interners().legacy_type(r.dst).clone();
    let st = b.ty(r.src);
    if st.shape().is_none() || lanes(&st) != 16 || dst.shape().is_none() {
        return None;
    }
    let at = At::Before(o);
    let mut src = r.src;
    if de == "e2m1" {
        let cast = bitcast(b, src, vec_of(8, Type::int(32)), at);
        let name = if se == "f16" { "__builtin_IB_dnscl_hf16" } else { "__builtin_IB_dnscl_bf16" };
        let c: alloc::vec::Vec<ValueId> = (0..4).map(|k| b.llvm_const_bits(32, (k) as u64, at)).collect();
        let dnscl = |b: &mut Build<'_, '_>, i0: ValueId, i1: ValueId, ty: ValueId, mode: ValueId| -> Option<ValueId> {
            let h_res = mlircontext::Ty::I32;
            let a1 = b.value(&llvm::ExtractElementOp { vector: cast, position: i0, res: h_res, ..Default::default() }, at);
            let h_res = mlircontext::Ty::I32;
            let a2 = b.value(&llvm::ExtractElementOp { vector: cast, position: i1, res: h_res, ..Default::default() }, at);
            call(b, o, name, Type::int(32), &[a1, a2, ty, mode])
        };
        let even = dnscl(b, c[0], c[2], c[1], c[0])?;
        let odd = dnscl(b, c[1], c[3], c[1], c[2])?;
        let h_res = mlircontext::Ty::I32;
        let first = b.value(&llvm::OrOp { lhs: even, rhs: odd, res: h_res, ..Default::default() }, at);
        let c2: alloc::vec::Vec<ValueId> = (4..8).map(|k| b.llvm_const_bits(32, (k) as u64, at)).collect();
        let even = dnscl(b, c2[0], c2[2], c[1], c[0])?;
        let odd = dnscl(b, c2[1], c2[3], c[1], c[2])?;
        let h_res = mlircontext::Ty::I32;
        let second = b.value(&llvm::OrOp { lhs: even, rhs: odd, res: h_res, ..Default::default() }, at);
        let v2 = vec_of(2, Type::int(32));
        let h_res = b.ssa.interners().legacy_ty(&v2);
        let mut comb = b.value(&llvm::UndefOp { res: h_res, ..Default::default() }, at);
        comb = b.value(&llvm::InsertElementOp { vector: comb, value: first, position: c[0], res: b.ssa.interners().legacy_ty(&v2), ..Default::default() }, at);
        comb = b.value(&llvm::InsertElementOp { vector: comb, value: second, position: c[1], res: b.ssa.interners().legacy_ty(&v2), ..Default::default() }, at);
        return Some(bitcast(b, comb, dst.clone(), at));
    }
    if se == "bf16" {
        src = bitcast(b, src, vec_of(16, Type::int(16)), at);
        src = call(b, o, "__builtin_IB_bftof_16", vec_of(16, Type::Float(FloatKind::F32)), &[src])?;
        let name = mangle("convert_half16", &[b.ty(src)], &[]);
        src = call(b, o, &name, vec_of(16, Type::Float(FloatKind::F16)), &[src])?;
    }
    let name = match de {
        "bf8" => "__builtin_IB_hftobf8_16",
        "f8" => "__builtin_IB_hftohf8_16",
        _ => return None,
    };
    call(b, o, name, dst.clone(), &[src])
}

fn extf(b: &mut Build<'_, '_>, o: OpId, r: &xevm::ExtfOp) -> Option<ValueId> {
    let (se, de) = (etype(&r.src_etype)?, etype(&r.dst_etype)?);
    let dst = b.ssa.interners().legacy_type(r.dst).clone();
    let st = b.ty(r.src);
    if st.shape().is_none() || dst.shape().is_none() {
        return None;
    }
    let at = At::Before(o);
    if se == "e2m1" {
        if lanes(&st) != 8 || lanes(&dst) != 16 {
            return None;
        }
        let idx = b.llvm_const_bits(32, (if de == "f16" { 7 } else { 5 }) as u64, at);
        let lut = call(b, o, "__builtin_IB_shfl_idx4_lut", vec_of(16, Type::int(32)), &[idx])?;
        let packed = call(b, o, "__builtin_IB_shfl_idx4_to_fp16_8_packed", vec_of(8, Type::int(32)), &[lut, r.src])?;
        return Some(bitcast(b, packed, dst.clone(), at));
    }
    if lanes(&st) != 16 {
        return None;
    }
    let name = if se == "bf8" { "__builtin_IB_bf8tohf_16" } else { "__builtin_IB_hf8tohf_16" };
    let h = call(b, o, name, vec_of(16, Type::Float(FloatKind::F16)), &[r.src])?;
    if de == "f16" {
        return Some(h);
    }
    let name = mangle("convert_float16", &[b.ty(h)], &[]);
    let f = call(b, o, &name, vec_of(16, Type::Float(FloatKind::F32)), &[h])?;
    let i = call(b, o, "__builtin_IB_ftobf_16", vec_of(16, Type::int(16)), &[f])?;
    Some(bitcast(b, i, dst.clone(), at))
}

/// IGC 内建函数名里的元素类型（同上游 `builtinElemType`）
fn builtin_elem(t: &str) -> &str {
    match t {
        "f8" => "hf8",
        "bf16" => "bf",
        "f16" => "hf",
        "f32" => "f",
        t => t,
    }
}

fn mma_mx(b: &mut Build<'_, '_>, o: OpId, r: &xevm::MMAMxOp) -> Option<ValueId> {
    let c = r.c?;
    let (ta, tb, tc, td) = (mma_type(&r.types, "a")?, mma_type(&r.types, "b")?, mma_type(&r.types, "c")?, mma_type(&r.types, "d")?);
    if tc != td {
        return None;
    }
    let at = At::Before(o);
    let pa = if ta == "tf32" { Type::Float(FloatKind::F32) } else { Type::int(16) };
    let pb = if tb == "tf32" { Type::Float(FloatKind::F32) } else { Type::int(32) };
    let a = repack(b, r.a, pa, at);
    let bv = repack(b, r.b, pb, at);
    let c_orig = b.ty(c);
    let bf16 = matches!(c_orig.element_type(), Type::Float(FloatKind::BF16));
    let c_ty = if bf16 { vec_of(lanes(&c_orig), Type::int(16)) } else { c_orig.clone() };
    let cv = if bf16 { bitcast(b, c, c_ty.clone(), at) } else { c };
    let name = format!("__builtin_IB_sub_group16_bdpas_{}_{}_{}_{}_8_8", builtin_elem(td), builtin_elem(tc), builtin_elem(ta), builtin_elem(tb));
    let mut v = call(b, o, &name, c_ty, &[cv, a, bv, r.scale_a, r.scale_b])?;
    if bf16 {
        v = bitcast(b, v, c_orig, at);
    }
    Some(v)
}
