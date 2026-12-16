//! `xevm.mma`、`xevm.prefetch`、`xevm.memfence` → OpenCL 内建函数调用（上游 `MMAToOCLPattern`、`PrefetchToOCLPattern`、
//! `MemfenceToOCLPattern`）

use crate::consts::IrBuild;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, OpId, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{llvm, xevm};

use super::super::Build;
use super::cache::Annotator;
use super::{FuncAttrs, device_call, ext, mangle, no_mem_effects};

/// 换掉了就返回 `true`
pub(super) fn lower(b: &mut Build<'_, '_>, o: OpId, ann: &mut Annotator) -> bool {
    if let Some(r) = b.ssa.op(o).get::<xevm::MMAOp>() {
        mma(b, o, &r);
    } else if let Some(r) = b.ssa.op(o).get::<xevm::PrefetchOp>() {
        prefetch(b, o, &r, ann);
    } else if let Some(r) = b.ssa.op(o).get::<xevm::MemfenceOp>() {
        memfence(b, o, &r);
    } else {
        return false;
    }
    true
}

/// `#xevm.mma_types<d=.., a=.., b=.., c=..>` 里 `key` 的元素类型名
pub(super) fn mma_type<'s>(a: &'s Attribute<'_>, key: &str) -> Option<&'s str> {
    a.inner()?.split(',').filter_map(|kv| kv.trim().split_once('=')).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim())
}

/// 一个 dword 装几个元素（同上游 `getNumOperandsPerDword`）
fn per_dword(t: &str) -> Option<i64> {
    Some(match t {
        "f32" | "tf32" => 1,
        "bf16" | "f16" => 2,
        "u8" | "s8" | "bf8" | "f8" => 4,
        "e2m1" | "u4" | "s4" => 8,
        _ => return None,
    })
}

pub(super) fn lanes(t: &Type<'_>) -> i64 {
    t.shape().map_or(1, |s| s.iter().map(|d| if let Dim::Static(k) = d { *k } else { 1 }).product())
}

/// 位数不变地改成元素为 `elem` 的向量（不同才 bitcast）
pub(super) fn repack(b: &mut Build<'_, '_>, v: ValueId, elem: Type<'static>, at: At) -> ValueId {
    let t = b.ty(v);
    let bits = lanes(&t) * i64::from(t.element_type().bit_width().unwrap_or(0));
    let nt = Type::vector(&[bits / i64::from(elem.bit_width().unwrap_or(1))], &[], elem);
    if nt == t { v } else { b.value(&llvm::BitcastOp { arg: v, res: b.ssa.interners().legacy_ty(&nt), ..Default::default() }, at) }
}

fn mma(b: &mut Build<'_, '_>, o: OpId, r: &xevm::MMAOp) {
    let Some(c) = r.c else { return };
    let (Some(ta), Some(tb), Some(tc), Some(td)) = (mma_type(&r.types, "a"), mma_type(&r.types, "b"), mma_type(&r.types, "c"), mma_type(&r.types, "d")) else { return };
    if tc != td || !matches!(tc, "s32" | "f32" | "f16" | "bf16") || matches!(ta, "s32" | "f32") || matches!(tb, "s32" | "f32") {
        return;
    }
    let Some(k) = per_dword(ta) else { return };
    let at = At::Before(o);
    let pa = if ta == "tf32" { Type::Float(mlircontext::FloatKind::F32) } else { Type::int(16) };
    let pb = if tb == "tf32" { Type::Float(mlircontext::FloatKind::F32) } else { Type::int(32) };
    let a = repack(b, r.a, pa, at);
    let bv = repack(b, r.b, pb, at);
    let c_orig = b.ty(c);
    let bf16 = matches!(c_orig.element_type(), Type::Float(mlircontext::FloatKind::BF16));
    let c_ty = if bf16 { Type::vector(&[lanes(&c_orig)], &[], Type::int(16)) } else { c_orig.clone() };
    let h_res = b.ssa.interners().legacy_ty(&c_ty);
    let cv = if bf16 { b.value(&llvm::BitcastOp { arg: c, res: h_res, ..Default::default() }, at) } else { c };
    let arg_tys = vec![b.ty(a), b.ty(bv), c_ty.clone()];
    let name = mangle(&format!("intel_sub_group_{ta}_{tb}_matrix_mad_k{}", 8 * k), &arg_tys, &[]);
    let fa = FuncAttrs { convergent: true, no_unwind: true, will_return: true, mem: Some(no_mem_effects()), ..Default::default() };
    let Some(call) = device_call(b, o, &name, Some(c_ty), &arg_tys, vec![a, bv, cv], &[], fa, false) else { return };
    let mut v = b.ssa.op(call).result(0);
    if bf16 {
        v = b.value(&llvm::BitcastOp { arg: v, res: b.ssa.interners().legacy_ty(&c_orig), ..Default::default() }, at);
    }
    b.ssa.op_mut(o).replace(&[v]);
}

fn prefetch(b: &mut Build<'_, '_>, o: OpId, r: &xevm::PrefetchOp, ann: &mut Annotator) {
    let at = At::Before(o);
    let h_res = b.ssa.interners().legacy_ty(&Type::int(64));
    let one = b.value(&llvm::ConstantOp { value: Attribute::of_int(1.into(), Type::int(64)), res: h_res, ..Default::default() }, at);
    let ptr = ann.annotate(b, o, r.ptr, r.cache_control.as_ref(), true, at);
    let args = vec![ptr, one];
    let tys: Vec<Type<'static>> = args.iter().map(|&a| b.ty(a)).collect();
    let fa = FuncAttrs { no_unwind: true, mem: Some(ext("llvm.memory_effects", "<other = none, argMem = read, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")), ..Default::default() };
    if device_call(b, o, "_Z8prefetchPU3AS1Kcm", None, &tys, args, &[], fa, false).is_some() {
        b.ssa.op_mut(o).erase();
    }
}

fn memfence(b: &mut Build<'_, '_>, o: OpId, r: &xevm::MemfenceOp) {
    let word = |a: Option<&Attribute<'_>>| a.and_then(|a| a.inner()).map(|s| s.trim().to_ascii_lowercase());
    let space = match word(r.addrspace.as_ref()).as_deref() {
        Some("shared") => 1,
        Some("global") => 2,
        _ => return,
    };
    let scope = match word(Some(&r.scope)).as_deref() {
        Some("workgroup") => 1,
        Some("device") => 2,
        _ => return,
    };
    let at = At::Before(o);
    let acq_rel = b.llvm_const_bits(32, (4) as u64, at);
    let sc = b.llvm_const_bits(32, (scope) as u64, at);
    let sp = b.llvm_const_bits(32, (space) as u64, at);
    let tys = vec![Type::int(32); 3];
    let name = mangle("atomic_work_item_fence", &tys, &[]);
    let fa = FuncAttrs { no_unwind: true, ..Default::default() };
    if device_call(b, o, &name, None, &tys, vec![sp, acq_rel, sc], &[], fa, false).is_some() {
        b.ssa.op_mut(o).erase();
    }
}
