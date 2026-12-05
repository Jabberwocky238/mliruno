//! `convert-memref-to-spirv` (upstream `MemRefToSPIRV.cpp` and `SPIRVConversion.cpp`'s
//! `getElementPtr`): memrefs as SPIR-V pointers of the SPIR-V type converter; loads and stores
//! through access chains of the linearized index (integers narrower than their storage through
//! shifts, masks and atomics), `Function` allocas as variables, `Workgroup` allocs as module
//! variables; atomic_rmw as SPIR-V atomics, `Image` loads as image fetches, the casts and
//! extract_aligned_pointer_as_index; options `bool-num-bits`, `use-64bit-index`

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Error, OpId, Shaped, ShapedKind, Signedness, Type, ValueId, SSA};
use mlirformat::spirv::{enum_text, enum_value, SpirvType};
use mlirformat::{builtin, memref, spirv};
use moremath::Executor;

use crate::dialects::{SpirvConfig, SpirvMemref, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, Pattern, Rewriter, Rewrites, Selection};
use crate::symbols::is_symbol_table;
use crate::MemrefLayout;

/// The ops the patterns look at or make
pub(crate) trait MemrefSpirvRegistry<'a>:
    mlirformat::Registry<'a> + Rewrites<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::AtomicRMWOp<'a>> + Contains<memref::MemorySpaceCastOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>>
    + Contains<spirv::ConstantOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::PtrAccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::AtomicAndOp<'a>> + Contains<spirv::AtomicOrOp<'a>> + Contains<spirv::NotOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::EXTAtomicFAddOp<'a>> + Contains<spirv::AtomicIAddOp<'a>> + Contains<spirv::AtomicSMaxOp<'a>> + Contains<spirv::AtomicUMaxOp<'a>> + Contains<spirv::AtomicSMinOp<'a>> + Contains<spirv::AtomicUMinOp<'a>> + Contains<spirv::PtrCastToGenericOp<'a>> + Contains<spirv::GenericCastToPtrOp<'a>> + Contains<spirv::InBoundsPtrAccessChainOp<'a>> + Contains<spirv::ConvertPtrToUOp<'a>> + Contains<spirv::ImageOp<'a>> + Contains<spirv::ImageFetchOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>>
{
}

impl<'a, O> MemrefSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Rewrites<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<memref::AllocOp<'a>> + Contains<memref::AllocaOp<'a>> + Contains<memref::DeallocOp<'a>> + Contains<memref::LoadOp<'a>> + Contains<memref::StoreOp<'a>> + Contains<memref::AtomicRMWOp<'a>> + Contains<memref::MemorySpaceCastOp<'a>> + Contains<memref::ReinterpretCastOp<'a>> + Contains<memref::CastOp<'a>> + Contains<memref::ExtractAlignedPointerAsIndexOp<'a>>
        + Contains<spirv::ConstantOp<'a>> + Contains<spirv::AccessChainOp<'a>> + Contains<spirv::PtrAccessChainOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::GlobalVariableOp<'a>> + Contains<spirv::AddressOfOp<'a>> + Contains<spirv::AtomicAndOp<'a>> + Contains<spirv::AtomicOrOp<'a>> + Contains<spirv::NotOp<'a>> + Contains<spirv::IAddOp<'a>> + Contains<spirv::IMulOp<'a>> + Contains<spirv::UModOp<'a>> + Contains<spirv::SDivOp<'a>> + Contains<spirv::BitwiseAndOp<'a>> + Contains<spirv::BitwiseOrOp<'a>> + Contains<spirv::ShiftLeftLogicalOp<'a>> + Contains<spirv::ShiftRightArithmeticOp<'a>> + Contains<spirv::ShiftRightLogicalOp<'a>> + Contains<spirv::SelectOp<'a>> + Contains<spirv::INotEqualOp<'a>> + Contains<spirv::UConvertOp<'a>> + Contains<spirv::EXTAtomicFAddOp<'a>> + Contains<spirv::AtomicIAddOp<'a>> + Contains<spirv::AtomicSMaxOp<'a>> + Contains<spirv::AtomicUMaxOp<'a>> + Contains<spirv::AtomicSMinOp<'a>> + Contains<spirv::AtomicUMinOp<'a>> + Contains<spirv::PtrCastToGenericOp<'a>> + Contains<spirv::GenericCastToPtrOp<'a>> + Contains<spirv::InBoundsPtrAccessChainOp<'a>> + Contains<spirv::ConvertPtrToUOp<'a>> + Contains<spirv::ImageOp<'a>> + Contains<spirv::ImageFetchOp<'a>> + Contains<spirv::CompositeConstructOp<'a>> + Contains<spirv::CompositeExtractOp<'a>>
{
}

/// The storage class of a memref (its `#spirv.storage_class<..>` memory space)
fn storage_class(s: &Shaped<'_>) -> Option<String> {
    SpirvTypes::storage_class(s)
}

fn memref_of<'t, 'a>(t: &'t Type<'a>) -> Option<&'t Shaped<'a>> {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::MemRef => Some(s),
        _ => None,
    }
}

/// A signless integer
fn signless(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { signedness: Signedness::Signless, .. })
}

/// The pointee and storage class of a SPIR-V pointer type
fn pointee<'a>(t: &Type<'a>) -> Option<(Type<'static>, String)> {
    match SpirvType::try_from(t) {
        Ok(SpirvType::Ptr { pointee, storage }) => Some(((*pointee).clone(), storage)),
        _ => None,
    }
}

/// The pointer an access chain of `n` indices into a pointer of type `base` gives
/// (upstream's `getElementPtrType`)
fn element_ptr_type<'a>(base: &Type<'a>, n: usize) -> Option<Type<'a>> {
    let (mut t, storage) = pointee(base)?;
    for _ in 0..n {
        t = match SpirvType::try_from(&t) {
            Ok(SpirvType::Struct { members: Some(ms), .. }) => ms.first()?.ty.clone(),
            Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => (*elem).clone(),
            Ok(SpirvType::Matrix { column, .. }) => (*column).clone(),
            _ => match &t {
                Type::Shaped(v) if v.kind == ShapedKind::Vector => (*v.elem).clone(),
                _ => return None,
            },
        };
    }
    Some(SpirvType::ptr(t, &storage))
}

/// upstream's `getElementTypeForStoragePointer`
fn storage_elem<'a>(pointee: &Type<'a>, kernel: bool) -> Option<Type<'a>> {
    let elem = |t: &Type<'a>| match SpirvType::try_from(t) {
        Ok(SpirvType::Array { elem, .. } | SpirvType::RuntimeArray { elem, .. }) => Some((*elem).clone()),
        _ => None,
    };
    if kernel {
        return Some(elem(pointee).unwrap_or_else(|| pointee.clone()));
    }
    let Ok(SpirvType::Struct { members: Some(ms), .. }) = SpirvType::try_from(pointee) else { return None };
    elem(&ms.first()?.ty)
}

/// What builds at the rewriter's insertion point
struct S<'w, 'r, 'a, O> {
    rw: &'w mut Rewriter<'r, 'a, O>,
}

impl<'a, O: MemrefSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn ty(&self, v: ValueId) -> Type<'a> {
        self.rw.ssa().value_type(v).clone()
    }

    /// `spirv.Constant` of integer `v` of `ty`, made (`fold`: as `createOrFold` does, no
    /// differently for a constant) at the insertion point
    fn int(&mut self, ty: &Type<'a>, v: i128) -> ValueId {
        let value = Attribute::integer(v, ty.clone());
        self.rw.put(spirv::ConstantOp { value }, spirv::ConstantOp::state(spirv::ConstantOpParts { constant: ty.clone() }, Vec::new(), None))
    }

    fn iadd(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn imul(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::IMulOp::default(), spirv::IMulOp::state(spirv::IMulOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn umod(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::UModOp::default(), spirv::UModOp::state(spirv::UModOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn sdiv(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::SDivOp::default(), spirv::SDivOp::state(spirv::SDivOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn and(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::BitwiseAndOp::default(), spirv::BitwiseAndOp::state(spirv::BitwiseAndOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn or(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let result = self.ty(operand1);
        self.rw.put_or_fold(spirv::BitwiseOrOp::default(), spirv::BitwiseOrOp::state(spirv::BitwiseOrOpParts { operand1, operand2, result }, Vec::new(), None))
    }

    fn not(&mut self, operand: ValueId) -> ValueId {
        let result = self.ty(operand);
        self.rw.put_or_fold(spirv::NotOp::default(), spirv::NotOp::state(spirv::NotOpParts { operand, result }, Vec::new(), None))
    }

    fn shl(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let (result, operand2_ty) = (self.ty(operand1), self.ty(operand2));
        self.rw.put_or_fold(spirv::ShiftLeftLogicalOp::default(), spirv::ShiftLeftLogicalOp::state(spirv::ShiftLeftLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
    }

    fn sra(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let (result, operand2_ty) = (self.ty(operand1), self.ty(operand2));
        self.rw.put_or_fold(spirv::ShiftRightArithmeticOp::default(), spirv::ShiftRightArithmeticOp::state(spirv::ShiftRightArithmeticOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
    }

    fn select(&mut self, condition: ValueId, true_value: ValueId, false_value: ValueId) -> ValueId {
        let (condition_ty, result) = (self.ty(condition), self.ty(true_value));
        self.rw.put_or_fold(spirv::SelectOp::default(), spirv::SelectOp::state(spirv::SelectOpParts { condition, true_value, false_value, condition_ty, result }, Vec::new(), None))
    }

    fn access_chain(&mut self, base_ptr: ValueId, indices: Vec<ValueId>) -> Option<ValueId> {
        let base_ptr_ty = self.ty(base_ptr);
        let component_ptr = element_ptr_type(&base_ptr_ty, indices.len())?;
        let indices_ty = indices.iter().map(|v| self.ty(*v)).collect();
        Some(self.rw.put(spirv::AccessChainOp::default(), spirv::AccessChainOp::state(spirv::AccessChainOpParts { base_ptr, indices, base_ptr_ty, indices_ty, component_ptr }, Vec::new(), None)))
    }

    /// upstream's `linearizeIndex`
    fn linearize(&mut self, indices: &[ValueId], strides: &[i64], offset: i64, ty: &Type<'a>) -> ValueId {
        let mut lin = self.int(ty, i128::from(offset));
        for (i, s) in indices.iter().zip(strides) {
            let stride = self.int(ty, i128::from(*s));
            let update = self.imul(*i, stride);
            lin = self.iadd(update, lin);
        }
        lin
    }

    /// upstream's `getElementPtr`: an access chain to the element of `base` (of memref type
    /// `mt`) at `indices`
    fn element_ptr(&mut self, tc: &SpirvTypes, mt: &Shaped<'a>, base: ValueId, indices: &[ValueId]) -> Option<ValueId> {
        let (strides, offset) = mt.strides_and_offset()?;
        if offset == mlircontext::Dim::DYNAMIC || strides.contains(&mlircontext::Dim::DYNAMIC) {
            return None;
        }
        let index = tc.index();
        let rank0 = mt.shape.as_ref().is_some_and(|d| d.is_empty());
        if tc.env.allows_cap("Kernel") {
            let lin = if rank0 { self.int(&index, 0) } else { self.linearize(indices, &strides, offset, &index) };
            let base_ty = self.ty(base);
            let (p, _) = pointee(&base_ty)?;
            if matches!(SpirvType::try_from(&p), Ok(SpirvType::Array { .. })) {
                return self.access_chain(base, vec![lin]);
            }
            let element_ty = self.ty(lin);
            let parts = spirv::PtrAccessChainOpParts { base_ptr: base, element: lin, indices: Vec::new(), base_ptr_ty: base_ty.clone(), element_ty, indices_ty: Vec::new(), result: base_ty };
            return Some(self.rw.put(spirv::PtrAccessChainOp::default(), spirv::PtrAccessChainOp::state(parts, Vec::new(), None)));
        }
        let zero = self.int(&index, 0);
        let lin = if rank0 { zero } else { self.linearize(indices, &strides, offset, &index) };
        self.access_chain(base, vec![zero, lin])
    }

    /// upstream's `getOffsetForBitwidth`
    fn bit_offset(&mut self, idx: ValueId, source_bits: i64, target_bits: i64) -> ValueId {
        let t = self.ty(idx);
        let n = self.int(&t, i128::from(target_bits / source_bits));
        let bits = self.int(&t, i128::from(source_bits));
        let m = self.umod(idx, n);
        self.imul(m, bits)
    }

    /// upstream's `adjustAccessChainForBitwidth`: `chain`'s last index divided down to the
    /// storage element's
    fn adjust_chain(&mut self, tc: &SpirvTypes, chain: OpId, source_bits: i64, target_bits: i64) -> Option<ValueId> {
        let ops: Vec<ValueId> = self.rw.ssa().operands(chain).to_vec();
        let (&base, indices) = ops.split_first()?;
        let last = *indices.last()?;
        let t = self.ty(last);
        let n = self.int(&t, i128::from(target_bits / source_bits));
        let mut indices = indices.to_vec();
        let q = self.sdiv(last, n);
        *indices.last_mut()? = q;
        let component = self.ty(self.rw.ssa().result(chain, 0));
        let (p, storage) = pointee(&component)?;
        let ptr = SpirvType::ptr(tc.convert(&p)?, &storage);
        let base_ptr_ty = self.ty(base);
        let indices_ty = indices.iter().map(|v| self.ty(*v)).collect();
        Some(self.rw.put(spirv::AccessChainOp::default(), spirv::AccessChainOp::state(spirv::AccessChainOpParts { base_ptr: base, indices, base_ptr_ty, indices_ty, component_ptr: ptr }, Vec::new(), None)))
    }

    /// upstream's `castBoolToIntN`
    fn bool_to_int(&mut self, v: ValueId, dst: &Type<'a>) -> ValueId {
        if matches!(dst, Type::Integer { width: 1, .. }) {
            return v;
        }
        let (zero, one) = (self.int(dst, 0), self.int(dst, 1));
        self.select(v, one, zero)
    }

    /// upstream's `shiftValue`
    fn shift_value(&mut self, value: ValueId, offset: ValueId, mask: ValueId) -> ValueId {
        let dst = self.ty(mask);
        let target = dst.bit_width().unwrap_or(32);
        let bits = self.ty(value).bit_width().unwrap_or(32);
        let v = if bits == 1 {
            self.bool_to_int(value, &dst)
        } else {
            let v = if bits < target {
                let operand_ty = self.ty(value);
                self.rw.put(spirv::UConvertOp::default(), spirv::UConvertOp::state(spirv::UConvertOpParts { operand: value, operand_ty, result: Type::int(target) }, Vec::new(), None))
            } else {
                value
            };
            self.and(v, mask)
        };
        self.shl(v, offset)
    }

    fn load(&mut self, ptr: ValueId, req: (Option<Attribute<'a>>, Option<Attribute<'a>>), value: Type<'a>) -> ValueId {
        let ptr_ty = self.ty(ptr);
        let op = spirv::LoadOp { memory_access: req.0, alignment: req.1 };
        self.rw.put(op, spirv::LoadOp::state(spirv::LoadOpParts { ptr, ptr_ty, value }, Vec::new(), None))
    }

    fn atomic(&mut self, or: bool, pointer: ValueId, scope: &str, semantics: &str, value: ValueId) -> ValueId {
        let (pointer_ty, value_ty) = (self.ty(pointer), self.ty(value));
        let result = value_ty.clone();
        let memory_scope = Attribute::dialect("spirv.scope", &format!("<{scope}>"));
        let semantics = Attribute::dialect("spirv.memory_semantics", &format!("<{semantics}>"));
        if or {
            self.rw.put(spirv::AtomicOrOp { memory_scope, semantics }, spirv::AtomicOrOp::state(spirv::AtomicOrOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None))
        } else {
            self.rw.put(spirv::AtomicAndOp { memory_scope, semantics }, spirv::AtomicAndOp::state(spirv::AtomicAndOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None))
        }
    }
}

/// upstream's `getElementPtr`, for the other conversions (vector's loads and stores)
pub(super) fn element_ptr_with<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, mt: &Shaped<'a>, base: ValueId, indices: &[ValueId]) -> Option<ValueId> {
    S { rw }.element_ptr(tc, mt, base, indices)
}

/// upstream's `calculateMemoryRequirements`: the memory access and alignment of an access
/// through `ptr` (`None`: none it can tell)
fn memory_requirements<'a>(ptr_ty: &Type<'a>, nontemporal: bool, preferred: u64) -> Option<(Option<Attribute<'a>>, Option<Attribute<'a>>)> {
    if preferred >= u64::from(u32::MAX) {
        return None;
    }
    let (p, storage) = pointee(ptr_ty)?;
    let access = |names: &str| Attribute::dialect("spirv.memory_access", &format!("<{names}>"));
    if preferred == 0 && storage != "PhysicalStorageBuffer" {
        return Some((nontemporal.then(|| access("Nontemporal")), None));
    }
    let bytes = |t: &Type<'_>| match t {
        Type::Integer { .. } | Type::Float(_) => t.bit_width().map(|w| u64::from(w) / 8),
        _ => None,
    };
    let size = match &p {
        Type::Shaped(v) if v.kind == ShapedKind::Vector => bytes(&v.elem).zip(p.element_count()).map(|(b, n)| b * n as u64),
        t => bytes(t),
    }?;
    let mut bits = enum_value("MemoryAccess", "Aligned")?;
    if nontemporal {
        bits |= enum_value("MemoryAccess", "Nontemporal")?;
    }
    let align = if preferred != 0 { preferred } else { size };
    Some((Some(access(&enum_text("MemoryAccess", bits)?)), Some(Attribute::integer(i128::from(align), Type::int(32)))))
}

/// upstream's `getAtomicOpScope`
fn atomic_scope(storage: &str) -> Option<&'static str> {
    match storage {
        "StorageBuffer" => Some("Device"),
        "Workgroup" => Some("Workgroup"),
        _ => None,
    }
}

/// upstream's `getAtomicAcqRelMemorySemantics`
fn acq_rel(storage: &str) -> Option<String> {
    let sem = match storage {
        "StorageBuffer" | "Uniform" => Some("UniformMemory"),
        "Workgroup" => Some("WorkgroupMemory"),
        "CrossWorkgroup" => Some("CrossWorkgroupMemory"),
        "AtomicCounter" => Some("AtomicCounterMemory"),
        "Image" => Some("ImageMemory"),
        _ => None,
    };
    let mut bits = enum_value("MemorySemantics", "AcquireRelease")?;
    if let Some(s) = sem {
        bits |= enum_value("MemorySemantics", s)?;
    }
    enum_text("MemorySemantics", bits)
}

/// upstream's `isAllocationSupported`: `Workgroup` for alloc / dealloc, `Function` for alloca; a
/// static shape of integers or floats (or vectors, complexes of them)
fn allocation_supported(s: &Shaped<'_>, storage: &str) -> bool {
    if storage_class(s).as_deref() != Some(storage) {
        return false;
    }
    if s.dims().is_none_or(|d| d.contains(&mlircontext::Dim::DYNAMIC)) {
        return false;
    }
    let mut e = (*s.elem).clone();
    if let Type::Shaped(v) = &e
        && v.kind == ShapedKind::Vector
    {
        e = (*v.elem).clone();
    }
    if let Type::Complex(c) = &e {
        e = (**c).clone();
    }
    matches!(e, Type::Integer { .. } | Type::Float(_))
}

/// The nontemporal flag and alignment of a memref.load / store
fn access_props<'a, O: MemrefSpirvRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> (bool, u64) {
    let (nt, al) = if let Some(l) = ssa.get::<memref::LoadOp<'a>>(op) {
        (l.nontemporal.clone(), l.alignment.clone())
    } else if let Some(s) = ssa.get::<memref::StoreOp<'a>>(op) {
        (s.nontemporal.clone(), s.alignment.clone())
    } else {
        (None, None)
    };
    let nontemporal = matches!(nt, Some(Attribute::Bool(true) | Attribute::Unit));
    let align = al.and_then(|a| a.int().ok()).map_or(0, |v| v as u64);
    (nontemporal, align)
}

/// Each of `vs` as the type `tc` makes of it
fn converted<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(*v))?;
            Some(rw.materialize(*v, to))
        })
        .collect()
}

fn alloca<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let t = rw.ssa().value_type(rw.ssa().result(op, 0)).clone();
    let Some(s) = memref_of(&t) else { return false };
    if !allocation_supported(s, "Function") {
        return false;
    }
    let Some(pointer) = tc.convert(&t) else { return false };
    let var = spirv::VariableOp { storage_class: Attribute::dialect("spirv.storage_class", "<Function>") };
    let v = rw.put(var, spirv::VariableOp::state(spirv::VariableOpParts { initializer: Vec::new(), initializer_ty: Vec::new(), pointer }, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

fn alloc<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let t = rw.ssa().value_type(rw.ssa().result(op, 0)).clone();
    let Some(s) = memref_of(&t) else { return false };
    if !allocation_supported(s, "Workgroup") {
        return false;
    }
    let Some(pointer) = tc.convert(&t) else { return false };
    // the nearest symbol table above the op
    let ssa = rw.ssa();
    let mut at = ssa.parent_op(op);
    while let Some(o) = at {
        if is_symbol_table(ssa, o) {
            break;
        }
        at = ssa.parent_op(o);
    }
    let Some(table) = at else { return false };
    let Some(&region) = ssa.regions(table).first() else { return false };
    let Some(&entry) = ssa.blocks(region).first() else { return false };
    let n = ssa.block_ops(entry).filter(|o| ssa.is::<spirv::GlobalVariableOp<'a>>(*o)).count();
    let name = format!("__workgroup_mem__{n}");
    rw.set_start(entry);
    let var = spirv::GlobalVariableOp { type_: Attribute::Type(pointer.clone()), sym_name: Attribute::str(&name), ..Default::default() };
    rw.create(var, spirv::GlobalVariableOp::state(spirv::GlobalVariableOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
    rw.set_before(op);
    let addr = spirv::AddressOfOp { variable: Attribute::SymbolRef(vec![name.into()]) };
    let v = rw.put(addr, spirv::AddressOfOp::state(spirv::AddressOfOpParts { pointer }, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

fn dealloc<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let t = rw.ssa().value_type(rw.ssa().operand(op, 0)).clone();
    let Some(s) = memref_of(&t) else { return false };
    if !allocation_supported(s, "Workgroup") {
        return false;
    }
    rw.erase_op(op);
    true
}

/// memref.load / memref.store (`value`: the stored one) of a non-image memref
fn access<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId, store: bool) -> bool {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let mref = if store { operands[1] } else { operands[0] };
    let mt = ssa.value_type(mref).clone();
    let Some(s) = memref_of(&mt).cloned() else { return false };
    let Some(storage) = storage_class(&s) else { return false };
    if storage == "Image" {
        return false;
    }
    let (nontemporal, align) = access_props(ssa, op);
    let kernel = tc.env.allows_cap("Kernel");
    let int = signless(&s.elem);
    let Some(ptr_ty) = tc.convert(&mt) else { return false };
    let Some(ops) = converted(rw, tc, &operands) else { return false };
    let (base, idx) = if store { (ops[1], ops[2..].to_vec()) } else { (ops[0], ops[1..].to_vec()) };
    let mut b = S { rw };
    let Some(chain) = b.element_ptr(tc, &s, base, &idx) else { return false };
    let chain_ty = b.ty(chain);
    if !int {
        let Some(req) = memory_requirements(&chain_ty, nontemporal, align) else { return false };
        if store {
            let (ptr_ty, value_ty) = (chain_ty, b.ty(ops[0]));
            let st = spirv::StoreOp { memory_access: req.0, alignment: req.1 };
            b.rw.replace_with(op, st, spirv::StoreOp::state(spirv::StoreOpParts { ptr: chain, value: ops[0], ptr_ty, value_ty }, Vec::new(), None));
        } else {
            let Some((p, _)) = pointee(&chain_ty) else { return false };
            let l = b.load(chain, req, p);
            b.rw.replace_converted(op, &[l]);
        }
        return true;
    }
    let mut src_bits = i64::from(s.elem.bit_width().unwrap_or(0));
    let boolean = src_bits == 1;
    if boolean {
        src_bits = i64::from(tc.opts.bool_bits);
    }
    let Some((p, _)) = pointee(&ptr_ty) else { return false };
    let Some(dst) = storage_elem(&p, kernel) else { return false };
    let dst_bits = i64::from(dst.bit_width().unwrap_or(0));
    if src_bits == dst_bits {
        let Some(req) = memory_requirements(&chain_ty, nontemporal, align) else { return false };
        if store {
            let v = if boolean { b.bool_to_int(ops[0], &dst) } else { ops[0] };
            let (ptr_ty, value_ty) = (chain_ty, b.ty(v));
            let st = spirv::StoreOp { memory_access: req.0, alignment: req.1 };
            b.rw.replace_with(op, st, spirv::StoreOp::state(spirv::StoreOpParts { ptr: chain, value: v, ptr_ty, value_ty }, Vec::new(), None));
        } else {
            let Some((p, _)) = pointee(&chain_ty) else { return false };
            let mut l = b.load(chain, req, p);
            if boolean {
                let t = b.ty(l);
                if !matches!(t, Type::Integer { width: 1, .. }) {
                    let zero = b.int(&t, 0);
                    let operand1_ty = t.clone();
                    l = b.rw.put_or_fold(spirv::INotEqualOp::default(), spirv::INotEqualOp::state(spirv::INotEqualOpParts { operand1: l, operand2: zero, operand1_ty, result: Type::I1 }, Vec::new(), None));
                }
            }
            b.rw.replace_converted(op, &[l]);
        }
        return true;
    }
    // narrower than its storage: through the containing element
    if kernel || dst_bits == 0 || src_bits == 0 {
        return false;
    }
    let Some(chain_op) = b.rw.ssa().defining_op(chain).filter(|d| b.rw.ssa().is::<spirv::AccessChainOp<'a>>(*d)) else { return false };
    let Some(&last) = b.rw.ssa().operands(chain_op).last() else { return false };
    if store {
        let offset = b.bit_offset(last, src_bits, dst_bits);
        let mask = b.int(&dst, (1i128 << src_bits) - 1);
        let clear = b.shl(mask, offset);
        let clear = b.not(clear);
        let v = b.shift_value(ops[0], offset, mask);
        let Some(adjusted) = b.adjust_chain(tc, chain_op, src_bits, dst_bits) else { return false };
        let (Some(scope), Some(sem)) = (atomic_scope(&storage), acq_rel(&storage)) else { return false };
        b.atomic(false, adjusted, scope, &sem, clear);
        b.atomic(true, adjusted, scope, &sem, v);
        b.rw.erase_op(op);
    } else {
        let Some(adjusted) = b.adjust_chain(tc, chain_op, src_bits, dst_bits) else { return false };
        let adj_ty = b.ty(adjusted);
        let Some(req) = memory_requirements(&adj_ty, nontemporal, align) else { return false };
        let l = b.load(adjusted, req, dst.clone());
        let offset = b.bit_offset(last, src_bits, dst_bits);
        let r = b.sra(l, offset);
        let mask = b.int(&dst, (1i128 << src_bits) - 1);
        let r = b.and(r, mask);
        let sh = b.int(&dst, i128::from(dst_bits - src_bits));
        let r = b.shl(r, sh);
        let r = b.sra(r, sh);
        b.rw.replace_converted(op, &[r]);
    }
    if !b.rw.ssa().has_uses(chain) {
        b.rw.erase_op(chain_op);
    }
    true
}

/// The atomic op of an atomic_rmw kind on an element of the storage's width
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

impl<'a, O: MemrefSpirvRegistry<'a>> S<'_, '_, 'a, O> {
    fn atomic_of(&mut self, to: Atomic, pointer: ValueId, scope: &str, semantics: &str, value: ValueId, result: Type<'a>) -> ValueId {
        let (pointer_ty, value_ty) = (self.ty(pointer), self.ty(value));
        let memory_scope = Attribute::dialect("spirv.scope", &format!("<{scope}>"));
        let semantics = Attribute::dialect("spirv.memory_semantics", &format!("<{semantics}>"));
        let rw = &mut *self.rw;
        match to {
            Atomic::FAdd => rw.put(spirv::EXTAtomicFAddOp { memory_scope, semantics }, spirv::EXTAtomicFAddOp::state(spirv::EXTAtomicFAddOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::IAdd => rw.put(spirv::AtomicIAddOp { memory_scope, semantics }, spirv::AtomicIAddOp::state(spirv::AtomicIAddOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::SMax => rw.put(spirv::AtomicSMaxOp { memory_scope, semantics }, spirv::AtomicSMaxOp::state(spirv::AtomicSMaxOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::UMax => rw.put(spirv::AtomicUMaxOp { memory_scope, semantics }, spirv::AtomicUMaxOp::state(spirv::AtomicUMaxOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::SMin => rw.put(spirv::AtomicSMinOp { memory_scope, semantics }, spirv::AtomicSMinOp::state(spirv::AtomicSMinOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::UMin => rw.put(spirv::AtomicUMinOp { memory_scope, semantics }, spirv::AtomicUMinOp::state(spirv::AtomicUMinOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::Or => rw.put(spirv::AtomicOrOp { memory_scope, semantics }, spirv::AtomicOrOp::state(spirv::AtomicOrOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
            Atomic::And => rw.put(spirv::AtomicAndOp { memory_scope, semantics }, spirv::AtomicAndOp::state(spirv::AtomicAndOpParts { pointer, value, pointer_ty, value_ty, result }, Vec::new(), None)),
        }
    }

    fn srl(&mut self, operand1: ValueId, operand2: ValueId) -> ValueId {
        let (result, operand2_ty) = (self.ty(operand1), self.ty(operand2));
        self.rw.put_or_fold(spirv::ShiftRightLogicalOp::default(), spirv::ShiftRightLogicalOp::state(spirv::ShiftRightLogicalOpParts { operand1, operand2, operand2_ty, result }, Vec::new(), None))
    }
}

fn atomic_rmw<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    use memref::AtomicRMWKind as K;
    let ssa = rw.ssa();
    let Some(kind) = ssa.get::<memref::AtomicRMWOp<'a>>(op).map(|a| a.kind) else { return false };
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let mt = ssa.value_type(operands[1]).clone();
    let rt = ssa.value_type(ssa.result(op, 0)).clone();
    let Some(s) = memref_of(&mt).cloned() else { return false };
    let Some(storage) = storage_class(&s) else { return false };
    let Some(scope) = atomic_scope(&storage) else { return false };
    let Some(result_ty) = tc.convert(&rt) else { return false };
    let Some(ops) = converted(rw, tc, &operands) else { return false };
    let kernel = tc.env.allows_cap("Kernel");
    let mut b = S { rw };
    let Some(ptr) = b.element_ptr(tc, &s, ops[1], &ops[2..]) else { return false };
    let src_bits = i64::from(s.elem.bit_width().unwrap_or(0));
    let Some(ptr_ty) = tc.convert(&mt) else { return false };
    let Some((p, _)) = pointee(&ptr_ty) else { return false };
    let Some(dst) = storage_elem(&p, kernel).filter(|t| matches!(t, Type::Integer { .. } | Type::Float(_))) else { return false };
    let dst_bits = i64::from(dst.bit_width().unwrap_or(0));
    let Some(sem) = acq_rel(&storage) else { return false };
    if src_bits == dst_bits {
        let to = match kind {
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
        let v = b.atomic_of(to, ptr, scope, &sem, ops[0], result_ty);
        b.rw.replace_converted(op, &[v]);
        return true;
    }
    if !matches!(kind, K::Ori | K::Andi) || kernel || src_bits == 0 {
        return false;
    }
    let Some(chain_op) = b.rw.ssa().defining_op(ptr).filter(|d| b.rw.ssa().is::<spirv::AccessChainOp<'a>>(*d)) else { return false };
    let Some(&last) = b.rw.ssa().operands(chain_op).last() else { return false };
    let offset = b.bit_offset(last, src_bits, dst_bits);
    let Some(adjusted) = b.adjust_chain(tc, chain_op, src_bits, dst_bits) else { return false };
    let mask = b.int(&dst, (1i128 << src_bits) - 1);
    let store = b.shift_value(ops[0], offset, mask);
    let r = if kind == K::Ori {
        b.atomic_of(Atomic::Or, adjusted, scope, &sem, store, dst.clone())
    } else {
        let shifted = b.shl(mask, offset);
        let inverted = b.not(shifted);
        let m = b.or(store, inverted);
        b.atomic_of(Atomic::And, adjusted, scope, &sem, m, dst.clone())
    };
    let r = b.srl(r, offset);
    let mask = b.int(&dst, (1i128 << src_bits) - 1);
    let r = b.and(r, mask);
    b.rw.replace_converted(op, &[r]);
    true
}

/// memref.load of an `Image` memref (upstream's `ImageLoadOpPattern`)
fn image_load<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let operands: Vec<ValueId> = ssa.operands(op).to_vec();
    let mt = ssa.value_type(operands[0]).clone();
    let rt = ssa.value_type(ssa.result(op, 0)).clone();
    let (nontemporal, align) = access_props(ssa, op);
    let Some(s) = memref_of(&mt).cloned() else { return false };
    let Some(dims) = s.dims() else { return false };
    if !crate::dialects::TargetEnv::is_scalar(&s.elem) {
        return false;
    }
    let Some(ptr_ty) = tc.convert(&mt) else { return false };
    let Some((p, _)) = pointee(&ptr_ty) else { return false };
    let Ok(SpirvType::SampledImage(image)) = SpirvType::try_from(&p) else { return false };
    let Some(ops) = converted(rw, tc, &operands) else { return false };
    let Some(req) = memory_requirements(&ptr_ty, nontemporal, align) else { return false };
    let mut b = S { rw };
    let sampled = b.load(ops[0], req, p.clone());
    let sampled_image_ty = b.ty(sampled);
    let img = b.rw.put(spirv::ImageOp::default(), spirv::ImageOp::state(spirv::ImageOpParts { sampled_image: sampled, sampled_image_ty, result: (*image).clone() }, Vec::new(), None));
    let indices = ops[1..].to_vec();
    let coordinate = if dims.len() == 1 {
        indices[0]
    } else {
        // the layout's permutation applied, the coordinates reversed
        if !s.layout().is_none_or(|l| matches!(l, Attribute::Builtin { name, .. } if name == "affine_map") || mlircontext::StridedLayout::try_from(l).is_ok_and(|x| x.is_identity())) {
            return false;
        }
        let coords: Vec<ValueId> = indices.iter().rev().copied().collect();
        let it = b.ty(coords[0]);
        let result = Type::vector(&[dims.len() as i64], &[false], it);
        let constituents_ty = coords.iter().map(|v| b.ty(*v)).collect();
        b.rw.put(spirv::CompositeConstructOp::default(), spirv::CompositeConstructOp::state(spirv::CompositeConstructOpParts { constituents: coords, constituents_ty, result }, Vec::new(), None))
    };
    let (image_ty, coordinate_ty) = (b.ty(img), b.ty(coordinate));
    let result = Type::vector(&[4], &[false], rt.clone());
    let fetch = b.rw.put(spirv::ImageFetchOp::default(), spirv::ImageFetchOp::state(spirv::ImageFetchOpParts { image: img, coordinate, operand_arguments: Vec::new(), image_ty, coordinate_ty, operand_arguments_ty: Vec::new(), result }, Vec::new(), None));
    let composite_ty = b.ty(fetch);
    let indices = Attribute::Array(vec![Attribute::integer(0, Type::int(32))]);
    let v = b.rw.put(spirv::CompositeExtractOp { indices }, spirv::CompositeExtractOp::state(spirv::CompositeExtractOpParts { composite: fetch, composite_ty, component: rt }, Vec::new(), None));
    b.rw.replace_converted(op, &[v]);
    true
}

fn memory_space_cast<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    if !tc.env.allows_cap("Kernel") {
        return false;
    }
    let ssa = rw.ssa();
    let src = ssa.operand(op, 0);
    let (st, rt) = (ssa.value_type(src).clone(), ssa.value_type(ssa.result(op, 0)).clone());
    let (Some(ss), Some(rs)) = (memref_of(&st).cloned(), memref_of(&rt).cloned()) else { return false };
    let (Some(ssc), Some(rsc)) = (storage_class(&ss), storage_class(&rs)) else { return false };
    let Some(result_ptr) = tc.convert(&rt) else { return false };
    let Some(ops) = converted(rw, tc, &[src]) else { return false };
    let mut v = ops[0];
    let generic = if ssc != "Generic" && rsc != "Generic" {
        let mut inter = ss.clone();
        inter.extras.retain(|a| !matches!(a, Attribute::Extended { ext, .. } if ext.name == "spirv.storage_class"));
        inter.extras.push(Attribute::dialect("spirv.storage_class", "<Generic>"));
        let Some(g) = tc.convert(&Type::Shaped(alloc::boxed::Box::new(inter))) else { return false };
        g
    } else {
        result_ptr.clone()
    };
    if ssc != "Generic" {
        let pointer_ty = rw.ssa().value_type(v).clone();
        v = rw.put(spirv::PtrCastToGenericOp::default(), spirv::PtrCastToGenericOp::state(spirv::PtrCastToGenericOpParts { pointer: v, pointer_ty, result: generic }, Vec::new(), None));
    }
    if rsc != "Generic" {
        let pointer_ty = rw.ssa().value_type(v).clone();
        v = rw.put(spirv::GenericCastToPtrOp::default(), spirv::GenericCastToPtrOp::state(spirv::GenericCastToPtrOpParts { pointer: v, pointer_ty, result: result_ptr }, Vec::new(), None));
    }
    rw.replace_converted(op, &[v]);
    true
}

fn reinterpret_cast<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(r) = ssa.get::<memref::ReinterpretCastOp<'a>>(op) else { return false };
    let static_offsets = r.static_offsets.dense_values().unwrap_or_default();
    let dyn_offsets: Vec<ValueId> = ssa.operand_group(op, 1).to_vec();
    let src = ssa.operand(op, 0);
    let rt = ssa.value_type(ssa.result(op, 0)).clone();
    let Some(ops) = converted(rw, tc, &[src]) else { return false };
    let src_ty = rw.ssa().value_type(ops[0]).clone();
    if pointee(&src_ty).is_none() || tc.convert(&rt).as_ref() != Some(&src_ty) {
        return false;
    }
    let Some(&first) = static_offsets.first() else { return false };
    if first == 0 {
        rw.replace_converted(op, &[ops[0]]);
        return true;
    }
    let int = tc.index();
    let offset = if first == mlircontext::Dim::DYNAMIC {
        let Some(&d) = dyn_offsets.first() else { return false };
        let Some(c) = converted(rw, tc, &[d]) else { return false };
        c[0]
    } else {
        S { rw }.int(&int, i128::from(first))
    };
    let element_ty = rw.ssa().value_type(offset).clone();
    let parts = spirv::InBoundsPtrAccessChainOpParts { base_ptr: ops[0], element: offset, indices: Vec::new(), base_ptr_ty: src_ty.clone(), element_ty, indices_ty: Vec::new(), result: src_ty };
    let v = rw.put(spirv::InBoundsPtrAccessChainOp::default(), spirv::InBoundsPtrAccessChainOp::state(parts, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

fn cast<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let ssa = rw.ssa();
    let src = ssa.operand(op, 0);
    let rt = ssa.value_type(ssa.result(op, 0)).clone();
    let Some(ops) = converted(rw, tc, &[src]) else { return false };
    if tc.convert(&rt).as_ref() != Some(rw.ssa().value_type(ops[0])) {
        return false;
    }
    rw.replace_converted(op, &[ops[0]]);
    true
}

fn extract_aligned_pointer<'a, O: MemrefSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let src = rw.ssa().operand(op, 0);
    let Some(ops) = converted(rw, tc, &[src]) else { return false };
    let pointer_ty = rw.ssa().value_type(ops[0]).clone();
    let v = rw.put(spirv::ConvertPtrToUOp::default(), spirv::ConvertPtrToUOp::state(spirv::ConvertPtrToUOpParts { pointer: ops[0], pointer_ty, result: tc.index() }, Vec::new(), None));
    rw.replace_converted(op, &[v]);
    true
}

/// The lowering of memref's ops, on options `C`
pub struct MemrefToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: MemrefSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for MemrefToSpirv<C> {
    const NAME: &'static str = "MemrefToSpirv";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaOp<'a>>::as_op(op).is_some()
            || Contains::<memref::AllocOp<'a>>::as_op(op).is_some()
            || Contains::<memref::DeallocOp<'a>>::as_op(op).is_some()
            || Contains::<memref::LoadOp<'a>>::as_op(op).is_some()
            || Contains::<memref::StoreOp<'a>>::as_op(op).is_some()
            || Contains::<memref::AtomicRMWOp<'a>>::as_op(op).is_some()
            || Contains::<memref::MemorySpaceCastOp<'a>>::as_op(op).is_some()
            || Contains::<memref::ReinterpretCastOp<'a>>::as_op(op).is_some()
            || Contains::<memref::CastOp<'a>>::as_op(op).is_some()
            || Contains::<memref::ExtractAlignedPointerAsIndexOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        rw.set_before(op);
        let ssa = rw.ssa();
        if ssa.is::<memref::AllocaOp<'a>>(op) {
            alloca(rw, &tc, op)
        } else if ssa.is::<memref::AllocOp<'a>>(op) {
            alloc(rw, &tc, op)
        } else if ssa.is::<memref::DeallocOp<'a>>(op) {
            dealloc(rw, op)
        } else if ssa.is::<memref::LoadOp<'a>>(op) {
            let image = memref_of(ssa.value_type(ssa.operand(op, 0))).and_then(storage_class).as_deref() == Some("Image");
            if image { image_load(rw, &tc, op) } else { access(rw, &tc, op, false) }
        } else if ssa.is::<memref::StoreOp<'a>>(op) {
            access(rw, &tc, op, true)
        } else if ssa.is::<memref::AtomicRMWOp<'a>>(op) {
            atomic_rmw(rw, &tc, op)
        } else if ssa.is::<memref::MemorySpaceCastOp<'a>>(op) {
            memory_space_cast(rw, &tc, op)
        } else if ssa.is::<memref::ReinterpretCastOp<'a>>(op) {
            reinterpret_cast(rw, &tc, op)
        } else if ssa.is::<memref::CastOp<'a>>(op) {
            cast(rw, &tc, op)
        } else {
            extract_aligned_pointer(rw, &tc, op)
        }
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (MemrefToSpirv<C>, ());

fn run<'a, O: MemrefSpirvRegistry<'a>, C: SpirvConfig>(ssa: &mut SSA<'a, O>, op: OpId) -> Result<(), Error> {
    let patterns: Selection<'a, O, PatternsOf<C>> = Selection::all();
    apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
}

/// `convert-memref-to-spirv`, on any op (upstream marks no op illegal): options `bool-num-bits`
/// (a boolean memref converts only of 8), `use-64bit-index`
pub struct ConvertMemrefToSpirv;

impl<'a, O: MemrefSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertMemrefToSpirv {
    const NAME: &'static str = "convert-memref-to-spirv";
    const OPTIONS: &'static [&'static str] = &["bool-num-bits", "use-64bit-index"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let eight = options.value("bool-num-bits", 8u32)? == 8;
        match (options.flag("use-64bit-index", false)?, eight) {
            (false, true) => run::<O, SpirvMemref<false, 8>>(ssa, op),
            (true, true) => run::<O, SpirvMemref<true, 8>>(ssa, op),
            (false, false) => run::<O, SpirvMemref<false, 32>>(ssa, op),
            (true, false) => run::<O, SpirvMemref<true, 32>>(ssa, op),
        }
    }
}
