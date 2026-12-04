use mlirformat::interfaces::view_like_interface::OffsetSizeAndStrideOpInterface;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlirformat::memref;

use crate::patterns;
use mlirformat::spirv_types::SpirvType;
use mlirformat::{Attribute, Shaped, ShapedKind, Type};

use crate::SpirvTypes;
use crate::{ConversionRewriter, MemrefLayout, OpId, ValueId};
use crate::prelude::*;
use mlirformat::spirv;

type Cr<'r, 'a, 'p> = ConversionRewriter<'r, 'a, 'p>;

/// What a `spirv.Load` or `spirv.Store` is to say of its access
struct Req<'a> {
    access: Option<Attribute<'a>>,
    align: Option<Attribute<'a>>,
}

/// The atomic read-modify-write ops memref atomics become
#[derive(Clone, Copy)]
enum Atomic {
    FAdd,
    IAdd,
    SMax,
    UMax,
    SMin,
    UMin,
    Or,
    And,
}

impl Atomic {
    #[allow(clippy::too_many_arguments, reason = "the op's operands, attributes and types")]
    fn op<'a>(self, ptr: ValueId, v: ValueId, scope: Attribute<'a>, semantics: Attribute<'a>, pt: Type<'a>, vt: Type<'a>, ty: Type<'a>) -> alloc::boxed::Box<dyn mlirformat::Op<'a> + 'a> {
        use alloc::boxed::Box;
        match self {
            Self::FAdd => Box::new(spirv::EXTAtomicFAddOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::IAdd => Box::new(spirv::AtomicIAddOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::SMax => Box::new(spirv::AtomicSMaxOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::UMax => Box::new(spirv::AtomicUMaxOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::SMin => Box::new(spirv::AtomicSMinOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::UMin => Box::new(spirv::AtomicUMinOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::Or => Box::new(spirv::AtomicOrOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
            Self::And => Box::new(spirv::AtomicAndOp { pointer: ptr, value: v, memory_scope: scope, semantics, pointer_ty: pt, value_ty: vt, result: ty, ..Default::default() }),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MemrefSpirvOptions {
    pub index64: bool,
    pub kernel: bool,
    pub bool_bits: u32,
}

impl MemrefSpirvOptions {
    fn index<'a>(self) -> Type<'a> {
        Type::int(if self.index64 { 64 } else { 32 })
    }
}

pub struct MemrefToSpirv;

/// Folding the integer arithmetic of memref-to-spirv's address computations.
pub trait MemrefSpirvBuild<'a> {
    /// The integer op `T` of `lhs` and `rhs`, or what it folds to
    fn spirv_fold_int(&mut self, lhs: ValueId, rhs: ValueId, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId;
    /// The op struct `T` of `operands` and result type `ty`, or what it folds to
    fn fold1(&mut self, operands: &[ValueId], ty: Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId;
}

impl<'a> MemrefSpirvBuild<'a> for ConversionRewriter<'_, 'a, '_> {
    fn spirv_fold_int(&mut self, lhs: ValueId, rhs: ValueId, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId {
        let ty = self.rw.body[lhs].ty.clone();
        self.fold1(&[lhs, rhs], ty, to)
    }

    fn fold1(&mut self, operands: &[ValueId], ty: Type<'a>, to: crate::convert::from_operands::MapTarget<'a>) -> ValueId {
        let op = to.make(&self.rw.body, operands, ty);
        self.rw.emit_boxed_or_fold(op)[0]
    }
}

impl MemrefToSpirv {
    fn memref<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
        match t {
            Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(s),
            _ => None,
        }
    }

    pub(crate) fn linearize<'a>(cr: &mut Cr<'_, 'a, '_>, indices: &[ValueId], strides: &[i64], offset: i64, ty: &Type<'a>) -> ValueId {
        let mut lin = cr.spirv_const(ty.clone(), Attribute::integer(i128::from(offset), ty.clone()));
        for (i, s) in indices.iter().zip(strides) {
            let stride = cr.spirv_const(ty.clone(), Attribute::integer(i128::from(*s), ty.clone()));
            let update = cr.spirv_fold_int(*i, stride, crate::map_target!(spirv::IMulOp));
            lin = cr.spirv_fold_int(update, lin, crate::map_target!(spirv::IAddOp));
        }
        lin
    }

    pub(crate) fn element_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, s: &Shaped<'a>, base: ValueId, indices: &[ValueId], o: MemrefSpirvOptions) -> Option<ValueId> {
        let (strides, offset) = s.strides_and_offset()?;
        if strides.contains(&mlirformat::Dim::DYNAMIC) || offset == mlirformat::Dim::DYNAMIC {
            return None;
        }
        let ity = o.index();
        let rank = s.shape.as_ref().map_or(0, Vec::len);
        let SpirvType::Ptr { pointee, storage } = SpirvType::try_from(&cr.rw.body[base].ty).ok()? else { return None };
        if o.kernel {
            let lin = if rank == 0 { cr.spirv_const(ity.clone(), Attribute::integer(0, ity.clone())) } else { Self::linearize(cr, indices, &strides, offset, &ity) };
            return match SpirvType::try_from(&*pointee) {
                Ok(SpirvType::Array { elem, .. }) => Some(cr.emit(spirv::AccessChainOp { base_ptr: base, indices: alloc::vec![lin], base_ptr_ty: cr.ty(base), indices_ty: alloc::vec![cr.ty(lin)], component_ptr: SpirvType::ptr((*elem).clone(), &storage), ..Default::default() })),
                _ => Some(cr.emit(spirv::PtrAccessChainOp { base_ptr: base, element: lin, base_ptr_ty: cr.ty(base), element_ty: cr.ty(lin), result: cr.rw.body[base].ty.clone(), ..Default::default() })),
            };
        }
        let zero = cr.spirv_const(ity.clone(), Attribute::integer(0, ity.clone()));
        let lin = if rank == 0 { zero } else { Self::linearize(cr, indices, &strides, offset, &ity) };
        let Ok(SpirvType::Struct { members: Some(ms), .. }) = SpirvType::try_from(&*pointee) else { return None };
        let elem = match SpirvType::try_from(&ms[0].ty) {
            Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => (*elem).clone(),
            _ => return None,
        };
        Some(cr.emit(spirv::AccessChainOp { base_ptr: base, indices: alloc::vec![zero, lin], base_ptr_ty: cr.ty(base), indices_ty: alloc::vec![cr.ty(zero), cr.ty(lin)], component_ptr: SpirvType::ptr(elem, &storage), ..Default::default() }))
    }

    /// The memory access and alignment a load or store through `ptr` for `op` needs
    fn requirements<'a>(cr: &Cr<'_, 'a, '_>, op: OpId, ptr: ValueId) -> Option<Req<'a>> {
        let nontemporal = cr.rw.body[op].has_flag("nontemporal");
        let preferred = cr.rw.body[op].get("alignment").and_then(|a| mlirformat::Const::try_from(&a).ok()).and_then(|c| c.as_int()).map_or(0, |i| i.bits() as u64);
        if preferred >= u64::from(u32::MAX) {
            return None;
        }
        let SpirvType::Ptr { pointee, storage } = SpirvType::try_from(&cr.rw.body[ptr].ty).ok()? else { return None };
        if preferred == 0 && storage != "PhysicalStorageBuffer" {
            return Some(Req { access: nontemporal.then(|| Cr::spirv_enum("memory_access", "Nontemporal")), align: None });
        }
        let size = match &*pointee {
            Type::Shaped(v) if v.kind == ShapedKind::Vector && crate::TargetEnv::is_scalar(&v.elem) => u64::from(v.elem.bit_width()? / 8) * u64::try_from(pointee.element_count()?).ok()?,
            t if crate::TargetEnv::is_scalar(t) => u64::from(t.bit_width()? / 8),
            _ => return None,
        };
        let access = if nontemporal { "Aligned|Nontemporal" } else { "Aligned" };
        let align = if preferred != 0 { preferred } else { size };
        Some(Req { access: Some(Cr::spirv_enum("memory_access", access)), align: Some(Attribute::of_int(align.into(), Type::int(32))) })
    }

    fn allocation_supported(cr: &Cr<'_, '_, '_>, op: OpId, t: &Type<'_>) -> bool {
        let Some(s) = Self::memref(t) else { return false };
        let want = if cr.rw.body[op].is::<memref::AllocaOp>() { "Function" } else { "Workgroup" };
        if SpirvTypes::storage_class(s).as_deref() != Some(want) || s.dims().is_none_or(|d| d.contains(&mlirformat::Dim::DYNAMIC)) {
            return false;
        }
        let elem = match &*s.elem {
            Type::Shaped(v) if v.kind == ShapedKind::Vector => (*v.elem).clone(),
            Type::Complex(c) => (**c).clone(),
            e => e.clone(),
        };
        matches!(elem, Type::Integer { .. } | Type::Float(_))
    }

    fn int_to_bool<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId) -> ValueId {
        let ty = cr.rw.body[v].ty.clone();
        if ty == Type::I1 {
            return v;
        }
        let zero = cr.spirv_const(ty.clone(), Attribute::integer(0, ty));
        cr.fold1(&[v, zero], Type::I1, crate::map_target!(spirv::INotEqualOp))
    }

    fn bool_to_int<'a>(cr: &mut Cr<'_, 'a, '_>, v: ValueId, ty: Type<'a>) -> ValueId {
        if cr.rw.body[v].ty == ty {
            return v;
        }
        let zero = cr.spirv_const(ty.clone(), Attribute::integer(0, ty.clone()));
        let one = cr.spirv_const(ty.clone(), Attribute::integer(1, ty.clone()));
        cr.fold1(&[v, one, zero], ty, crate::map_target!(spirv::SelectOp))
    }

    fn pointee_elem<'a>(ptr: &Type<'a>, kernel: bool) -> Option<Type<'a>> {
        let SpirvType::Ptr { pointee, .. } = SpirvType::try_from(ptr).ok()? else { return None };
        if kernel {
            return Some(match SpirvType::try_from(&*pointee) {
                Ok(SpirvType::Array { elem, .. }) => (*elem).owned(),
                _ => (*pointee).owned(),
            });
        }
        let Ok(SpirvType::Struct { members: Some(ms), .. }) = SpirvType::try_from(&*pointee) else { return None };
        match SpirvType::try_from(&ms[0].ty) {
            Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => Some((*elem).owned()),
            _ => None,
        }
    }
}

#[patterns(converter, options = MemrefSpirvOptions)]
impl MemrefToSpirv {
    #[convert(memref::AllocaOp)]
    fn alloca<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::AllocaOp<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let t = cr.rw.body[r].ty.clone();
        if !Self::allocation_supported(cr, op, &t) {
            return false;
        }
        let Some(ptr) = cr.converted(&t) else { return false };
        let v = cr.emit(spirv::VariableOp::new(alloc::vec![], Cr::spirv_enum("storage_class", "Function"), alloc::vec![], ptr));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(memref::AllocOp)]
    fn alloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::AllocOp<'a>) -> bool {
        let r = cr.rw.body[op].results[0];
        let t = cr.rw.body[r].ty.clone();
        if !Self::allocation_supported(cr, op, &t) {
            return false;
        }
        let Some(ptr) = cr.converted(&t) else { return false };
        let b = &cr.rw.body;
        let mut at = b.parent_op(op);
        while let Some(o) = at.filter(|o| !b.is_symbol_table(*o)) {
            at = b.parent_op(o);
        }
        let Some(table) = at else { return false };
        let block = b.top_block(table);
        let n = b.block_ops(block).iter().filter(|o| b[**o].is::<spirv::GlobalVariableOp>()).count();
        let name = format!("__workgroup_mem__{n}");
        let saved = cr.rw.ip;
        cr.rw.set_start(block);
        cr.rw.emit_or_fold(spirv::GlobalVariableOp::new(Attribute::Type(ptr.clone()), Attribute::str(&name), None, None, None, None, None, None));
        cr.rw.ip = saved;
        let v = cr.emit(spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![name.into()]), pointer: ptr, ..Default::default() });
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(memref::AtomicRMWOp)]
    fn atomic_rmw<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, rmw: memref::AtomicRMWOp<'a>) -> bool {
        use memref::AtomicRMWKind as K;
        let r = cr.rw.body[op].results[0];
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let m = cr.rw.body[op].operands()[1];
        let mt = cr.rw.body[m].ty.clone();
        let Some(s) = Self::memref(&mt).cloned() else { return false };
        let Some(scope) = Self::atomic_scope(&s) else { return false };
        let Some(ty) = cr.converted(&cr.rw.body[r].ty.clone()) else { return false };
        let Some(ptr) = Self::element_ptr(cr, &s, ops[1], &ops[2..], o) else { return false };
        let kind = rmw.kind;
        let src_bits = s.elem.bit_width().unwrap_or(32);
        let Some(dst) = cr.converted(&mt).and_then(|t| Self::pointee_elem(&t, o.kernel)) else { return false };
        let dst_bits = dst.bit_width().unwrap_or(32);
        let semantics = Self::acq_rel_semantics(&s);
        let atomic = |cr: &mut Cr<'_, 'a, '_>, a: Atomic, ptr: ValueId, v: ValueId, ty: Type<'a>| {
            let (pt, vt) = (cr.ty(ptr), cr.ty(v));
            a.op(ptr, v, Cr::spirv_enum("scope", scope), Cr::spirv_enum("memory_semantics", semantics), pt, vt, ty)
        };
        if src_bits == dst_bits {
            let a = match kind {
                K::Addf => Atomic::FAdd,
                K::Addi => Atomic::IAdd,
                K::Maxs => Atomic::SMax,
                K::Maxu => Atomic::UMax,
                K::Mins => Atomic::SMin,
                K::Minu => Atomic::UMin,
                K::Ori => Atomic::Or,
                K::Andi => Atomic::And,
                _ => return false,
            };
            let new = atomic(cr, a, ptr, ops[0], ty);
            cr.replace_box(op, new);
            return true;
        }
        let (ori, andi) = (kind == K::Ori, kind == K::Andi);
        if !(ori || andi) || o.kernel {
            return false;
        }
        let Some(chain) = cr.rw.body.def_op(ptr).filter(|d| cr.rw.body[*d].is::<spirv::AccessChainOp>()) else { return false };
        let last = *cr.rw.body[chain].operands().last().expect("indices");
        let offset = Self::bit_offset(cr, last, src_bits, dst_bits);
        let adjusted = Self::adjust_chain(cr, chain, src_bits, dst_bits);
        let elem_mask = Self::int_const(cr, &dst, (1i128 << src_bits) - 1);
        let value = Self::shift_value(cr, ops[0], offset, elem_mask, &dst);
        let result = if ori {
            let new = atomic(cr, Atomic::Or, adjusted, value, dst.clone());
            let new = cr.rw.emit_box(new);
            cr.rw.body[new].results[0]
        } else {
            let shifted = cr.fold1(&[elem_mask, offset], dst.clone(), crate::map_target!(spirv::ShiftLeftLogicalOp));
            let inverted = cr.fold1(&[shifted], dst.clone(), crate::map_target!(spirv::NotOp));
            let mask = cr.fold1(&[value, inverted], dst.clone(), crate::map_target!(spirv::BitwiseOrOp));
            let new = atomic(cr, Atomic::And, adjusted, mask, dst.clone());
            let new = cr.rw.emit_box(new);
            cr.rw.body[new].results[0]
        };
        let result = cr.fold1(&[result, offset], dst.clone(), crate::map_target!(spirv::ShiftRightLogicalOp));
        let mask = Self::int_const(cr, &dst, (1i128 << src_bits) - 1);
        let result = cr.fold1(&[result, mask], dst, crate::map_target!(spirv::BitwiseAndOp));
        cr.replace_values(op, &[result]);
        true
    }

    #[convert(memref::DeallocOp)]
    fn dealloc<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::DeallocOp<'a>) -> bool {
        let m = cr.rw.body[op].operands()[0];
        let t = cr.rw.body[m].ty.clone();
        if !Self::allocation_supported(cr, op, &t) {
            return false;
        }
        cr.erase(op);
        true
    }

    #[convert(memref::LoadOp)]
    fn load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, _: memref::LoadOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let m = cr.rw.body[op].operands()[0];
        let mt = cr.rw.body[m].ty.clone();
        let Some(s) = Self::memref(&mt).cloned() else { return false };
        if matches!(SpirvTypes::storage_class(&s).as_deref(), None | Some("Image")) {
            return false;
        }
        let int = matches!(*s.elem, Type::Integer { signedness: mlirformat::Signedness::Signless, .. });
        let Some(ptr) = Self::element_ptr(cr, &s, ops[0], &ops[1..], o) else { return false };
        if !int {
            let Some(req) = Self::requirements(cr, op, ptr) else { return false };
            let Ok(SpirvType::Ptr { pointee, .. }) = SpirvType::try_from(&cr.rw.body[ptr].ty) else { return false };
            let v = Self::load_ptr(cr, ptr, req, (*pointee).owned());
            cr.replace_values(op, &[v]);
            return true;
        }
        let bool_ = s.elem.bit_width() == Some(1);
        let src_bits = if bool_ { o.bool_bits } else { s.elem.bit_width().unwrap_or(32) };
        let Some(dst) = cr.converted(&mt).and_then(|t| Self::pointee_elem(&t, o.kernel)) else { return false };
        let dst_bits = dst.bit_width().unwrap_or(32);
        if src_bits == dst_bits {
            let Some(req) = Self::requirements(cr, op, ptr) else { return false };
            let mut v = Self::load_ptr(cr, ptr, req, dst);
            if bool_ {
                v = Self::int_to_bool(cr, v);
            }
            cr.replace_values(op, &[v]);
            return true;
        }
        if o.kernel {
            return false;
        }
        let Some(chain) = cr.rw.body.def_op(ptr).filter(|d| cr.rw.body[*d].is::<spirv::AccessChainOp>()) else { return false };
        let last = *cr.rw.body[chain].operands().last().expect("indices");
        let adjusted = Self::adjust_chain(cr, chain, src_bits, dst_bits);
        let Some(req) = Self::requirements(cr, op, adjusted) else { return false };
        let word = Self::load_ptr(cr, adjusted, req, dst.clone());
        let offset = Self::bit_offset(cr, last, src_bits, dst_bits);
        let mut r = cr.fold1(&[word, offset], dst.clone(), crate::map_target!(spirv::ShiftRightArithmeticOp));
        let mask = Self::int_const(cr, &dst, (1i128 << src_bits) - 1);
        r = cr.fold1(&[r, mask], dst.clone(), crate::map_target!(spirv::BitwiseAndOp));
        let shift = Self::int_const(cr, &dst, i128::from(dst_bits - src_bits));
        r = cr.fold1(&[r, shift], dst.clone(), crate::map_target!(spirv::ShiftLeftLogicalOp));
        r = cr.fold1(&[r, shift], dst, crate::map_target!(spirv::ShiftRightArithmeticOp));
        cr.replace_values(op, &[r]);
        cr.erase(chain);
        true
    }

    #[convert(memref::LoadOp)]
    fn image_load<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::LoadOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let m = cr.rw.body[op].operands()[0];
        let mt = cr.rw.body[m].ty.clone();
        let Some(s) = Self::memref(&mt).cloned() else { return false };
        if SpirvTypes::storage_class(&s).as_deref() != Some("Image") {
            return false;
        }
        let Some(req) = Self::requirements(cr, op, ops[0]) else { return false };
        let Some(rank) = s.shape.as_ref().map(Vec::len) else { return false };
        if !crate::TargetEnv::is_scalar(&s.elem) {
            return false;
        }
        let Some(SpirvType::Ptr { pointee, .. }) = cr.converted(&mt).and_then(|t| SpirvType::try_from(&t).ok()) else { return false };
        let Ok(SpirvType::SampledImage(image)) = SpirvType::try_from(&*pointee) else { return false };
        let sampled = Self::load_ptr(cr, ops[0], req, (*pointee).owned());
        let img = cr.emit(spirv::ImageOp { sampled_image: sampled, sampled_image_ty: cr.ty(sampled), result: (*image).owned(), ..Default::default() });
        let coords = match rank {
            1 => ops[1],
            _ => {
                let perm: Vec<usize> = match s.layout() {
                    None => (0..rank).collect(),
                    Some(Attribute::Builtin { name, body, .. }) if name == "affine_map" => {
                        let Some(map) = mlirformat::AffineMap::parse(body) else { return false };
                        let Some(perm) = map.results.iter().map(|e| match e { mlirformat::AffineExpr::Dim(d) => Some(*d as usize), _ => None }).collect::<Option<Vec<_>>>() else { return false };
                        if perm.len() != rank || map.dims as usize != rank {
                            return false;
                        }
                        perm
                    }
                    _ => return false,
                };
                let mut coords = vec![ops[1]; rank];
                for (pos, d) in perm.iter().enumerate() {
                    coords[pos] = ops[1 + d];
                }
                coords.reverse();
                let ity = cr.rw.body[ops[1]].ty.clone();
                { let o_: &[ValueId] = &coords; cr.emit(spirv::CompositeConstructOp { constituents: o_[0..].to_vec(), constituents_ty: cr.rw.body.types(&o_[0..]), result: Type::vector(&[rank as i64], &[], ity), ..Default::default() }) }
            }
        };
        let elem = (*s.elem).clone();
        let texel = cr.emit(spirv::ImageFetchOp { image: img, coordinate: coords, image_ty: cr.ty(img), coordinate_ty: cr.ty(coords), result: Type::vector(&[4], &[], elem.clone()), ..Default::default() });
        let v = cr.emit(spirv::CompositeExtractOp::new(texel, Attribute::int_array_of(32, &[0]), cr.ty(texel), elem));
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(memref::StoreOp)]
    fn store<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, _: memref::StoreOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let m = cr.rw.body[op].operands()[1];
        let mt = cr.rw.body[m].ty.clone();
        let Some(s) = Self::memref(&mt).cloned() else { return false };
        let int = matches!(*s.elem, Type::Integer { signedness: mlirformat::Signedness::Signless, .. });
        let Some(ptr) = Self::element_ptr(cr, &s, ops[1], &ops[2..], o) else { return false };
        if !int {
            let Some(req) = Self::requirements(cr, op, ptr) else { return false };
            Self::store_ptr(cr, op, ptr, ops[0], req);
            return true;
        }
        let bool_ = s.elem.bit_width() == Some(1);
        let src_bits = if bool_ { o.bool_bits } else { s.elem.bit_width().unwrap_or(32) };
        let Some(dst) = cr.converted(&mt).and_then(|t| Self::pointee_elem(&t, o.kernel)) else { return false };
        let dst_bits = dst.bit_width().unwrap_or(32);
        if src_bits == dst_bits {
            let Some(req) = Self::requirements(cr, op, ptr) else { return false };
            let value = if bool_ { Self::bool_to_int(cr, ops[0], dst) } else { ops[0] };
            Self::store_ptr(cr, op, ptr, value, req);
            return true;
        }
        if o.kernel {
            return false;
        }
        let Some(chain) = cr.rw.body.def_op(ptr).filter(|d| cr.rw.body[*d].is::<spirv::AccessChainOp>()) else { return false };
        let last = *cr.rw.body[chain].operands().last().expect("indices");
        let offset = Self::bit_offset(cr, last, src_bits, dst_bits);
        let mask = Self::int_const(cr, &dst, (1i128 << src_bits) - 1);
        let clear = cr.fold1(&[mask, offset], dst.clone(), crate::map_target!(spirv::ShiftLeftLogicalOp));
        let clear = cr.fold1(&[clear], dst.clone(), crate::map_target!(spirv::NotOp));
        let v = Self::shift_value(cr, ops[0], offset, mask, &dst);
        let adjusted = Self::adjust_chain(cr, chain, src_bits, dst_bits);
        let Some(scope) = Self::atomic_scope(&s) else { return false };
        let semantics = Self::acq_rel_semantics(&s);
        for (a, val) in [(Atomic::And, clear), (Atomic::Or, v)] {
            let (pt, vt) = (cr.ty(adjusted), cr.ty(val));
            cr.rw.emit_box(a.op(adjusted, val, Cr::spirv_enum("scope", scope), Cr::spirv_enum("memory_semantics", semantics), pt, vt, dst.clone()));
        }
        cr.erase(op);
        cr.erase(chain);
        true
    }

    #[convert(memref::MemorySpaceCastOp)]
    fn memory_space_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], o: MemrefSpirvOptions, _: memref::MemorySpaceCastOp<'a>) -> bool {
        if !o.kernel {
            return false;
        }
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let (src, r) = (cr.rw.body[op].operands()[0], cr.rw.body[op].results[0]);
        let (Some(st), Some(rt)) = (Self::memref(&cr.rw.body[src].ty).cloned(), Self::memref(&cr.rw.body[r].ty).cloned()) else { return false };
        let (Some(ssc), Some(rsc)) = (SpirvTypes::storage_class(&st), SpirvTypes::storage_class(&rt)) else { return false };
        let Some(result_ptr) = cr.converted(&Type::Shaped(alloc::boxed::Box::new(rt))) else { return false };
        let mut generic = result_ptr.clone();
        if ssc != "Generic" && rsc != "Generic" {
            let mut via = st.clone();
            via.extras.retain(|a| a.is_layout());
            via.extras.push(Cr::spirv_enum("storage_class", "Generic"));
            let Some(g) = cr.converted(&Type::Shaped(alloc::boxed::Box::new(via))) else { return false };
            generic = g;
        }
        let mut v = ops[0];
        if ssc != "Generic" {
            v = cr.emit(spirv::PtrCastToGenericOp { pointer: v, pointer_ty: cr.ty(v), result: generic, ..Default::default() });
        }
        if rsc != "Generic" {
            v = cr.emit(spirv::GenericCastToPtrOp { pointer: v, pointer_ty: cr.ty(v), result: result_ptr, ..Default::default() });
        }
        cr.replace_values(op, &[v]);
        true
    }

    #[convert(memref::ReinterpretCastOp)]
    fn reinterpret_cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::ReinterpretCastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let src = ops[0];
        let st = cr.rw.body[src].ty.clone();
        if !matches!(SpirvType::try_from(&st), Ok(SpirvType::Ptr { .. })) {
            return false;
        }
        let r = cr.rw.body[op].results[0];
        if cr.converted(&cr.rw.body[r].ty.clone()).as_ref() != Some(&st) {
            return false;
        }
        let Some(statics) = cr.rw.body[op].get("static_offsets").as_ref().and_then(Attribute::dense_values) else { return false };
        let Some(&first) = statics.first() else { return false };
        let offset = if first == mlirformat::Dim::DYNAMIC {
            let Some(slice) = cr.rw.body.iface::<dyn OffsetSizeAndStrideOpInterface<'static, crate::BodyCx>>(op) else { return false };
            let Some(&v) = ops.get(slice.get_offset_size_and_stride_start_operand_index(cr.rw.body, op) as usize) else { return false };
            Some(v)
        } else if first == 0 {
            None
        } else {
            let Some(ity) = cr.converted(&Type::Index) else { return false };
            Some(cr.spirv_const(ity.clone(), Attribute::integer(i128::from(first), ity)))
        };
        match offset {
            None => cr.replace_values(op, &[src]),
            Some(off) => {
                cr.replace_by(op, spirv::InBoundsPtrAccessChainOp { base_ptr: src, element: off, base_ptr_ty: cr.ty(src), element_ty: cr.ty(off), result: st, ..Default::default() });
            }
        }
        true
    }

    #[convert(memref::CastOp)]
    fn cast<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::CastOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let r = cr.rw.body[op].results[0];
        if cr.converted(&cr.rw.body[r].ty.clone()).as_ref() != Some(&cr.rw.body[ops[0]].ty) {
            return false;
        }
        cr.replace_values(op, &ops);
        true
    }

    #[convert(memref::ExtractAlignedPointerAsIndexOp)]
    fn extract_aligned_pointer<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, operands: &[Vec<ValueId>], _: MemrefSpirvOptions, _: memref::ExtractAlignedPointerAsIndexOp<'a>) -> bool {
        let Some(ops) = Cr::one_to_one(operands) else { return false };
        let Some(ity) = cr.converted(&Type::Index) else { return false };
        cr.replace_by(op, spirv::ConvertPtrToUOp { pointer: ops[0], pointer_ty: cr.ty(ops[0]), result: ity, ..Default::default() });
        true
    }
}

impl MemrefToSpirv {
    fn atomic_scope(s: &Shaped<'_>) -> Option<&'static str> {
        match SpirvTypes::storage_class(s).as_deref() {
            Some("StorageBuffer") => Some("Device"),
            Some("Workgroup") => Some("Workgroup"),
            _ => None,
        }
    }
    fn acq_rel_semantics(s: &Shaped<'_>) -> &'static str {
        match SpirvTypes::storage_class(s).as_deref() {
            Some("StorageBuffer" | "Uniform") => "AcquireRelease|UniformMemory",
            Some("Workgroup") => "AcquireRelease|WorkgroupMemory",
            Some("CrossWorkgroup") => "AcquireRelease|CrossWorkgroupMemory",
            Some("AtomicCounter") => "AcquireRelease|AtomicCounterMemory",
            Some("Image") => "AcquireRelease|ImageMemory",
            _ => "AcquireRelease",
        }
    }

    fn shift_value<'a>(cr: &mut Cr<'_, 'a, '_>, value: ValueId, offset: ValueId, mask: ValueId, dst: &Type<'a>) -> ValueId {
        let dst_bits = dst.bit_width().unwrap_or(32);
        let mut v = value;
        let vbits = cr.rw.body[v].ty.bit_width().unwrap_or(32);
        if vbits == 1 {
            v = Self::bool_to_int(cr, v, dst.clone());
        } else {
            if vbits < dst_bits {
                v = cr.emit(spirv::UConvertOp { operand: v, operand_ty: cr.ty(v), result: Type::int(dst_bits), ..Default::default() });
            }
            v = cr.fold1(&[v, mask], dst.clone(), crate::map_target!(spirv::BitwiseAndOp));
        }
        cr.fold1(&[v, offset], dst.clone(), crate::map_target!(spirv::ShiftLeftLogicalOp))
    }

    /// A `spirv.Load` through `ptr` of a `ty`, as `req` asks
    fn load_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, ptr: ValueId, req: Req<'a>, ty: Type<'a>) -> ValueId {
        let pt = cr.ty(ptr);
        cr.emit(spirv::LoadOp::new(ptr, req.access, req.align, pt, ty))
    }

    /// `op` replaced by a `spirv.Store` of `value` through `ptr`, as `req` asks
    fn store_ptr<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, ptr: ValueId, value: ValueId, req: Req<'a>) {
        let (pt, vt) = (cr.ty(ptr), cr.ty(value));
        cr.replace_by(op, spirv::StoreOp::new(ptr, value, req.access, req.align, pt, vt));
    }

    fn int_const<'a>(cr: &mut Cr<'_, 'a, '_>, ty: &Type<'a>, v: i128) -> ValueId {
        cr.spirv_const(ty.clone(), Attribute::integer(v, ty.clone()))
    }

    fn bit_offset<'a>(cr: &mut Cr<'_, 'a, '_>, index: ValueId, src: u32, dst: u32) -> ValueId {
        let ty = cr.rw.body[index].ty.clone();
        let per = Self::int_const(cr, &ty, i128::from(dst / src));
        let bits = Self::int_const(cr, &ty, i128::from(src));
        let m = cr.fold1(&[index, per], ty.clone(), crate::map_target!(spirv::UModOp));
        cr.fold1(&[m, bits], ty, crate::map_target!(spirv::IMulOp))
    }

    fn adjust_chain<'a>(cr: &mut Cr<'_, 'a, '_>, chain: OpId, src: u32, dst: u32) -> ValueId {
        let mut indices = cr.rw.body[chain].operands();
        let base = indices.remove(0);
        let last = *indices.last().expect("indices");
        let ty = cr.rw.body[last].ty.clone();
        let per = Self::int_const(cr, &ty, i128::from(dst / src));
        *indices.last_mut().expect("indices") = cr.fold1(&[last, per], ty, crate::map_target!(spirv::SDivOp));
        let t = cr.rw.body[cr.rw.body[chain].results[0]].ty.clone();
        let mut all = vec![base];
        all.extend(indices);
        { let o_: &[ValueId] = &all; cr.emit(spirv::AccessChainOp { base_ptr: o_[0], indices: o_[1..].to_vec(), base_ptr_ty: cr.ty(o_[0]), indices_ty: cr.rw.body.types(&o_[1..]), component_ptr: t, ..Default::default() }) }
    }
}
