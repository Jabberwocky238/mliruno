use alloc::vec;
use alloc::vec::Vec;
use mlirformat::ptr;

use mlirformat::llvm_types::LlvmType;
use mlirformat::{Attribute, Dim, MlirOpt, Parser, Shaped, ShapedKind, Type};

use crate::patterns;
use crate::{ConversionRewriter, LlvmOptions, MemrefLayout, OpId, TypeConverter, ValueId};
use crate::prelude::*;
use mlirformat::llvm;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

const GENERIC_SPACE: &str = "<#ptr.generic_space>";
const GENERIC_ADDRESS_SPACE: u32 = 0;

/// The GEP no-wrap flags of a `ptr.ptr_add` flag
fn gep_flags(f: Option<ptr::PtrAddFlags>) -> i64 {
    match f {
        None | Some(ptr::PtrAddFlags::None) => 0,
        Some(ptr::PtrAddFlags::Nusw) => 2,
        Some(ptr::PtrAddFlags::Nuw) => 4,
        Some(ptr::PtrAddFlags::Inbounds) => 3,
    }
}

const GEP_DYNAMIC: i64 = i32::MIN as i64;

const ALLOCATED: i64 = 0;
const ALIGNED: i64 = 1;
const OFFSET: i64 = 2;
const SIZES: i64 = 3;
const STRIDES: i64 = 4;

pub struct PtrToLlvm;

impl PtrToLlvm {
    fn metadata_memref(t: &Type<'_>, opt: &MlirOpt) -> Option<Shaped<'static>> {
        let Type::Extended(e) = t else { return None };
        if e.name != "ptr.ptr_metadata" {
            return None;
        }
        let inner = e.inner()?;
        match Parser::new(inner, opt).ty().ok()?.owned() {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(*s),
            _ => None,
        }
    }

    pub fn metadata_type<'a>(o: LlvmOptions, s: &Shaped<'a>) -> Option<Type<'a>> {
        let space = o.address_space(s)?;
        let (strides, offset) = s.strides_and_offset()?;
        let idx = o.index();
        let mut fields: Vec<Type<'a>> = vec![LlvmType::Ptr(space).into()];
        if offset == Dim::DYNAMIC {
            fields.push(idx.clone());
        }
        fields.extend(s.shape.as_ref()?.iter().filter(|d| **d == mlirformat::Dim::Dynamic).map(|_| idx.clone()));
        fields.extend(strides.iter().filter(|s| **s == Dim::DYNAMIC).map(|_| idx.clone()));
        Some(LlvmType::literal(fields))
    }

    pub fn convert<'a>(tc: &mut TypeConverter<'a>, o: LlvmOptions, opt: &'a MlirOpt) {
        tc.conversion(move |t| {
            let Type::Extended(e) = t else { return None };
            match &*e.name {
                "ptr.ptr" => Some((e.body.as_deref() == Some(GENERIC_SPACE)).then(|| vec![LlvmType::Ptr(GENERIC_ADDRESS_SPACE).into()])),
                "ptr.ptr_metadata" => Some(Self::metadata_memref(t, opt).and_then(|s| Self::metadata_type(o, &s)).map(|t| vec![t])),
                _ => None,
            }
        });
    }

    fn memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef && s.shape.is_some() => Some(s),
            _ => None,
        }
    }

    fn gep<'a>(cr: &mut Cr<'_, 'a, '_>, elem: Type<'a>, base: ValueId, dynamic: Option<ValueId>, constant: i64, flags: i64) -> ValueId {
        let mut operands = vec![base];
        operands.extend(dynamic);
        let raw = if dynamic.is_some() { GEP_DYNAMIC } else { constant };
        let raw = Attribute::DenseArray { ty: Type::int(32), values: vec![alloc::format!("{raw}").into()].into() };
        let ty = cr.rw.body[base].ty.clone();
        { let o_: &[ValueId] = &operands; cr.emit(llvm::GEPOp { base: o_[0], dynamic_indices: o_[1..].to_vec(), raw_constant_indices: raw, elem_type: Attribute::Type(elem), no_wrap_flags: Some(Attribute::i32(flags)), base_ty: cr.ty(o_[0]), dynamic_indices_ty: cr.rw.body.types(&o_[1..]), res: ty, ..Default::default() }) }
    }
}

#[patterns(converter, options = LlvmOptions)]
impl PtrToLlvm {
    #[convert(ptr::FromPtrOp)]
    fn from_ptr<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: ptr::FromPtrOp<'a>) -> bool {
        let rt = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(m) = Self::memref(&rt).cloned() else { return false };
        let Some(&md) = operands.get(1).and_then(|g| g.first()) else { return false };
        let Some(desc_ty) = cr.converted(&rt) else { return false };
        let Some((strides, offset)) = m.strides_and_offset() else { return false };
        let shape = m.dims().unwrap_or_default();
        let idx = o.index();
        cr.rw.set_before(op);
        let mut desc = cr.emit(llvm::PoisonOp { res: desc_ty, ..Default::default() });
        let allocated = cr.extract(md, &[0]);
        desc = cr.insert_value(desc, allocated, &[ALLOCATED]);
        desc = cr.insert_value(desc, operands[0][0], &[ALIGNED]);
        let mut field = 1;
        let mut take = |cr: &mut Cr<'_, '_, '_>, dynamic: bool, value: i64| {
            if dynamic {
                let v = cr.extract(md, &[field]);
                field += 1;
                v
            } else {
                cr.index_const(&idx, value)
            }
        };
        let off = take(cr, offset == Dim::DYNAMIC, offset);
        desc = cr.insert_value(desc, off, &[OFFSET]);
        for (i, d) in shape.iter().enumerate() {
            let v = take(cr, *d == Dim::DYNAMIC, *d);
            desc = cr.insert_value(desc, v, &[SIZES, i as i64]);
        }
        for (i, s) in strides.iter().enumerate() {
            let v = take(cr, *s == Dim::DYNAMIC, *s);
            desc = cr.insert_value(desc, v, &[STRIDES, i as i64]);
        }
        cr.replace(op, vec![vec![desc]]);
        true
    }

    #[convert(ptr::GetMetadataOp)]
    fn get_metadata<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], o: LlvmOptions, _: ptr::GetMetadataOp<'a>) -> bool {
        let src = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        let Some(m) = Self::memref(&src).cloned() else { return false };
        let Some(md_ty) = Self::metadata_type(o, &m) else { return false };
        let Some((strides, offset)) = m.strides_and_offset() else { return false };
        let shape = m.dims().unwrap_or_default();
        let desc = operands[0][0];
        cr.rw.set_before(op);
        let mut s = cr.emit(llvm::UndefOp { res: md_ty, ..Default::default() });
        let allocated = cr.extract(desc, &[ALLOCATED]);
        s = cr.insert_value(s, allocated, &[0]);
        let mut field = 1;
        let mut put = |cr: &mut Cr<'_, '_, '_>, s: ValueId, pos: &[i64]| {
            let v = cr.extract(desc, pos);
            let r = cr.insert_value(s, v, &[field]);
            field += 1;
            r
        };
        if offset == Dim::DYNAMIC {
            s = put(cr, s, &[OFFSET]);
        }
        for (i, d) in shape.iter().enumerate().filter(|(_, d)| **d == Dim::DYNAMIC) {
            let _ = d;
            s = put(cr, s, &[SIZES, i as i64]);
        }
        for (i, _) in strides.iter().enumerate().filter(|(_, s)| **s == Dim::DYNAMIC) {
            s = put(cr, s, &[STRIDES, i as i64]);
        }
        cr.replace(op, vec![vec![s]]);
        true
    }

    #[convert(ptr::PtrAddOp)]
    fn ptr_add<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, add: ptr::PtrAddOp<'a>) -> bool {
        let (base, offset) = (operands[0][0], operands[1][0]);
        if !matches!(LlvmType::try_from(&cr.rw.body[base].ty), Ok(LlvmType::Ptr(_))) {
            return false;
        }
        let flags = gep_flags(add.flags);
        cr.rw.set_before(op);
        let r = Self::gep(cr, Type::int(8), base, Some(offset), 0, flags);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(ptr::ToPtrOp)]
    fn to_ptr<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, operands: &[Vec<ValueId>], _: LlvmOptions, _: ptr::ToPtrOp<'a>) -> bool {
        let src = cr.rw.body[cr.rw.body[op].operands()[0]].ty.clone();
        if Self::memref(&src).is_none() {
            return false;
        }
        cr.rw.set_before(op);
        let r = cr.extract(operands[0][0], &[ALIGNED]);
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(ptr::TypeOffsetOp)]
    fn type_offset<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, offset: ptr::TypeOffsetOp<'a>) -> bool {
        let Attribute::Type(t) = &offset.element_type else { return false };
        let Some(elem) = cr.converted(t) else { return false };
        let rt = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(rt) = cr.converted(&rt) else { return false };
        cr.rw.set_before(op);
        let zero = cr.emit(llvm::ZeroOp { res: LlvmType::ptr(), ..Default::default() });
        let p = Self::gep(cr, elem, zero, None, 1, 0);
        let r = cr.emit(llvm::PtrToIntOp { arg: p, arg_ty: cr.ty(p), res: rt, ..Default::default() });
        cr.replace(op, vec![vec![r]]);
        true
    }

    #[convert(ptr::ConstantOp)]
    fn constant<'a>(cr: &mut Cr<'_, '_, '_>, op: OpId, _: &[Vec<ValueId>], _: LlvmOptions, constant: ptr::ConstantOp<'a>) -> bool {
        let rt = cr.rw.body[cr.rw.body[op].results[0]].ty.clone();
        let Some(rt) = cr.converted(&rt) else { return false };
        let Attribute::Extended { ext, .. } = &constant.value else { return false };
        cr.rw.set_before(op);
        let r = match &*ext.name {
            "ptr.null" => cr.emit(llvm::ZeroOp { res: rt, ..Default::default() }),
            "ptr.address" => {
                const ADDRESS_BITS: u32 = 64;
                let Some(n) = ext.inner().and_then(|b| b.trim().parse::<i64>().ok()) else { return false };
                let ty = Type::int(ADDRESS_BITS);
                let c = cr.llvm_constant(Attribute::of_int(n.into(), ty.clone()), ty);
                cr.emit(llvm::IntToPtrOp { arg: c, arg_ty: cr.ty(c), res: rt, ..Default::default() })
            }
            _ => return false,
        };
        cr.replace(op, vec![vec![r]]);
        true
    }
}
