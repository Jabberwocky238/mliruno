//! `xevm.mma`、`xevm.prefetch`、`xevm.memfence` → OpenCL 内建函数调用（上游 `MMAToOCLPattern`、`PrefetchToOCLPattern`、
//! `MemfenceToOCLPattern`）

use crate::passes::conversions::llvm_const::lanes;
use super::cache::Levels;
use mlirformat::Cases;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use mlircontext::{OpId, Ty, TypeData, ValueId};
use mlircontext::At;
use mlirformat::dialects::{llvm, xevm};

use super::cache::Annotator;
use super::{FuncAttrs, device_call, mangle};
use crate::PassRewriter;

/// 换掉了就返回 `true`
pub(super) fn lower(rw: &mut PassRewriter<'_, '_>, o: OpId, ann: &mut Annotator) -> bool {
    if let Some(r) = rw.ssa().op(o).get::<xevm::MMAOp>() {
        mma(rw, o, &r);
    } else if let Some(r) = rw.ssa().op(o).get::<xevm::PrefetchOp>() {
        prefetch(rw, o, &r, ann);
    } else if let Some(r) = rw.ssa().op(o).get::<xevm::MemfenceOp>() {
        memfence(rw, o, &r);
    } else {
        return false;
    }
    true
}

/// 一个 dword 装几个元素（同上游 `getNumOperandsPerDword`）
fn per_dword(t: xevm::ElemType) -> Option<i64> {
    Some(match t {
        xevm::ElemType::f32 | xevm::ElemType::tf32 => 1,
        xevm::ElemType::bf16 | xevm::ElemType::f16 => 2,
        xevm::ElemType::u8 | xevm::ElemType::s8 | xevm::ElemType::bf8 | xevm::ElemType::f8 => 4,
        xevm::ElemType::e2m1 | xevm::ElemType::u4 | xevm::ElemType::s4 => 8,
        _ => return None,
    })
}

/// 位数不变地改成元素为 `elem` 的向量（不同才 bitcast）
pub(super) fn repack(rw: &mut PassRewriter<'_, '_>, v: ValueId, elem: Ty, at: At) -> ValueId {
    let ctx = rw.ctx();
    let t = rw.ty_of(v);
    let bits = lanes(ctx, t) * i64::from(ctx.bit_width(ctx.elem(t)).unwrap_or(0));
    let nt = ctx.vector(&[bits / i64::from(ctx.bit_width(elem).unwrap_or(1))], elem);
    if nt == t { v } else { rw.new_value(&llvm::BitcastOp { arg: v, res: nt, ..Default::default() }, at) }
}

fn mma(rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xevm::MMAOp) {
    let ctx = rw.ctx();
    let Some(c) = r.c else { return };
    let (ta, tb, td) = (r.types.a, r.types.b, r.types.d);
    let Some(tc) = r.types.c else { return };
    if tc != td || !matches!(tc, xevm::ElemType::s32 | xevm::ElemType::f32 | xevm::ElemType::f16 | xevm::ElemType::bf16) || matches!(ta, xevm::ElemType::s32 | xevm::ElemType::f32) || matches!(tb, xevm::ElemType::s32 | xevm::ElemType::f32) {
        return;
    }
    let Some(k) = per_dword(ta) else { return };
    let at = At::Before(o);
    let pa = if ta == xevm::ElemType::tf32 { TypeData::Float(mlircontext::FloatKind::F32) } else { TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 16 } };
    let pb = if tb == xevm::ElemType::tf32 { TypeData::Float(mlircontext::FloatKind::F32) } else { TypeData::Integer { signedness: mlircontext::Signedness::Signless, width: 32 } };
    let a = repack(rw, r.a, ctx.ty(pa), at);
    let bv = repack(rw, r.b, ctx.ty(pb), at);
    let c_orig = rw.ty_of(c);
    let bf16 = matches!(ctx.ty_data(ctx.elem(c_orig)), TypeData::Float(mlircontext::FloatKind::BF16));
    let c_ty = if bf16 { ctx.vector(&[lanes(ctx, c_orig)], Ty::I16) } else { c_orig };
    let cv = if bf16 { rw.new_value(&llvm::BitcastOp { arg: c, res: c_ty, ..Default::default() }, at) } else { c };
    let arg_tys = vec![rw.ty_of(a), rw.ty_of(bv), c_ty];
    let name = mangle(ctx, &format!("intel_sub_group_{}_{}_matrix_mad_k{}", ta.word(), tb.word(), 8 * k), &arg_tys, &[]);
    let fa = FuncAttrs { convergent: true, no_unwind: true, will_return: true, mem: Some(llvm::MemoryEffects::default()), ..Default::default() };
    let Some(call) = device_call(rw, o, &name, Some(c_ty), &arg_tys, vec![a, bv, cv], &[], fa, false) else { return };
    let mut v = rw.ssa().op(call).results()[0];
    if bf16 {
        v = rw.new_value(&llvm::BitcastOp { arg: v, res: c_orig, ..Default::default() }, at);
    }
    rw.replace(o, &[v]);
}

fn prefetch(rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xevm::PrefetchOp, ann: &mut Annotator) {
    let ctx = rw.ctx();
    let at = At::Before(o);
    let one = rw.llvm_const_bits(ctx, 64, 1, at);
    let ptr = ann.annotate(rw, o, r.ptr, r.cache_control.map_or_else(Levels::default, Levels::load), true, at);
    let args = vec![ptr, one];
    let tys: Vec<Ty> = args.iter().map(|&a| rw.ty_of(a)).collect();
    let fa = FuncAttrs { no_unwind: true, mem: Some(llvm::MemoryEffects { argMem: llvm::ModRefInfo::read, ..Default::default() }), ..Default::default() };
    if device_call(rw, o, "_Z8prefetchPU3AS1Kcm", None, &tys, args, &[], fa, false).is_some() {
        rw.erase(o);
    }
}

fn memfence(rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xevm::MemfenceOp) {
    let ctx = rw.ctx();
    let space = match r.addrspace {
        Some(xevm::AddrSpace::shared) => 1,
        Some(xevm::AddrSpace::global) => 2,
        _ => return,
    };
    let scope = match r.scope {
        xevm::MemScope::workgroup => 1,
        xevm::MemScope::device => 2,
        _ => return,
    };
    let at = At::Before(o);
    let acq_rel = rw.llvm_const_bits(ctx, 32, 4_u64, at);
    let sc = rw.llvm_const_bits(ctx, 32, (scope) as u64, at);
    let sp = rw.llvm_const_bits(ctx, 32, (space) as u64, at);
    let tys = vec![Ty::I32; 3];
    let name = mangle(ctx, "atomic_work_item_fence", &tys, &[]);
    let fa = FuncAttrs { no_unwind: true, ..Default::default() };
    if device_call(rw, o, &name, None, &tys, vec![sp, acq_rel, sc], &[], fa, false).is_some() {
        rw.erase(o);
    }
}
