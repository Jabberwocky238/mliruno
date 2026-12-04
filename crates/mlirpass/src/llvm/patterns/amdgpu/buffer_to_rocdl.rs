use alloc::vec;
use crate::{LlvmAttrs, LlvmTarget};
use alloc::vec::Vec;
use mlirformat::amdgpu;

use mlirformat::{Attribute, Dim, Shaped, ShapedKind, Type};

use super::AmdgpuOperands;
use crate::patterns;
use alloc::boxed::Box;
use mlirformat::Op;
use crate::{AmdChipset, AmdgpuRocdlOptions, Body, ConversionRewriter, MemrefLayout, MemrefToLlvm, OpId, ValueId};
use mlirformat::llvm_types::LlvmType;
use crate::prelude::*;
use mlirformat::{llvm, rocdl};

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GFX942: AmdChipset = AmdChipset::new(9, 4, 2);

const GFX1250: AmdChipset = AmdChipset::new(12, 5, 0);

const MAX_VECTOR_BITS: u32 = 128;

/// A raw buffer intrinsic made from its operands (the data, the compared value, then `rsrc`,
/// `offset`, `soffset`) and its result type, if it has one
type MakeBuffer = for<'a> fn(&Body<'a>, &[ValueId], Option<Type<'a>>) -> Box<dyn Op<'a> + 'a>;

/// How an amdgpu raw buffer op lowers: its intrinsic, and whether it is the float add (which
/// keeps bf16 and f16 vectors as they are)
struct RawBuffer {
    make: MakeBuffer,
    fadd: bool,
}

fn aux<'a>() -> Option<Attribute<'a>> {
    Some(Attribute::i32(0))
}

const LOAD: RawBuffer = RawBuffer {
    make: |b, v, res| Box::new(rocdl::RawPtrBufferLoadOp { rsrc: v[0], rsrc_ty: b[v[0]].ty.clone(), offset: v[1], offset_ty: b[v[1]].ty.clone(), soffset: v[2], soffset_ty: b[v[2]].ty.clone(), aux: aux(), res: res.unwrap_or_default(), ..Default::default() }),
    fadd: false,
};
const STORE: RawBuffer = RawBuffer {
    make: |b, v, _| Box::new(rocdl::RawPtrBufferStoreOp { vdata: v[0], vdata_ty: b[v[0]].ty.clone(), rsrc: v[1], rsrc_ty: b[v[1]].ty.clone(), offset: v[2], offset_ty: b[v[2]].ty.clone(), soffset: v[3], soffset_ty: b[v[3]].ty.clone(), aux: aux(), ..Default::default() }),
    fadd: false,
};

/// An atomic of the data operand: `$op`
macro_rules! buffer_atomic {
    ($op:ident, $fadd:literal) => {
        RawBuffer {
            make: |b, v, res| Box::new(rocdl::$op { vdata: v[0], rsrc: v[1], rsrc_ty: b[v[1]].ty.clone(), offset: v[2], offset_ty: b[v[2]].ty.clone(), soffset: v[3], soffset_ty: b[v[3]].ty.clone(), aux: aux(), res: res.unwrap_or_default(), ..Default::default() }),
            fadd: $fadd,
        }
    };
}

const ATOMIC_FADD: RawBuffer = buffer_atomic!(RawPtrBufferAtomicFaddOp, true);
const ATOMIC_FMAX: RawBuffer = buffer_atomic!(RawPtrBufferAtomicFmaxOp, false);
const ATOMIC_SMAX: RawBuffer = buffer_atomic!(RawPtrBufferAtomicSmaxOp, false);
const ATOMIC_UMIN: RawBuffer = buffer_atomic!(RawPtrBufferAtomicUminOp, false);
const ATOMIC_CMPSWAP: RawBuffer = RawBuffer {
    make: |b, v, res| Box::new(rocdl::RawPtrBufferAtomicCmpSwap { src: v[0], cmp: v[1], rsrc: v[2], rsrc_ty: b[v[2]].ty.clone(), offset: v[3], offset_ty: b[v[3]].ty.clone(), soffset: v[4], soffset_ty: b[v[4]].ty.clone(), aux: aux(), res: res.unwrap_or_default(), ..Default::default() }),
    fadd: false,
};

pub struct AmdgpuBufferToRocdl;

#[patterns(converter, options = AmdgpuRocdlOptions)]
impl AmdgpuBufferToRocdl {
    fn constant<'a>(cr: &mut Cr<'_, 'a, '_>, v: i64, w: u32) -> ValueId {
        cr.llvm_constant(Attribute::of_int(v.into(), Type::int(w)), Type::int(w))
    }

    /// `to` of `a` and `b`, of `a`'s type, with no overflow flags
    fn arith<'a>(cr: &mut Cr<'_, 'a, '_>, to: LlvmTarget<'a>, a: ValueId, b: ValueId) -> ValueId {
        let ty = cr.rw.body[a].ty.clone();
        let op = to.make(&cr.rw.body, &[a, b], ty, &LlvmAttrs { overflow: Some(Attribute::i32(0)), ..LlvmAttrs::default() });
        cr.emit_box(op)
    }

    fn unsigned_to<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, w: u32) -> ValueId {
        match cr.rw.body[v].ty.int_width() {
            Some((have, _)) if have == w => v,
            Some((have, _)) if have > w => cr.emit(llvm::TruncOp { arg: v, overflow_flags: Some(Attribute::i32(0)), arg_ty: cr.ty(v), res: Type::int(w), ..Default::default() }),
            _ => cr.emit(llvm::ZExtOp { arg: v, arg_ty: cr.ty(v), res: Type::int(w), ..Default::default() }),
        }
    }

    fn memref<'a>(cr: &Cr<'_, 'a, '_>, v: ValueId) -> Option<Shaped<'a>> {
        match &cr.rw.body[v].ty {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(*s.clone()),
            _ => None,
        }
    }

    fn byte_width(t: &Type<'_>) -> Option<i64> {
        match t {
            Type::Index => Some(8),
            t => t.bit_width().map(|w| i64::from(w.div_ceil(8))),
        }
    }

    fn num_records(cr: &mut Cr<'_, '_, '_>, s: &Shaped<'_>, desc: ValueId, strides: &[i64], bytes: i64, chipset: AmdChipset, bounds: bool) -> ValueId {
        if chipset >= GFX1250 && !bounds {
            return Self::constant(cr, (1 << 45) - 1, 64);
        }
        let shape = s.dims().unwrap_or_default();
        if shape.iter().chain(strides).all(|d| *d != Dim::DYNAMIC) {
            let size = shape.iter().zip(strides).map(|(n, st)| n * st).fold(i64::from(shape.is_empty()), i64::max);
            return Self::constant(cr, size * bytes, 64);
        }
        let mut max: Option<ValueId> = None;
        for i in 0..shape.len() as i64 {
            let size = cr.extract(desc, &[3, i]);
            let stride = cr.extract(desc, &[4, i]);
            let dim = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), size, stride);
            max = Some(match max {
                Some(m) => cr.emit(llvm::UMaxOp { a: m, b: dim, res: Type::int(64), ..Default::default() }),
                None => dim,
            });
        }
        let max = match max {
            Some(m) => Self::unsigned_to(cr, m, 64),
            None => Self::constant(cr, 0, 64),
        };
        let bytes = Self::constant(cr, bytes, 64);
        Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), max, bytes)
    }

    fn rsrc(cr: &mut Cr<'_, '_, '_>, base: ValueId, records: ValueId, bounds: bool, chipset: AmdChipset, swizzle: Option<ValueId>, space: u32) -> ValueId {
        let stride = match swizzle {
            Some(sw) if chipset.major == 9 && chipset >= GFX942 => {
                let z = cr.emit(llvm::ZExtOp { arg: sw, arg_ty: cr.ty(sw), res: Type::int(16), ..Default::default() });
                let bit = Self::constant(cr, 1 << 14, 16);
                cr.emit(llvm::OrOp { lhs: z, rhs: bit, is_disjoint: true, res: Type::int(16), ..Default::default() })
            }
            _ => Self::constant(cr, 0, 16),
        };
        let mut flags: i64 = 0;
        if chipset < GFX1250 {
            flags |= (7 << 12) | (4 << 15);
            if chipset.major >= 10 {
                flags |= (1 << 24) | ((if bounds { 3 } else { 2 }) << 28);
            }
        }
        let flags = Self::constant(cr, flags, 32);
        cr.emit(rocdl::MakeBufferRsrcOp { base, stride, num_records: records, flags, base_ty: cr.ty(base), stride_ty: cr.ty(stride), num_records_ty: Type::int(64), flags_ty: Type::int(32), res: LlvmType::Ptr(space).into(), ..Default::default() })
    }

    fn bounds_check(bounds_check: Option<&Attribute<'_>>) -> bool {
        !matches!(bounds_check, Some(Attribute::Bool(false)))
    }

    #[convert(amdgpu::FatRawBufferCastOp)]
    fn fat_raw_buffer_cast<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, cast: amdgpu::FatRawBufferCastOp<'a>) -> bool {
        let body = &cr.rw.body;
        let (src, res) = (body[op].operands()[0], body[body[op].results[0]].ty.clone());
        let Some(s) = Self::memref(cr, src) else { return false };
        let (Some(bytes), Some((strides, _))) = (Self::byte_width(&s.elem), s.strides_and_offset()) else { return false };
        let Some(res_ty) = cr.converted(&res) else { return false };
        let reset = cast.reset_offset;
        let bounds = Self::bounds_check(cast.bounds_check.as_ref());
        let seg = AmdgpuOperands::new(cr, op, operands);
        let (Some(desc), valid, swizzle) = (seg.one(0), seg.one(1), seg.one(2)) else { return false };
        cr.rw.set_before(op);
        let records = match valid {
            Some(v) => v,
            None => Self::num_records(cr, &s, desc, &strides, bytes, o.chipset, bounds),
        };
        let (base, offset) = if reset {
            let Some(base) = MemrefToLlvm::buffer_ptr(cr, o.llvm, &s, desc) else { return false };
            (base, MemrefToLlvm::const_index(cr, o.llvm, 0))
        } else {
            (cr.extract(desc, &[1]), cr.extract(desc, &[2]))
        };
        let ranked = !strides.is_empty();
        let arrays = ranked.then(|| (cr.extract(desc, &[3]), cr.extract(desc, &[4])));
        let fat = Self::rsrc(cr, base, records, bounds, o.chipset, swizzle, 7);
        let mut r = cr.poison(res_ty);
        r = cr.insert_value(r, fat, &[0]);
        r = cr.insert_value(r, fat, &[1]);
        r = cr.insert_value(r, offset, &[2]);
        if let Some((sizes, strides)) = arrays {
            r = cr.insert_value(r, sizes, &[3]);
            r = cr.insert_value(r, strides, &[4]);
        }
        cr.replace(op, vec![vec![r]]);
        true
    }

    fn linear_index(cr: &mut Cr<'_, '_, '_>, desc: ValueId, indices: &[ValueId], strides: &[i64]) -> ValueId {
        let mut index: Option<ValueId> = None;
        for (i, (&idx, &st)) in indices.iter().zip(strides).enumerate() {
            let mut inc = idx;
            if st != 1 {
                let stride = if st == Dim::DYNAMIC {
                    let s = cr.extract(desc, &[4, i as i64]);
                    Self::unsigned_to(cr, s, 32)
                } else {
                    Self::constant(cr, st, 32)
                };
                inc = Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), inc, stride);
            }
            index = Some(match index {
                Some(acc) => Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), acc, inc),
                None => inc,
            });
        }
        index.unwrap_or_else(|| Self::constant(cr, 0, 32))
    }

    fn buffer_type<'a>(cr: &Cr<'_, 'a, '_>, wanted: &Type<'a>, llvm: &Type<'a>, cmpswap: bool, packed_fadd: bool) -> Option<Type<'a>> {
        let mut t = llvm.clone();
        if cmpswap && let Type::Float(_) = wanted {
            t = Type::int(wanted.bit_width()?);
        }
        if let Type::Shaped(v) = wanted && v.kind == ShapedKind::Vector {
            let n = wanted.element_count()? as u32;
            let bits = v.elem.bit_width()?;
            let total = bits * n;
            if total > MAX_VECTOR_BITS {
                return None;
            }
            let packed = packed_fadd && n == 2;
            if !packed && bits < 32 {
                t = if total > 32 {
                    if total % 32 != 0 {
                        return None;
                    }
                    cr.converted(&Type::vector(&[i64::from(total / 32)], &[false], Type::int(32)))?
                } else {
                    Type::int(total)
                };
            }
        }
        if let Type::Shaped(v) = &t && v.kind == ShapedKind::Vector && t.element_count() == Some(1) {
            t = (*v.elem).clone();
        }
        Some(t)
    }

    #[convert(amdgpu::RawBufferLoadOp)]
    fn raw_buffer_load<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferLoadOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &LOAD, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferStoreOp)]
    fn raw_buffer_store<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferStoreOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &STORE, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferAtomicFaddOp)]
    fn raw_buffer_atomic_fadd<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferAtomicFaddOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &ATOMIC_FADD, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferAtomicFmaxOp)]
    fn raw_buffer_atomic_fmax<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferAtomicFmaxOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &ATOMIC_FMAX, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferAtomicSmaxOp)]
    fn raw_buffer_atomic_smax<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferAtomicSmaxOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &ATOMIC_SMAX, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferAtomicUminOp)]
    fn raw_buffer_atomic_umin<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferAtomicUminOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &ATOMIC_UMIN, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    #[convert(amdgpu::RawBufferAtomicCmpswapOp)]
    fn raw_buffer_atomic_cmpswap<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, x: amdgpu::RawBufferAtomicCmpswapOp<'a>) -> bool {
        let index_offset = x.index_offset.as_ref().and_then(AmdgpuOperands::int_of);
        Self::raw_buffer(cr, op, operands, o, &ATOMIC_CMPSWAP, Self::bounds_check(x.bounds_check.as_ref()), index_offset)
    }

    /// Lowers the raw buffer op `op` with `how`, checking bounds or not, its indices offset by `index_offset`
    fn raw_buffer(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: AmdgpuRocdlOptions, how: &RawBuffer, bounds: bool, index_offset: Option<i64>) -> bool {
        if o.chipset.major < 9 {
            return false;
        }
        let seg = AmdgpuOperands::new(cr, op, operands);
        let data = seg.groups.len().saturating_sub(3);
        let (store, cmp) = (seg.one(0).filter(|_| data >= 1), seg.one(1).filter(|_| data >= 2));
        let (Some(desc), indices, sgpr) = (seg.one(data), seg.group(data + 1).collect::<Vec<_>>(), seg.one(data + 2)) else { return false };
        let body = &cr.rw.body;
        let mem = body[op].operands()[data];
        let wanted = match data {
            0 => body[body[op].results[0]].ty.clone(),
            _ => body[body[op].operands()[0]].ty.clone(),
        };
        let Some(s) = Self::memref(cr, mem) else { return false };
        let (Some(bytes), Some((strides, _))) = (Self::byte_width(&s.elem), s.strides_and_offset()) else { return false };
        let Some(llvm) = cr.converted(&wanted) else { return false };
        let Some(buf) = Self::buffer_type(cr, &wanted, &llvm, cmp.is_some(), how.fadd) else { return false };
        cr.rw.set_before(op);
        let width = Self::constant(cr, bytes, 32);
        let mut args = Vec::new();
        for v in [store, cmp].into_iter().flatten() {
            args.push(if buf != llvm { cr.emit(llvm::BitcastOp { arg: v, arg_ty: cr.ty(v), res: buf.clone(), ..Default::default() }) } else { v });
        }
        let Some(ptr) = MemrefToLlvm::buffer_ptr(cr, o.llvm, &s, desc) else { return false };
        let records = Self::num_records(cr, &s, desc, &strides, bytes, o.chipset, bounds);
        let rsrc = Self::rsrc(cr, ptr, records, bounds, o.chipset, None, 8);
        args.push(rsrc);
        let mut voffset = Self::linear_index(cr, desc, &indices, &strides);
        if let Some(extra) = index_offset.filter(|i| *i > 0) {
            let c = Self::constant(cr, extra, 32);
            voffset = Self::arith(cr, crate::map_target!(mlirformat::llvm::AddOp), voffset, c);
        }
        args.push(Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), voffset, width));
        let sgpr = sgpr.unwrap_or_else(|| Self::constant(cr, 0, 32));
        args.push(Self::arith(cr, crate::map_target!(mlirformat::llvm::MulOp), sgpr, width));
        let res = (!cr.rw.body[op].results.is_empty()).then(|| buf.clone());
        let made = (how.make)(&cr.rw.body, &args, res);
        let lowered = cr.rw.emit_box(made);
        match cr.rw.body[lowered].results.first().copied() {
            Some(mut r) => {
                if buf != llvm {
                    r = cr.emit(llvm::BitcastOp { arg: r, arg_ty: cr.ty(r), res: llvm, ..Default::default() });
                }
                cr.replace(op, vec![vec![r]]);
            }
            None => cr.erase(op),
        }
        true
    }
}
