//! create_nd_tdesc 与 load_nd / store_nd / prefetch_nd（上游 `CreateNdDescToXeVMPattern`、
//! `LoadStorePrefetchNdToXeVMPattern`）

use crate::consts::CtxBuild;
use mlirformat::{ApInt, Const};
use crate::consts::ConstQuery;
use alloc::vec::Vec;

use mlircontext::{AttrData, OpId, Ty, ValueId, Context};
use mlirformat::Shaped;
use mlircontext::At;
use mlirformat::dialects::{arith, llvm, vector, xegpu, xevm};

use super::{Conv, Ofr, Tdesc, bits, encode, lanes, load_cc, mixed, store_cc};
use crate::PassRewriter;

/// 子组宽度（上游 `executionSize`）与脉动阵列深度（`systolicDepth`）
const EXEC: i64 = 16;
const DEPTH: i64 = 8;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId) -> bool {
    let ctx = rw.ctx();
    if let Some(r) = rw.ssa().op(o).get::<xegpu::CreateNdDescOp>() {
        return create(c, rw, o, &r);
    }
    let (tdesc, offsets, kind) = if let Some(r) = rw.ssa().op(o).get::<xegpu::LoadNdOp>() {
        let tr = r.transpose.as_ref().and_then(|a| Const::ints_of(ctx, *a)).is_some_and(|t| t.first() == Some(&1));
        (r.tensor_desc, mixed(ctx, Some(r.const_offsets), &r.offsets), Kind::Load { res: r.value, packed: r.packed, transpose: tr, cc: load_cc(r.l1_hint, r.l3_hint) })
    } else if let Some(r) = rw.ssa().op(o).get::<xegpu::StoreNdOp>() {
        (r.tensor_desc, mixed(ctx, Some(r.const_offsets), &r.offsets), Kind::Store { val: { let n = c.operand(rw, r.value); if Shaped::of(rw.ty_of(n), ctx).and_then(|s| s.shape).is_none() { r.value } else { n } }, cc: store_cc(r.l1_hint, r.l3_hint) })
    } else if let Some(r) = rw.ssa().op(o).get::<xegpu::PrefetchNdOp>() {
        (r.tensor_desc, mixed(ctx, Some(r.const_offsets), &r.offsets), Kind::Prefetch { cc: load_cc(r.l1_hint, r.l3_hint) })
    } else {
        return false;
    };
    let Some(td) = Tdesc::of(ctx, rw.ty_of(tdesc)) else { return false };
    if offsets.len() != td.dims.len() {
        return false;
    }
    let payload = c.operand(rw, tdesc);
    access(rw, o, payload, &td, &offsets, kind)
}

enum Kind {
    Load { res: Ty, packed: bool, transpose: bool, cc: xevm::LoadCacheControl },
    Store { val: ValueId, cc: xevm::StoreCacheControl },
    Prefetch { cc: xevm::LoadCacheControl },
}

fn create(c: &mut Conv, rw: &mut PassRewriter<'_, '_>, o: OpId, r: &xegpu::CreateNdDescOp) -> bool {
    let ctx = rw.ctx();
    let at = At::Before(o);
    let src_ty = rw.ty_of(r.source);
    let i32t = Ty::I32;
    let payload_ty = ctx.vector(&[8], i32t);
    let mut payload = rw.new_value(&arith::Constant { value: ctx.attr(AttrData::Builtin { name: ctx.sym("dense"), body: ctx.sym("<0>"), ty: Some(payload_ty) }), result: payload_ty, ..Default::default() }, at);
    let memref = Shaped::memref(src_ty, ctx);
    let mut base = c.operand(rw, r.source);
    if memref.is_none() && rw.ty_of(base) != Ty::I64 {
        base = rw.new_value(&arith::ExtUI { input: base, out: mlircontext::Ty::I64, ..Default::default() }, at);
    }
    let (sizes, strides) = match (&memref, r.const_shape.is_some() || !r.shape.is_empty()) {
        (Some(m), false) => {
            let Some(dims) = m.dims() else { return false };
            let Some((st, _)) = m.strides_and_offset(ctx) else { return false };
            (dims.into_iter().map(Ofr::C).collect::<Vec<_>>(), st.into_iter().map(Ofr::C).collect::<Vec<_>>())
        }
        _ => (mixed(ctx, r.const_shape, &r.shape), mixed(ctx, r.const_strides, &r.strides)),
    };
    let rank = sizes.len();
    let res = rw.ssa().op(o).results()[0];
    c.dead.push(o);
    if rank == 1 {
        c.map.insert(res, base);
        return true;
    }
    if rank < 2 || strides.len() < rank - 1 {
        return false;
    }
    let w = Conv::ofr(rw, &sizes[rank - 1], i32t, at);
    let h = Conv::ofr(rw, &sizes[rank - 2], i32t, at);
    let pitch = Conv::ofr(rw, &strides[rank - 2], i32t, at);
    let p64 = ctx.vector(&[4], Ty::I64);
    let mut as64 = rw.new_value(&vector::BitCastOp { source: payload, result: p64, ..Default::default() }, at);
    as64 = rw.new_value(&vector::InsertOp { value_to_store: base, dest: as64, static_position: ctx.dense_array(64, &[0]), result: p64, ..Default::default() }, at);
    payload = rw.new_value(&vector::BitCastOp { source: as64, result: payload_ty, ..Default::default() }, at);
    for (v, pos) in [(w, 2), (h, 3), (pitch, 4)] {
        payload = rw.new_value(&vector::InsertOp { value_to_store: v, dest: payload, static_position: ctx.dense_array(64, &[pos]), result: payload_ty, ..Default::default() }, at);
    }
    c.map.insert(res, payload);
    true
}

fn ptr_ty(ctx: &Context, td: &Tdesc) -> Ty {
    mlirformat::Cursor::fixed_type(ctx, if td.slm { "!llvm.ptr<3>" } else { "!llvm.ptr<1>" })
}

fn access(rw: &mut PassRewriter<'_, '_>, o: OpId, payload: ValueId, td: &Tdesc, offsets: &[Ofr], kind: Kind) -> bool {
    let ctx = rw.ctx();
    let at = At::Before(o);
    let rank = td.dims.len();
    let mut elem = td.elem;
    let mut ebits = bits(ctx, elem);
    let mut tile_w = td.dims[rank - 1];
    let mut wscale = 1;
    if ebits < 8 {
        if ebits != 4 || rank != 2 {
            return false;
        }
        let f = 8 / ebits;
        if let Kind::Load { packed: true, .. } = kind
            && td.dims[0] == DEPTH * 4
            && tile_w == EXEC * f
        {
            elem = Ty::I8;
            tile_w = EXEC;
            wscale = f;
        }
        if wscale == 1 {
            if tile_w != EXEC * f * 2 {
                return false;
            }
            elem = Ty::I16;
            tile_w = EXEC;
            wscale = f * 2;
        }
        ebits = bits(ctx, elem);
    } else if ebits % 8 != 0 {
        return false;
    }
    let ptr_t = ptr_ty(ctx, td);
    let i32t = Ty::I32;
    if rank >= 2 {
        let ebs = rw.int_const(ctx, 32, ebits / 8, at);
        let p64t = ctx.vector(&[4], Ty::I64);
        let as64 = rw.new_value(&vector::BitCastOp { source: payload, result: p64t, ..Default::default() }, at);
        let extract = |rw: &mut PassRewriter<'_, '_>, v: ValueId, pos: i64, t: Ty| { let result = t; rw.new_value(&vector::ExtractOp { source: v, static_position: ctx.dense_array(64, &[pos]), result, ..Default::default() }, at) };
        let base = extract(rw, as64, 0, Ty::I64);
        let w = extract(rw, payload, 2, i32t);
        let h = extract(rw, payload, 3, i32t);
        let pitch = extract(rw, payload, 4, i32t);
        let mut off_w = Conv::ofr(rw, &offsets[rank - 1], i32t, at);
        let off_h = Conv::ofr(rw, &offsets[rank - 2], i32t, at);
        let ptr = rw.new_value(&llvm::IntToPtrOp { arg: base, res: ptr_t, ..Default::default() }, at);
        let mut wb = rw.new_value(&arith::MulI { lhs: w, rhs: ebs, result: i32t, ..Default::default() }, at);
        let mut pb = rw.new_value(&arith::MulI { lhs: pitch, rhs: ebs, result: i32t, ..Default::default() }, at);
        if wscale > 1 {
            let l = rw.int_const(ctx, 32, i64::from(wscale.trailing_zeros()), at);
            let shr = |rw: &mut PassRewriter<'_, '_>, v: ValueId| rw.new_value(&arith::ShRSI { lhs: v, rhs: l, result: Ty::I32, ..Default::default() }, at);
            wb = shr(rw, wb);
            pb = shr(rw, pb);
            off_w = shr(rw, off_w);
        }
        let tile_h = td.dims[rank - 2];
        match kind {
            Kind::Store { val, cc } => {
                let mut src = val;
                let t = rw.ty_of(src);
                if Shaped::of(t, ctx).and_then(|s| s.shape).is_some_and(|s| s.len() > 1) {
                    src = rw.new_value(&vector::ShapeCastOp { source: src, result: ctx.vector(&[lanes(ctx, t)], ctx.elem(t)), ..Default::default() }, at);
                }
                let st = rw.ty_of(src);
                if Shaped::of(st, ctx).and_then(|s| s.shape).is_none() {
                    return false;
                }
                let nt = encode(ctx, st, ctx.int(ebits as u32));
                if nt != st {
                    src = rw.new_value(&vector::BitCastOp { source: src, result: nt, ..Default::default() }, at);
                }
                rw.create_at(&xevm::BlockStore2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: ctx.attr(AttrData::int(i128::from(ebits), Some(Ty::I32))), tile_width: ctx.attr(AttrData::int(i128::from(tile_w), Some(Ty::I32))), tile_height: ctx.attr(AttrData::int(i128::from(tile_h), Some(Ty::I32))), stored_val: src, cache_control: Some(cc), ..Default::default() }, at);
                rw.erase(o);
            }
            Kind::Prefetch { cc } => {
                rw.create_at(&xevm::BlockPrefetch2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: ctx.attr(AttrData::int(i128::from(ebits), Some(Ty::I32))), tile_width: ctx.attr(AttrData::int(i128::from(tile_w), Some(Ty::I32))), tile_height: ctx.attr(AttrData::int(i128::from(tile_h), Some(Ty::I32))), v_blocks: ctx.attr(AttrData::int(i128::from(td.array_len), Some(Ty::I32))), cache_control: Some(cc), ..Default::default() }, at);
                rw.erase(o);
            }
            Kind::Load { res, packed, transpose, cc } => {
                let mut vnni = packed;
                if ebits == 8 && tile_w == 16 && tile_h == 32 && !vnni && !transpose {
                    vnni = true;
                }
                if transpose && ebits < 32 {
                    let l = rw.int_const(ctx, 32, i64::from((32 / ebits as u32).trailing_zeros()), at);
                    off_w = rw.new_value(&arith::ShRSI { lhs: off_w, rhs: l, result: mlircontext::Ty::I32, ..Default::default() }, at);
                    tile_w = tile_w * ebits / 32;
                    ebits = 32;
                }
                let flat = ctx.vector(&[lanes(ctx, res)], ctx.elem(res));
                let loaded = encode(ctx, flat, if vnni { Ty::I32 } else { ctx.int(ebits as u32) });
                let v = rw.new_value(
                    &xevm::BlockLoad2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: ctx.attr(AttrData::int(i128::from(ebits), Some(Ty::I32))), tile_width: ctx.attr(AttrData::int(i128::from(tile_w), Some(Ty::I32))), tile_height: ctx.attr(AttrData::int(i128::from(tile_h), Some(Ty::I32))), v_blocks: ctx.attr(AttrData::int(i128::from(td.array_len), Some(Ty::I32))), transpose: ctx.attr(AttrData::Bool(transpose)), pack_register: ctx.attr(AttrData::Bool(vnni)), cache_control: Some(cc), res: loaded, ..Default::default() },
                    at,
                );
                let v = rw.new_value(&vector::BitCastOp { source: v, result: encode(ctx, loaded, ctx.elem(res)), ..Default::default() }, at);
                Conv::replace(rw, o, v);
            }
        }
        return true;
    }
    // 一维：基址加偏移字节数
    let i64t = Ty::I64;
    let off = Conv::ofr(rw, &offsets[0], i64t, at);
    let ebs_n = ebits / 8;
    let ebs = rw.int_const(ctx, 64, ebs_n, at);
    // createOrFold：常量相乘、乘 1、加 0 直接折掉
    let byte_off = match (rw.ssa().const_int(off).map(ApInt::signed), ebs_n) {
        (Some(k), n) => rw.int_const(ctx, 64, k as i64 * n, at),
        (None, 1) => off,
        _ => rw.new_value(&arith::MulI { lhs: off, rhs: ebs, result: i64t, ..Default::default() }, at),
    };
    let addr = if rw.ssa().const_int(byte_off).map(ApInt::signed) == Some(0) { payload } else { rw.new_value(&arith::AddI { lhs: payload, rhs: byte_off, result: i64t, ..Default::default() }, at) };
    let ptr = rw.new_value(&llvm::IntToPtrOp { arg: addr, res: ptr_t, ..Default::default() }, at);
    match kind {
        Kind::Store { val, cc } => {
            let mut src = val;
            let st = rw.ty_of(src);
            if Shaped::of(st, ctx).and_then(|s| s.shape).is_none() {
                return false;
            }
            let nt = encode(ctx, st, ctx.int(ebits as u32));
            if nt != st {
                src = rw.new_value(&vector::BitCastOp { source: src, result: nt, ..Default::default() }, at);
            }
            rw.create_at(&xevm::BlockStoreOp { ptr, val: src, cache_control: Some(cc), ..Default::default() }, at);
            rw.erase(o);
        }
        Kind::Load { res, cc, .. } => {
            let loaded = encode(ctx, res, ctx.int(ebits as u32));
            let mut v = rw.new_value(&xevm::BlockLoadOp { ptr, cache_control: Some(cc), res: loaded, ..Default::default() }, at);
            if loaded != res {
                v = rw.new_value(&vector::BitCastOp { source: v, result: res, ..Default::default() }, at);
            }
            Conv::replace(rw, o, v);
        }
        Kind::Prefetch { .. } => return false,
    }
    true
}
