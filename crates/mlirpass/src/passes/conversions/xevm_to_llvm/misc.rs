//! `xevm.mma`、`xevm.prefetch`、`xevm.memfence` → OpenCL 内建函数调用（上游 `MMAToOCLPattern`、`PrefetchToOCLPattern`、
//! `MemfenceToOCLPattern`）

use mlirformat::Shaped;
use crate::consts::IrBuild;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, OpId, Ty, TypeData, ValueId, Context};
use mlircontext::At;
use mlirformat::dialects::{llvm, xevm};

use crate::passes::conversions::Build;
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
pub(super) fn mma_type<'s>(a: Attr, key: &str) -> Option<&'s str> {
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

pub(super) fn lanes(ctx: &Context, t: Ty) -> i64 {
    Shaped::of(t, ctx).and_then(|s| s.shape).map_or(1, |s| s.iter().map(|d| if let Dim::Static(k) = d { k } else { &1 }).product())
}

/// 位数不变地改成元素为 `elem` 的向量（不同才 bitcast）
pub(super) fn repack(b: &mut Build<'_, '_>, v: ValueId, elem: Ty, at: At) -> ValueId {
    let ctx = &b.ssa.ctx().clone();
    let t = b.ty(v);
    let bits = lanes(ctx, t) * i64::from(ctx.bit_width(ctx.elem(t)).unwrap_or(0));
    let nt = ctx.vector(&[bits / i64::from(ctx.bit_width(elem).unwrap_or(1))], elem);
    if nt == t { v } else { b.value(&llvm::BitcastOp { arg: v, res: nt, ..Default::default() }, at) }
}

fn mma(b: &mut Build<'_, '_>, o: OpId, r: &xevm::MMAOp) {
    let ctx = &b.ssa.ctx().clone();
    let Some(c) = r.c else { return };
    let (Some(ta), Some(tb), Some(tc), Some(td)) = (mma_type(&r.types, "a"), mma_type(&r.types, "b"), mma_type(&r.types, "c"), mma_type(&r.types, "d")) else { return };
    if tc != td || !matches!(tc, "s32" | "f32" | "f16" | "bf16") || matches!(ta, "s32" | "f32") || matches!(tb, "s32" | "f32") {
        return;
    }
    let Some(k) = per_dword(ta) else { return };
    let at = At::Before(o);
    let pa = if ta == "tf32" { TypeData::Float(mlircontext::FloatKind::F32) } else { TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 16 } };
    let pb = if tb == "tf32" { TypeData::Float(mlircontext::FloatKind::F32) } else { TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 32 } };
    let a = repack(b, r.a, pa, at);
    let bv = repack(b, r.b, pb, at);
    let c_orig = b.ty(c);
    let bf16 = matches!(ctx.ty_data(ctx.elem(c_orig)), TypeData::Float(mlircontext::FloatKind::BF16));
    let c_ty = if bf16 { ctx.vector(&[lanes(ctx, c_orig)], Ty::I16) } else { c_orig.clone() };
    let h_res = c_ty;
    let cv = if bf16 { b.value(&llvm::BitcastOp { arg: c, res: h_res, ..Default::default() }, at) } else { c };
    let arg_tys = vec![b.ty(a), b.ty(bv), c_ty.clone()];
    let name = mangle(&format!("intel_sub_group_{ta}_{tb}_matrix_mad_k{}", 8 * k), &arg_tys, &[]);
    let fa = FuncAttrs { convergent: true, no_unwind: true, will_return: true, mem: Some(no_mem_effects(ctx)), ..Default::default() };
    let Some(call) = device_call(b, o, &name, Some(c_ty), &arg_tys, vec![a, bv, cv], &[], fa, false) else { return };
    let mut v = b.ssa.op(call).results()[0];
    if bf16 {
        v = b.value(&llvm::BitcastOp { arg: v, res: c_orig, ..Default::default() }, at);
    }
    b.ssa.op_mut(o).replace(&[v]);
}

fn prefetch(b: &mut Build<'_, '_>, o: OpId, r: &xevm::PrefetchOp, ann: &mut Annotator) {
    let ctx = &b.ssa.ctx().clone();
    let at = At::Before(o);
    let h_res = mlircontext::Ty::I64;
    let one = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(1.into(), Some(Ty::I64))), res: h_res, ..Default::default() }, at);
    let ptr = ann.annotate(b, o, r.ptr, r.cache_control.as_ref(), true, at);
    let args = vec![ptr, one];
    let tys: Vec<Ty> = args.iter().map(|&a| b.ty(a)).collect();
    let fa = FuncAttrs { no_unwind: true, mem: Some(ext(ctx, "llvm.memory_effects", "<other = none, argMem = read, inaccessibleMem = none, errnoMem = none, targetMem0 = none, targetMem1 = none>")), ..Default::default() };
    if device_call(b, o, "_Z8prefetchPU3AS1Kcm", None, &tys, args, &[], fa, false).is_some() {
        b.ssa.op_mut(o).erase();
    }
}

fn memfence(b: &mut Build<'_, '_>, o: OpId, r: &xevm::MemfenceOp) {
    let ctx = &b.ssa.ctx().clone();
    let word = |a: Option<Attr>| a.and_then(|a| a.inner()).map(|s| s.trim().to_ascii_lowercase());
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
    let acq_rel = b.llvm_const_bits(ctx, 32, (4) as u64, at);
    let sc = b.llvm_const_bits(ctx, 32, (scope) as u64, at);
    let sp = b.llvm_const_bits(ctx, 32, (space) as u64, at);
    let tys = vec![Ty::I32; 3];
    let name = mangle(ctx, "atomic_work_item_fence", &tys, &[]);
    let fa = FuncAttrs { no_unwind: true, ..Default::default() };
    if device_call(b, o, &name, None, &tys, vec![sp, acq_rel, sc], &[], fa, false).is_some() {
        b.ssa.op_mut(o).erase();
    }
}
