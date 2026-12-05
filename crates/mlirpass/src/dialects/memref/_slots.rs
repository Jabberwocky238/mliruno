//! The memref dialect's ops and types of the memory slot interfaces sroa destructures through
//! (upstream `MemRefMemorySlot.cpp`): a memref of static shape and at most 16 elements is made of
//! its elements, each reached by the array of its index coordinates; `memref.alloca` of one
//! allocates a destructurable slot, one `memref.alloca` per element used; `memref.load` /
//! `memref.store` of constant in-bounds indices access an element, rewired to its alloca.

use alloc::boxed::Box;
use alloc::vec::Vec;
use mlircontext::{Attribute, Const, OpId, Shaped, ShapedKind, Type, SSA};
use mlirformat::memref;
use mlirformat::{Deletion, DestructurableMemorySlot, MemorySlot};

use super::_canonicalize::MemrefRegistry;
use crate::analysis::DataLayout;
use crate::interfaces::{get_subelement_index_map, DestructurableAccessorOpInterface, DestructurableAllocationOpInterface, SafeMemorySlotAccessOpInterface};
use crate::rewrite::Rewriter;

/// The most elements a memref has that is destructured (`maxMemrefSizeForDestructuring`)
const MAX_ELEMENTS: i64 = 16;

/// The shape and element type of a memref of static shape
fn static_memref<'a>(ty: &Type<'a>) -> Option<(Vec<i64>, Type<'a>)> {
    let Type::Shaped(s) = ty else { return None };
    (s.kind == ShapedKind::MemRef).then_some(())?;
    ty.element_count()?;
    Some((s.dims()?, (*s.elem).clone()))
}

/// `DestructurableTypeInterface::getSubelementIndexMap` of a memref: the coordinates of each
/// element (`walkIndicesAsAttr`), where it has a static shape of more than one element and at
/// most 16
pub(crate) fn subelement_index_map<'a>(ty: &Type<'a>) -> Option<Vec<(Attribute<'a>, Type<'a>)>> {
    let (dims, elem) = static_memref(ty)?;
    let n: i64 = dims.iter().product();
    (n <= MAX_ELEMENTS && n != 1).then_some(())?;
    let at = |mut k: i64| {
        let coord = |d: &i64| {
            let d = (*d).max(1);
            let c = k % d;
            k /= d;
            Attribute::index(c)
        };
        (Attribute::Array(dims.iter().map(coord).collect()), elem.clone())
    };
    Some((0..n.max(1)).map(at).collect())
}

/// `DestructurableTypeInterface::getTypeAtIndex` of a memref: its element type, at in-bounds
/// index coordinates of its rank
pub(crate) fn type_at_index<'a>(ty: &Type<'a>, index: &Attribute<'a>) -> Option<Type<'a>> {
    let ((dims, elem), Attribute::Array(coords)) = (static_memref(ty)?, index) else { return None };
    let valid = |(c, d): (&Attribute<'a>, &i64)| matches!(c, Attribute::Int { ty: Some(Type::Index), .. }) && Const::try_from(c).ok().and_then(|c| c.as_int()).is_some_and(|v| (0..i128::from(*d)).contains(&v.signed()));
    (coords.len() == dims.len() && coords.iter().zip(&dims).all(valid)).then_some(elem)
}

/// The memref and indices of a `memref.load` / `memref.store` (and what it stores)
fn access<'a, O: MemrefRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<(mlircontext::ValueId, Vec<mlircontext::ValueId>, Option<mlircontext::ValueId>)> {
    if ssa.is::<memref::LoadOp<'a>>(op) {
        return Some((memref::LoadOp::memref(ssa, op), memref::LoadOp::indices(ssa, op).to_vec(), None));
    }
    ssa.is::<memref::StoreOp<'a>>(op).then_some(())?;
    Some((memref::StoreOp::memref(ssa, op), memref::StoreOp::indices(ssa, op).to_vec(), Some(memref::StoreOp::value(ssa, op))))
}

/// The coordinates the access `op` reaches, where its indices are constants in bounds (`getAttributeIndexFromIndexOperands`)
fn index_of<'a, O: MemrefRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<Attribute<'a>> {
    let (m, indices, _) = access(ssa, op)?;
    let dims = ssa.value_type(m).dims()?;
    let coord = |(v, d): (&mlircontext::ValueId, &i64)| {
        let n = crate::dialects::const_index(ssa, *v)?;
        (0..*d).contains(&n).then(|| Attribute::index(n))
    };
    indices.iter().zip(&dims).map(coord).collect::<Option<_>>().map(Attribute::Array)
}

// ---- memref.alloca ----

impl<'a, O: MemrefRegistry<'a>> DestructurableAllocationOpInterface<'a, O> for memref::AllocaOp<'a> {
    /// Its memref, where its type is destructurable
    fn get_destructurable_slots(ssa: &SSA<'a, O>, op: OpId, _: &DataLayout) -> Vec<DestructurableMemorySlot<'a>> {
        let ptr = ssa.result(op, 0);
        let ty = ssa.value_type(ptr).clone();
        get_subelement_index_map(&ty).map(|subelements| DestructurableMemorySlot { slot: MemorySlot { ptr, elem: ty }, subelements }).into_iter().collect()
    }

    /// A `memref.alloca` of a memref of rank 0 for each used element, after the alloca
    fn destructure(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], new_allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        rw.set_after(op);
        let loc = rw.ssa().loc(op).cloned();
        let mut out = Vec::new();
        for index in used {
            let elem = slot.subelements.iter().find(|(i, _)| i == index).expect("a used index is a subelement").1.clone();
            let ty = Type::Shaped(Box::new(Shaped { kind: ShapedKind::MemRef, shape: Some(Vec::new()), elem: elem.clone().into(), extras: Vec::new() }));
            let parts = memref::AllocaOpParts { dynamic_sizes: Vec::new(), symbol_operands: Vec::new(), dynamic_sizes_ty: Type::Index, symbol_operands_ty: Type::Index, memref: ty };
            let ptr = rw.put(memref::AllocaOp::default(), memref::AllocaOp::state(parts, Vec::new(), loc.clone()));
            if let Some(a) = rw.ssa().defining_op(ptr) {
                new_allocators.push(a);
            }
            out.push((index.clone(), MemorySlot { ptr, elem }));
        }
        out
    }

    /// The alloca erased
    fn handle_destructuring_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        rw.erase_op(op);
        None
    }
}

// ---- memref.load / memref.store ----

/// A load or store of the slot itself, not storing it, at constant in-bounds indices
fn can_rewire<'a, O: MemrefRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>) -> bool {
    let ptr = slot.slot.ptr;
    let Some(index) = access(ssa, op).filter(|(m, _, stored)| *m == ptr && *stored != Some(ptr)).and_then(|_| index_of(ssa, op)) else { return false };
    if !used.contains(&index) {
        used.push(index);
    }
    true
}

/// The access made to the element's alloca, without indices
fn rewire<'a, O: MemrefRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, subslots: &[(Attribute<'a>, MemorySlot<'a>)], store: bool) -> Deletion {
    let index = index_of(rw.ssa(), op).expect("canRewire checked the index");
    let ptr = subslots.iter().find(|(i, _)| *i == index).expect("a used index").1.ptr;
    let at = usize::from(store);
    rw.modify(op, |ssa| {
        ssa.set_operand_group(op, at, &[ptr]);
        ssa.set_operand_group(op, at + 1, &[]);
    });
    Deletion::Keep
}

/// Whether it accesses the slot as its memref (upstream's `ensureOnlySafeAccesses` of a load / store)
fn safe<'a, O: MemrefRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
    access(ssa, op).is_some_and(|(m, _, _)| m == slot.ptr)
}

impl<'a, O: MemrefRegistry<'a>> SafeMemorySlotAccessOpInterface<'a, O> for memref::LoadOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, _: &DataLayout) -> bool {
        safe(ssa, op, slot)
    }
}

impl<'a, O: MemrefRegistry<'a>> SafeMemorySlotAccessOpInterface<'a, O> for memref::StoreOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, _: &DataLayout) -> bool {
        safe(ssa, op, slot)
    }
}

impl<'a, O: MemrefRegistry<'a>> DestructurableAccessorOpInterface<'a, O> for memref::LoadOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, _: &DataLayout) -> bool {
        can_rewire(ssa, op, slot, used)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], _: &DataLayout) -> Deletion {
        rewire(rw, op, subslots, false)
    }
}

impl<'a, O: MemrefRegistry<'a>> DestructurableAccessorOpInterface<'a, O> for memref::StoreOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, _: &DataLayout) -> bool {
        can_rewire(ssa, op, slot, used)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], _: &DataLayout) -> Deletion {
        rewire(rw, op, subslots, true)
    }
}
