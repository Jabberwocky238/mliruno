//! create_nd_tdesc 与 load_nd / store_nd / prefetch_nd（上游 `CreateNdDescToXeVMPattern`、
//! `LoadStorePrefetchNdToXeVMPattern`）

use mlircontext::ApInt;
use crate::consts::ConstQuery;
use crate::consts::IrBuild;
use alloc::vec::Vec;

use mlircontext::{Attribute, MemRefType, OpId, ShapedType, Type, ValueId};
use mlirformat::At;
use mlirformat::dialects::{arith, llvm, vector, xegpu, xevm};

use crate::passes::conversions::Build;
use super::{Conv, Ofr, Tdesc, bits, encode, lanes, load_cc, mixed, store_cc, vec_of};

/// 子组宽度（上游 `executionSize`）与脉动阵列深度（`systolicDepth`）
const EXEC: i64 = 16;
const DEPTH: i64 = 8;

/// 换掉了就返回 `true`
pub(super) fn lower(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId) -> bool {
    if let Some(r) = b.ssa.op(o).get::<xegpu::CreateNdDescOp>() {
        return create(c, b, o, &r);
    }
    let (tdesc, offsets, kind) = if let Some(r) = b.ssa.op(o).get::<xegpu::LoadNdOp>() {
        let tr = r.transpose.as_ref().and_then(Attribute::ints).is_some_and(|t| t.first() == Some(&1));
        (r.tensor_desc, mixed(Some(&r.const_offsets), &r.offsets), Kind::Load { res: b.ssa.interners().legacy_type(r.value).clone(), packed: r.packed, transpose: tr, cc: load_cc(&r.l1_hint, &r.l3_hint) })
    } else if let Some(r) = b.ssa.op(o).get::<xegpu::StoreNdOp>() {
        (r.tensor_desc, mixed(Some(&r.const_offsets), &r.offsets), Kind::Store { val: { let n = c.operand(b, r.value); if b.ty(n).shape().is_none() { r.value } else { n } }, cc: store_cc(&r.l1_hint, &r.l3_hint) })
    } else if let Some(r) = b.ssa.op(o).get::<xegpu::PrefetchNdOp>() {
        (r.tensor_desc, mixed(Some(&r.const_offsets), &r.offsets), Kind::Prefetch { cc: load_cc(&r.l1_hint, &r.l3_hint) })
    } else {
        return false;
    };
    let Some(td) = Tdesc::of(&b.ty(tdesc)) else { return false };
    if offsets.len() != td.dims.len() {
        return false;
    }
    let payload = c.operand(b, tdesc);
    access(b, o, payload, &td, &offsets, kind)
}

enum Kind {
    Load { res: Type<'static>, packed: bool, transpose: bool, cc: Attribute<'static> },
    Store { val: ValueId, cc: Attribute<'static> },
    Prefetch { cc: Attribute<'static> },
}

fn create(c: &mut Conv, b: &mut Build<'_, '_>, o: OpId, r: &xegpu::CreateNdDescOp) -> bool {
    let at = At::Before(o);
    let src_ty = b.ty(r.source);
    let i32t = Type::int(32);
    let payload_ty = vec_of(8, i32t.clone());
    let h_result = b.ssa.interners().legacy_ty(&payload_ty);
    let mut payload = b.value(&arith::Constant { value: Attribute::Builtin { name: "dense".into(), body: "<0>".into(), ty: Some(payload_ty.clone()) }, result: h_result, ..Default::default() }, at);
    let memref = MemRefType::try_from(&src_ty).ok();
    let mut base = c.operand(b, r.source);
    if memref.is_none() && b.ty(base) != Type::int(64) {
        base = b.value(&arith::ExtUI { input: base, out: mlircontext::Ty::I64, ..Default::default() }, at);
    }
    let (sizes, strides) = match (&memref, r.const_shape.is_some() || !r.shape.is_empty()) {
        (Some(m), false) => {
            let Some(dims) = m.dims() else { return false };
            let Some((st, _)) = m.strides_and_offset() else { return false };
            (dims.into_iter().map(Ofr::Const).collect::<Vec<_>>(), st.into_iter().map(Ofr::Const).collect::<Vec<_>>())
        }
        _ => (mixed(r.const_shape.as_ref(), &r.shape), mixed(r.const_strides.as_ref(), &r.strides)),
    };
    let rank = sizes.len();
    let res = b.ssa.op(o).result(0);
    c.dead.push(o);
    if rank == 1 {
        c.map.insert(res, base);
        return true;
    }
    if rank < 2 || strides.len() < rank - 1 {
        return false;
    }
    let w = Conv::ofr(b, &sizes[rank - 1], &i32t, at);
    let h = Conv::ofr(b, &sizes[rank - 2], &i32t, at);
    let pitch = Conv::ofr(b, &strides[rank - 2], &i32t, at);
    let p64 = vec_of(4, Type::int(64));
    let result_ty = b.ssa.interners().legacy_ty(&p64);
    let mut as64 = b.value(&vector::BitCastOp { source: payload, result: result_ty, ..Default::default() }, at);
    as64 = b.value(&vector::InsertOp { value_to_store: base, dest: as64, static_position: Attribute::dense_array(64, &[0]), result: b.ssa.interners().legacy_ty(&p64), ..Default::default() }, at);
    payload = b.value(&vector::BitCastOp { source: as64, result: b.ssa.interners().legacy_ty(&payload_ty), ..Default::default() }, at);
    for (v, pos) in [(w, 2), (h, 3), (pitch, 4)] {
        payload = b.value(&vector::InsertOp { value_to_store: v, dest: payload, static_position: Attribute::dense_array(64, &[pos]), result: b.ssa.interners().legacy_ty(&payload_ty), ..Default::default() }, at);
    }
    c.map.insert(res, payload);
    true
}

fn ptr_ty(td: &Tdesc) -> Type<'static> {
    mlirformat::Cursor::fixed_type(if td.slm { "!llvm.ptr<3>" } else { "!llvm.ptr<1>" })
}

fn access(b: &mut Build<'_, '_>, o: OpId, payload: ValueId, td: &Tdesc, offsets: &[Ofr], kind: Kind) -> bool {
    let at = At::Before(o);
    let rank = td.dims.len();
    let mut elem = td.elem.clone();
    let mut ebits = bits(&elem);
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
            elem = Type::int(8);
            tile_w = EXEC;
            wscale = f;
        }
        if wscale == 1 {
            if tile_w != EXEC * f * 2 {
                return false;
            }
            elem = Type::int(16);
            tile_w = EXEC;
            wscale = f * 2;
        }
        ebits = bits(&elem);
    } else if ebits % 8 != 0 {
        return false;
    }
    let ptr_t = ptr_ty(td);
    let i32t = Type::int(32);
    if rank >= 2 {
        let ebs = b.int_const(32, ebits / 8, at);
        let p64t = vec_of(4, Type::int(64));
        let result_ty = b.ssa.interners().legacy_ty(&p64t);
        let as64 = b.value(&vector::BitCastOp { source: payload, result: result_ty, ..Default::default() }, at);
        let extract = |b: &mut Build<'_, '_>, v: ValueId, pos: i64, t: Type<'static>| { let result = b.ssa.interners().legacy_ty(&t); b.value(&vector::ExtractOp { source: v, static_position: Attribute::dense_array(64, &[pos]), result, ..Default::default() }, at) };
        let base = extract(b, as64, 0, Type::int(64));
        let w = extract(b, payload, 2, i32t.clone());
        let h = extract(b, payload, 3, i32t.clone());
        let pitch = extract(b, payload, 4, i32t.clone());
        let mut off_w = Conv::ofr(b, &offsets[rank - 1], &i32t, at);
        let off_h = Conv::ofr(b, &offsets[rank - 2], &i32t, at);
        let h_res = b.ssa.interners().legacy_ty(&ptr_t);
        let ptr = b.value(&llvm::IntToPtrOp { arg: base, res: h_res, ..Default::default() }, at);
        let result_ty = b.ssa.interners().legacy_ty(&i32t);
        let mut wb = b.value(&arith::MulI { lhs: w, rhs: ebs, result: result_ty, ..Default::default() }, at);
        let result_ty = b.ssa.interners().legacy_ty(&i32t);
        let mut pb = b.value(&arith::MulI { lhs: pitch, rhs: ebs, result: result_ty, ..Default::default() }, at);
        if wscale > 1 {
            let l = b.int_const(32, i64::from(wscale.trailing_zeros()), at);
            let result_ty = mlircontext::Ty::I32;
            let shr = |b: &mut Build<'_, '_>, v: ValueId| b.value(&arith::ShRSI { lhs: v, rhs: l, result: result_ty, ..Default::default() }, at);
            wb = shr(b, wb);
            pb = shr(b, pb);
            off_w = shr(b, off_w);
        }
        let tile_h = td.dims[rank - 2];
        match kind {
            Kind::Store { val, cc } => {
                let mut src = val;
                let t = b.ty(src);
                if t.shape().is_some_and(|s| s.len() > 1) {
                    src = b.value(&vector::ShapeCastOp { source: src, result: b.ssa.interners().legacy_ty(&vec_of(lanes(&t), t.element_type().clone())), ..Default::default() }, at);
                }
                let st = b.ty(src);
                if st.shape().is_none() {
                    return false;
                }
                let nt = encode(&st, Type::int(ebits as u32));
                if nt != st {
                    src = b.value(&vector::BitCastOp { source: src, result: b.ssa.interners().legacy_ty(&nt), ..Default::default() }, at);
                }
                b.op(&xevm::BlockStore2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: Attribute::of_int(i128::from(ebits), Type::int(32)), tile_width: Attribute::of_int(i128::from(tile_w), Type::int(32)), tile_height: Attribute::of_int(i128::from(tile_h), Type::int(32)), stored_val: src, cache_control: Some(cc), ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            }
            Kind::Prefetch { cc } => {
                b.op(&xevm::BlockPrefetch2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: Attribute::of_int(i128::from(ebits), Type::int(32)), tile_width: Attribute::of_int(i128::from(tile_w), Type::int(32)), tile_height: Attribute::of_int(i128::from(tile_h), Type::int(32)), v_blocks: Attribute::of_int(i128::from(td.array_len), Type::int(32)), cache_control: Some(cc), ..Default::default() }, at);
                b.ssa.op_mut(o).erase();
            }
            Kind::Load { res, packed, transpose, cc } => {
                let mut vnni = packed;
                if ebits == 8 && tile_w == 16 && tile_h == 32 && !vnni && !transpose {
                    vnni = true;
                }
                if transpose && ebits < 32 {
                    let l = b.int_const(32, i64::from((32 / ebits as u32).trailing_zeros()), at);
                    off_w = b.value(&arith::ShRSI { lhs: off_w, rhs: l, result: mlircontext::Ty::I32, ..Default::default() }, at);
                    tile_w = tile_w * ebits / 32;
                    ebits = 32;
                }
                let flat = vec_of(lanes(&res), res.element_type().clone());
                let loaded = encode(&flat, if vnni { Type::int(32) } else { Type::int(ebits as u32) });
                let v = b.value(
                    &xevm::BlockLoad2dOp { ptr, base_width: wb, base_height: h, base_pitch: pb, x: off_w, y: off_h, elem_size_in_bits: Attribute::of_int(i128::from(ebits), Type::int(32)), tile_width: Attribute::of_int(i128::from(tile_w), Type::int(32)), tile_height: Attribute::of_int(i128::from(tile_h), Type::int(32)), v_blocks: Attribute::of_int(i128::from(td.array_len), Type::int(32)), transpose: Attribute::Bool(transpose), pack_register: Attribute::Bool(vnni), cache_control: Some(cc), res: b.ssa.interners().legacy_ty(&loaded), ..Default::default() },
                    at,
                );
                let v = b.value(&vector::BitCastOp { source: v, result: b.ssa.interners().legacy_ty(&encode(&loaded, res.element_type().clone())), ..Default::default() }, at);
                Conv::replace(b, o, v);
            }
        }
        return true;
    }
    // 一维：基址加偏移字节数
    let i64t = Type::int(64);
    let off = Conv::ofr(b, &offsets[0], &i64t, at);
    let ebs_n = ebits / 8;
    let h_result = b.ssa.interners().legacy_ty(&i64t);
    let ebs = b.value(&arith::Constant { value: Attribute::of_int(i128::from(ebs_n), Type::int(64)), result: h_result, ..Default::default() }, at);
    // createOrFold：常量相乘、乘 1、加 0 直接折掉
    let byte_off = match (b.ssa.const_int(off).map(ApInt::signed), ebs_n) {
        (Some(k), n) => b.value(&arith::Constant { value: Attribute::of_int(i128::from(k as i64 * n), Type::int(64)), result: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at),
        (None, 1) => off,
        _ => b.value(&arith::MulI { lhs: off, rhs: ebs, result: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at),
    };
    let result_ty = b.ssa.interners().legacy_ty(&i64t);
    let addr = if b.ssa.const_int(byte_off).map(ApInt::signed) == Some(0) { payload } else { b.value(&arith::AddI { lhs: payload, rhs: byte_off, result: result_ty, ..Default::default() }, at) };
    let h_res = b.ssa.interners().legacy_ty(&ptr_t);
    let ptr = b.value(&llvm::IntToPtrOp { arg: addr, res: h_res, ..Default::default() }, at);
    match kind {
        Kind::Store { val, cc } => {
            let mut src = val;
            let st = b.ty(src);
            if st.shape().is_none() {
                return false;
            }
            let nt = encode(&st, Type::int(ebits as u32));
            if nt != st {
                src = b.value(&vector::BitCastOp { source: src, result: b.ssa.interners().legacy_ty(&nt), ..Default::default() }, at);
            }
            b.op(&xevm::BlockStoreOp { ptr, val: src, cache_control: Some(cc), ..Default::default() }, at);
            b.ssa.op_mut(o).erase();
        }
        Kind::Load { res, cc, .. } => {
            let loaded = encode(&res, Type::int(ebits as u32));
            let mut v = b.value(&xevm::BlockLoadOp { ptr, cache_control: Some(cc), res: b.ssa.interners().legacy_ty(&loaded), ..Default::default() }, at);
            if loaded != res {
                v = b.value(&vector::BitCastOp { source: v, result: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at);
            }
            Conv::replace(b, o, v);
        }
        Kind::Prefetch { .. } => return false,
    }
    true
}
