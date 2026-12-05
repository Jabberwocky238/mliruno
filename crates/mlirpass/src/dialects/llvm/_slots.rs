//! The llvm dialect's ops of the memory slot interfaces mem2reg promotes through (upstream
//! `LLVMMemorySlot.cpp`): `llvm.alloca` allocates a slot, `llvm.load` / `llvm.store` read and
//! write it, the pointer casts and a GEP of zero indices forward it, the lifetime / invariant
//! markers and `llvm.intr.dbg.declare` go with it, `llvm.intr.dbg.value` lets go of it.
//! `llvm.intr.memset` / `memcpy` / `memmove` (and the inline forms) of the slot's whole size
//! write and read it too.

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, ShapedKind, Str, Type, Use, ValueId, SSA};
use mlirformat::llvm::{self, LlvmType};
use mlirformat::{Deletion, DestructurableMemorySlot, MemorySlot};

use crate::analysis::DataLayout;
use crate::interfaces::{PromotableAllocationOpInterface, PromotableMemOpInterface, PromotableOpInterface};
use crate::rewrite::Rewriter;

/// The ops the slots of the llvm dialect make where they are promoted
pub(super) trait LlvmSlotsRegistry<'a>:
    mlirformat::Registry<'a>
    + Contains<llvm::AllocaOp<'a>>
    + Contains<llvm::LoadOp<'a>>
    + Contains<llvm::StoreOp<'a>>
    + Contains<llvm::UndefOp<'a>>
    + Contains<llvm::ConstantOp<'a>>
    + Contains<llvm::BitcastOp<'a>>
    + Contains<llvm::AddrSpaceCastOp<'a>>
    + Contains<llvm::PtrToIntOp<'a>>
    + Contains<llvm::IntToPtrOp<'a>>
    + Contains<llvm::TruncOp<'a>>
    + Contains<llvm::ZExtOp<'a>>
    + Contains<llvm::LShrOp<'a>>
    + Contains<llvm::ShlOp<'a>>
    + Contains<llvm::AndOp<'a>>
    + Contains<llvm::OrOp<'a>>
    + Contains<llvm::DbgDeclareOp<'a>>
    + Contains<llvm::DbgValueOp<'a>>
    + Contains<llvm::MemsetOp<'a>>
    + Contains<llvm::MemsetInlineOp<'a>>
    + Contains<llvm::MemcpyOp<'a>>
    + Contains<llvm::MemcpyInlineOp<'a>>
    + Contains<llvm::MemmoveOp<'a>>
    + Contains<llvm::GEPOp<'a>>
{
}

impl<'a, O> LlvmSlotsRegistry<'a> for O where
    O: mlirformat::Registry<'a>
        + Contains<llvm::AllocaOp<'a>>
        + Contains<llvm::LoadOp<'a>>
        + Contains<llvm::StoreOp<'a>>
        + Contains<llvm::UndefOp<'a>>
        + Contains<llvm::ConstantOp<'a>>
        + Contains<llvm::BitcastOp<'a>>
        + Contains<llvm::AddrSpaceCastOp<'a>>
        + Contains<llvm::PtrToIntOp<'a>>
        + Contains<llvm::IntToPtrOp<'a>>
        + Contains<llvm::TruncOp<'a>>
        + Contains<llvm::ZExtOp<'a>>
        + Contains<llvm::LShrOp<'a>>
        + Contains<llvm::ShlOp<'a>>
        + Contains<llvm::AndOp<'a>>
        + Contains<llvm::OrOp<'a>>
        + Contains<llvm::DbgDeclareOp<'a>>
        + Contains<llvm::DbgValueOp<'a>>
    + Contains<llvm::MemsetOp<'a>>
    + Contains<llvm::MemsetInlineOp<'a>>
    + Contains<llvm::MemcpyOp<'a>>
    + Contains<llvm::MemcpyInlineOp<'a>>
    + Contains<llvm::MemmoveOp<'a>>
    + Contains<llvm::GEPOp<'a>>
{
}

// ---- types ----

fn is_ptr(t: &Type<'_>) -> bool {
    matches!(LlvmType::try_from(t), Ok(LlvmType::Ptr(_)))
}

/// Whether a value of `t` can be cast to another of its size (no aggregate, no scalable vector,
/// no vector of pointers)
fn convertible(t: &Type<'_>) -> bool {
    match t {
        Type::Shaped(s) if s.kind == ShapedKind::Vector => !is_ptr(&s.elem) && !s.shape.iter().flatten().any(|d| matches!(d, mlircontext::Dim::Scalable(_))),
        _ => !matches!(LlvmType::try_from(t), Ok(LlvmType::Struct { .. } | LlvmType::Array(..))),
    }
}

/// Whether a value of `src` can stand for one of `target` (`areConversionCompatible`): the same
/// type, or castable ones of a size not smaller (`narrowing`: not larger)
fn compatible(dl: &DataLayout, target: &Type<'_>, src: &Type<'_>, narrowing: bool) -> bool {
    if target == src {
        return true;
    }
    if !convertible(target) || !convertible(src) {
        return false;
    }
    let (t, s) = (dl.size(target), dl.size(src));
    if is_ptr(target) && is_ptr(src) {
        return t == s;
    }
    if narrowing { t <= s } else { t >= s }
}

fn int_ty(bits: u64) -> Type<'static> {
    Type::int(bits as u32)
}

/// The integer `v` of type `ty`, its bits wrapped to the width
fn int_attr<'a>(v: u128, ty: &Type<'a>) -> Attribute<'a> {
    let width = ty.bit_width().unwrap_or(64).min(128);
    let shift = 128 - width;
    Attribute::Int { lit: Str::Owned(format!("{}", ((v << shift) as i128) >> shift)), ty: Some(ty.clone()) }
}

/// Whether `blocking` is one use, of the slot's pointer
fn only_slot_use<O: mlircontext::Registry>(ssa: &SSA<'_, O>, slot: &MemorySlot<'_>, blocking: &[Use]) -> bool {
    matches!(blocking, [u] if ssa.operands(u.op)[u.index as usize] == slot.ptr)
}

// ---- the casts a promoted slot needs ----

fn ty<'a, O: LlvmSlotsRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, v: ValueId) -> Type<'a> {
    rw.ssa().value_type(v).clone()
}

fn constant<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: u128, t: &Type<'a>) -> ValueId {
    rw.put(llvm::ConstantOp { value: int_attr(v, t), ..Default::default() }, llvm::ConstantOp::state(llvm::ConstantOpParts { res: t.clone() }, Vec::new(), None))
}

/// `llvm.bitcast` of `v` to `to`, folded as upstream's `createOrFold` does (`foldChainableCast`):
/// `v` itself where it is of `to`; through a bitcast defining `v`, its source
fn bitcast<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, to: &Type<'a>) -> ValueId {
    let mut v = v;
    if let Some(d) = rw.ssa().defining_op(v).filter(|d| rw.ssa().is::<llvm::BitcastOp<'a>>(*d)) {
        v = llvm::BitcastOp::arg(rw.ssa(), d);
    }
    let from = ty(rw, v);
    if &from == to {
        return v;
    }
    rw.put(llvm::BitcastOp::default(), llvm::BitcastOp::state(llvm::BitcastOpParts { arg: v, arg_ty: from, res: to.clone() }, Vec::new(), None))
}

/// `v` as the integer of its size
fn to_same_sized_int<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dl: &DataLayout, v: ValueId) -> ValueId {
    let t = ty(rw, v);
    if matches!(t, Type::Integer { .. }) {
        return v;
    }
    let int = int_ty(dl.size_in_bits(&t));
    if is_ptr(&t) {
        return rw.put(llvm::PtrToIntOp::default(), llvm::PtrToIntOp::state(llvm::PtrToIntOpParts { arg: v, arg_ty: t, res: int }, Vec::new(), None));
    }
    bitcast(rw, v, &int)
}

/// Integer `v` as `target`, of its size
fn int_to<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, target: &Type<'a>) -> ValueId {
    let t = ty(rw, v);
    if &t == target {
        return v;
    }
    if is_ptr(target) {
        return rw.put(llvm::IntToPtrOp::default(), llvm::IntToPtrOp::state(llvm::IntToPtrOpParts { arg: v, arg_ty: t, res: target.clone() }, Vec::new(), None));
    }
    bitcast(rw, v, target)
}

/// `v` as `target`, of its size (`castSameSizedTypes`)
fn same_sized<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dl: &DataLayout, v: ValueId, target: &Type<'a>) -> ValueId {
    let t = ty(rw, v);
    if &t == target {
        return v;
    }
    if is_ptr(&t) && is_ptr(target) {
        return rw.put(llvm::AddrSpaceCastOp::default(), llvm::AddrSpaceCastOp::state(llvm::AddrSpaceCastOpParts { arg: v, arg_ty: t, res: target.clone() }, Vec::new(), None));
    }
    let int = to_same_sized_int(rw, dl, v);
    int_to(rw, int, target)
}

/// The leading part of the slot's value `v` read as `target` (`createExtractAndCast`)
fn extract_and_cast<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dl: &DataLayout, v: ValueId, target: &Type<'a>) -> ValueId {
    let vt = ty(rw, v);
    let (src, dst) = (dl.size_in_bits(&vt), dl.size_in_bits(target));
    if src == dst {
        return same_sized(rw, dl, v, target);
    }
    let mut int = to_same_sized_int(rw, dl, v);
    let it = ty(rw, int);
    if dl.big_endian() {
        let by = constant(rw, u128::from(src - dst), &it);
        int = rw.put(llvm::LShrOp::default(), llvm::LShrOp::state(llvm::LShrOpParts { lhs: int, rhs: by, res: it.clone() }, Vec::new(), None));
    }
    let trunc = rw.put(llvm::TruncOp::default(), llvm::TruncOp::state(llvm::TruncOpParts { arg: int, arg_ty: it, res: int_ty(dst) }, Vec::new(), None));
    int_to(rw, trunc, target)
}

/// The slot's value `reaching` with `v` written over its leading part (`createInsertAndCast`)
fn insert_and_cast<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dl: &DataLayout, v: ValueId, reaching: ValueId) -> ValueId {
    let rt = ty(rw, reaching);
    let vt = ty(rw, v);
    let (value_bits, slot_bits) = (dl.size_in_bits(&vt), dl.size_in_bits(&rt));
    if value_bits == slot_bits {
        return same_sized(rw, dl, v, &rt);
    }
    let def = to_same_sized_int(rw, dl, reaching);
    let value = to_same_sized_int(rw, dl, v);
    let (dt, vt) = (ty(rw, def), ty(rw, value));
    let mut value = rw.put(llvm::ZExtOp::default(), llvm::ZExtOp::state(llvm::ZExtOpParts { arg: value, arg_ty: vt, res: dt.clone() }, Vec::new(), None));
    let diff = slot_bits - value_bits;
    let mask = if dl.big_endian() {
        let by = constant(rw, u128::from(diff), &dt);
        value = rw.put(llvm::ShlOp::default(), llvm::ShlOp::state(llvm::ShlOpParts { lhs: value, rhs: by, res: dt.clone() }, Vec::new(), None));
        (1u128 << diff) - 1
    } else {
        !((1u128 << value_bits) - 1)
    };
    let mask = constant(rw, mask, &dt);
    let masked = rw.put(llvm::AndOp::default(), llvm::AndOp::state(llvm::AndOpParts { lhs: def, rhs: mask, res: dt.clone() }, Vec::new(), None));
    let combined = rw.put(llvm::OrOp::default(), llvm::OrOp::state(llvm::OrOpParts { lhs: masked, rhs: value, res: dt }, Vec::new(), None));
    int_to(rw, combined, &rt)
}

/// `llvm.intr.dbg.value` of `v` for the variable `declare` declares, at the insertion point
fn dbg_value<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, declare: OpId, v: ValueId) {
    let Some(d) = rw.ssa().get::<llvm::DbgDeclareOp<'a>>(declare) else { return };
    let op = llvm::DbgValueOp { var_info: d.var_info.clone(), location_expr: d.location_expr.clone(), ..Default::default() };
    let t = ty(rw, v);
    let loc = rw.ssa().loc(declare).cloned();
    rw.create(op, llvm::DbgValueOp::state(llvm::DbgValueOpParts { value: v, value_ty: t }, Vec::new(), loc));
}

fn undef<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, t: Type<'a>) -> ValueId {
    rw.put(llvm::UndefOp::default(), llvm::UndefOp::state(llvm::UndefOpParts { res: t }, Vec::new(), None))
}

// ---- llvm.alloca ----

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableAllocationOpInterface<'a, O> for llvm::AllocaOp<'a> {
    /// Its memory, of its element type, where it is in its region's entry block
    fn get_promotable_slots(ssa: &SSA<'a, O>, op: OpId) -> Vec<MemorySlot<'a>> {
        let Some(block) = ssa.parent_block(op) else { return Vec::new() };
        if ssa.block_parent(block).map(|r| ssa.blocks(r)[0]) != Some(block) {
            return Vec::new();
        }
        let Some(Attribute::Type(elem)) = ssa.get::<llvm::AllocaOp<'a>>(op).map(|a| &a.elem_type) else { return Vec::new() };
        vec![MemorySlot { ptr: ssa.result(op, 0), elem: elem.clone() }]
    }

    /// `llvm.mlir.undef` of the element type
    fn get_default_value(rw: &mut Rewriter<'_, 'a, O>, _: OpId, slot: &MemorySlot<'a>) -> ValueId {
        undef(rw, slot.elem.clone())
    }

    /// A `llvm.intr.dbg.value` of the argument for each variable the alloca's memory is declared
    fn handle_block_argument(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, arg: ValueId) {
        let r = rw.ssa().result(op, 0);
        let declares: Vec<OpId> = rw.ssa().uses(r).iter().rev().map(|u| u.op).filter(|o| rw.ssa().is::<llvm::DbgDeclareOp<'a>>(*o)).collect();
        for d in declares {
            dbg_value(rw, d, arg);
        }
    }

    /// The alloca erased, and the default value where nothing uses it
    fn handle_promotion_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, default: Option<ValueId>) -> Option<OpId> {
        if let Some(d) = default.filter(|d| rw.ssa().uses(*d).is_empty()).and_then(|d| rw.ssa().defining_op(d)) {
            rw.erase_op(d);
        }
        rw.erase_op(op);
        None
    }
}

// ---- llvm.load / llvm.store ----

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::LoadOp<'a> {
    fn loads_from(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::LoadOp::addr(ssa, op) == slot.ptr
    }

    fn stores_to(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>) -> bool {
        false
    }

    fn get_stored(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: ValueId) -> ValueId {
        unreachable!("getStored is not asked of llvm.load (it stores nothing)")
    }

    /// Its one use of the slot, not volatile, its result of a type the slot's value casts to
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, blocking: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let volatile = ssa.get::<llvm::LoadOp<'a>>(op).is_some_and(|l| l.volatile_);
        only_slot_use(ssa, slot, blocking) && llvm::LoadOp::addr(ssa, op) == slot.ptr && compatible(dl, ssa.value_type(ssa.result(op, 0)), &slot.elem, true) && !volatile
    }

    /// Its result replaced by the slot's value at it, cast; the load goes
    fn remove_blocking_uses(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, _: &[Use], reaching: ValueId) -> Deletion {
        let r = rw.ssa().result(op, 0);
        let t = ty(rw, r);
        let dl = DataLayout::closest(rw.ssa(), op);
        let new = extract_and_cast(rw, &dl, reaching, &t);
        rw.replace_all_uses(r, new);
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::StoreOp<'a> {
    fn loads_from(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>) -> bool {
        false
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::StoreOp::addr(ssa, op) == slot.ptr
    }

    /// The stored value written over the slot's value, cast
    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, reaching: ValueId) -> ValueId {
        let v = llvm::StoreOp::value(rw.ssa(), op);
        let dl = DataLayout::closest(rw.ssa(), op);
        insert_and_cast(rw, &dl, v, reaching)
    }

    /// Its one use of the slot, as the address, not volatile, of a value that casts to the slot's
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, blocking: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let (value, addr) = (llvm::StoreOp::value(ssa, op), llvm::StoreOp::addr(ssa, op));
        let volatile = ssa.get::<llvm::StoreOp<'a>>(op).is_some_and(|s| s.volatile_);
        only_slot_use(ssa, slot, blocking) && addr == slot.ptr && value != slot.ptr && compatible(dl, &slot.elem, ssa.value_type(value), false) && !volatile
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: &[Use], _: ValueId) -> Deletion {
        Deletion::Delete
    }
}

// ---- the ops that forward the slot's pointer: their results' uses are blocking too ----

fn forward<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, new: &mut Vec<Use>) -> bool {
    for r in ssa.results(op) {
        new.extend(ssa.uses(*r).iter().rev().copied());
    }
    true
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::BitcastOp<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new: &mut Vec<Use>, _: &DataLayout) -> bool {
        forward(ssa, op, new)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::AddrSpaceCastOp<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new: &mut Vec<Use>, _: &DataLayout) -> bool {
        forward(ssa, op, new)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::LaunderInvariantGroupOp<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new: &mut Vec<Use>, _: &DataLayout) -> bool {
        forward(ssa, op, new)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::StripInvariantGroupOp<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new: &mut Vec<Use>, _: &DataLayout) -> bool {
        forward(ssa, op, new)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::GEPOp<'a> {
    /// A GEP of indices all zero forwards the pointer
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new: &mut Vec<Use>, _: &DataLayout) -> bool {
        let zero = ssa.get::<llvm::GEPOp<'a>>(op).and_then(|g| g.raw_constant_indices.dense_values()).is_some_and(|ix| ix.iter().all(|i| *i == 0));
        zero && forward(ssa, op, new)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

// ---- the markers that go with the slot ----

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::LifetimeStartOp<'a> {
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, _: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::LifetimeEndOp<'a> {
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, _: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::InvariantStartOp<'a> {
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, _: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::InvariantEndOp<'a> {
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, _: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::DbgDeclareOp<'a> {
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, _: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }

    fn requires_replaced_values(_: &SSA<'a, O>, _: OpId) -> bool {
        true
    }

    /// A `llvm.intr.dbg.value` of each value a store put in the slot, after the store
    fn visit_replaced_values(rw: &mut Rewriter<'_, 'a, O>, op: OpId, replaced: &[(OpId, ValueId)]) {
        for (at, v) in replaced {
            rw.set_after(*at);
            dbg_value(rw, op, *v);
        }
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableOpInterface<'a, O> for llvm::DbgValueOp<'a> {
    /// Its value the slot's pointer itself
    fn can_uses_be_removed(_: &SSA<'a, O>, _: OpId, blocking: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        matches!(blocking, [u] if u.index == 0)
    }

    /// Its value made undef: the pointer goes
    fn remove_blocking_uses(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &[Use]) -> Deletion {
        let v = rw.ssa().operands(op)[0];
        rw.set_before(op);
        let t = ty(rw, v);
        let u = undef(rw, t);
        rw.set_operand(op, 0, u);
        Deletion::Keep
    }
}

// ---- the memory intrinsics ----

/// The integer of `a`, where it is one of at most 64 bits
fn int_of(a: &Attribute<'_>) -> Option<u64> {
    match a {
        Attribute::Int { lit, ty } if ty.as_ref().and_then(Type::bit_width).is_none_or(|w| w <= 64) => {
            let t = lit.trim();
            let v = match t.strip_prefix("0x") {
                Some(h) => i128::from_str_radix(h, 16).ok()?,
                None => t.parse::<i128>().ok()?,
            };
            Some(v as u64)
        }
        Attribute::Bool(b) => Some(u64::from(*b)),
        _ => None,
    }
}

/// The integer `v` is, where an `llvm.mlir.constant` makes it
fn const_of<'a, O: LlvmSlotsRegistry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<u64> {
    let d = ssa.defining_op(v)?;
    int_of(&ssa.get::<llvm::ConstantOp<'a>>(d)?.value)
}

fn volatile(a: &Attribute<'_>) -> bool {
    int_of(a).is_none_or(|v| v != 0)
}

/// The bits of a value of `t` a memset can make: an integer's or a float's
fn width(t: &Type<'_>) -> Option<u64> {
    match t {
        Type::Integer { width, .. } => Some(u64::from(*width)),
        Type::Float(_) => t.bit_width().map(u64::from),
        _ => None,
    }
}

/// Whether a memset of `len` bytes, `volatile` or not, can be the slot's whole value
fn memset_removable(slot: &MemorySlot<'_>, len: Option<u64>, volatile: bool, dl: &DataLayout) -> bool {
    width(&slot.elem).is_some_and(|w| w % 8 == 0 && w > 0) && !volatile && len == Some(dl.size(&slot.elem))
}

/// The slot's value a memset of byte `val` makes (`createMemsetIntr`'s value)
fn memset_value<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, val: ValueId, slot: &MemorySlot<'a>) -> ValueId {
    let w = width(&slot.elem).expect("checked by canUsesBeRemoved");
    let int = int_ty(w);
    let v = if let Some(byte) = const_of(rw.ssa(), val) {
        let byte = u128::from(byte) & 0xff;
        let pattern = (0..w / 8).fold(0u128, |acc, k| acc | (byte << (8 * k)));
        constant(rw, pattern, &int)
    } else if w == 8 {
        val
    } else {
        let mut cur = rw.put(llvm::ZExtOp::default(), llvm::ZExtOp::state(llvm::ZExtOpParts { arg: val, arg_ty: Type::int(8), res: int.clone() }, Vec::new(), None));
        let mut covered = 8;
        while covered < w {
            let by = constant(rw, u128::from(covered), &int);
            let shifted = rw.put(llvm::ShlOp::default(), llvm::ShlOp::state(llvm::ShlOpParts { lhs: cur, rhs: by, res: int.clone() }, Vec::new(), None));
            cur = rw.put(llvm::OrOp::default(), llvm::OrOp::state(llvm::OrOpParts { lhs: cur, rhs: shifted, res: int.clone() }, Vec::new(), None));
            covered *= 2;
        }
        cur
    };
    if matches!(slot.elem, Type::Float(_)) { bitcast(rw, v, &slot.elem) } else { v }
}

/// Whether a copy from `src` to `dst` of `len` bytes, `volatile` or not, can be the slot's whole value
fn copy_removable(slot: &MemorySlot<'_>, dst: ValueId, src: ValueId, len: Option<u64>, volatile: bool, dl: &DataLayout) -> bool {
    dst != src && !volatile && len == Some(dl.size(&slot.elem))
}

/// The slot's value a copy from `src` stores in it: a load of it
fn copy_stored<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, src: ValueId, slot: &MemorySlot<'a>) -> ValueId {
    let st = ty(rw, src);
    rw.put(llvm::LoadOp::default(), llvm::LoadOp::state(llvm::LoadOpParts { addr: src, addr_ty: st, res: slot.elem.clone() }, Vec::new(), None))
}

/// A copy out of the slot goes as a store of its value to the destination
fn copy_remove<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, dst: ValueId, src: ValueId, slot: &MemorySlot<'a>, reaching: ValueId) -> Deletion {
    if src == slot.ptr {
        let (vt, dt) = (ty(rw, reaching), ty(rw, dst));
        rw.create(llvm::StoreOp::default(), llvm::StoreOp::state(llvm::StoreOpParts { value: reaching, addr: dst, value_ty: vt, addr_ty: dt }, Vec::new(), None));
    }
    Deletion::Delete
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::MemsetOp<'a> {
    fn loads_from(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>) -> bool {
        false
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemsetOp::dst(ssa, op) == slot.ptr
    }

    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: ValueId) -> ValueId {
        let val = llvm::MemsetOp::val(rw.ssa(), op);
        memset_value(rw, val, slot)
    }

    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemsetOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        memset_removable(slot, const_of(ssa, llvm::MemsetOp::len(ssa, op)), v, dl)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: &[Use], _: ValueId) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::MemsetInlineOp<'a> {
    fn loads_from(_: &SSA<'a, O>, _: OpId, _: &MemorySlot<'a>) -> bool {
        false
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemsetInlineOp::dst(ssa, op) == slot.ptr
    }

    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: ValueId) -> ValueId {
        let val = llvm::MemsetInlineOp::val(rw.ssa(), op);
        memset_value(rw, val, slot)
    }

    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let Some(m) = ssa.get::<llvm::MemsetInlineOp<'a>>(op) else { return false };
        memset_removable(slot, int_of(&m.len), volatile(&m.is_volatile), dl)
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: &[Use], _: ValueId) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::MemcpyOp<'a> {
    fn loads_from(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemcpyOp::src(ssa, op) == slot.ptr
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemcpyOp::dst(ssa, op) == slot.ptr
    }

    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: ValueId) -> ValueId {
        let src = llvm::MemcpyOp::src(rw.ssa(), op);
        copy_stored(rw, src, slot)
    }

    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemcpyOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        copy_removable(slot, llvm::MemcpyOp::dst(ssa, op), llvm::MemcpyOp::src(ssa, op), const_of(ssa, llvm::MemcpyOp::len(ssa, op)), v, dl)
    }

    fn remove_blocking_uses(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], reaching: ValueId) -> Deletion {
        let (dst, src) = (llvm::MemcpyOp::dst(rw.ssa(), op), llvm::MemcpyOp::src(rw.ssa(), op));
        copy_remove(rw, dst, src, slot, reaching)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::MemcpyInlineOp<'a> {
    fn loads_from(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemcpyInlineOp::src(ssa, op) == slot.ptr
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemcpyInlineOp::dst(ssa, op) == slot.ptr
    }

    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: ValueId) -> ValueId {
        let src = llvm::MemcpyInlineOp::src(rw.ssa(), op);
        copy_stored(rw, src, slot)
    }

    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let Some(m) = ssa.get::<llvm::MemcpyInlineOp<'a>>(op) else { return false };
        copy_removable(slot, llvm::MemcpyInlineOp::dst(ssa, op), llvm::MemcpyInlineOp::src(ssa, op), int_of(&m.len), volatile(&m.is_volatile), dl)
    }

    fn remove_blocking_uses(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], reaching: ValueId) -> Deletion {
        let (dst, src) = (llvm::MemcpyInlineOp::dst(rw.ssa(), op), llvm::MemcpyInlineOp::src(rw.ssa(), op));
        copy_remove(rw, dst, src, slot, reaching)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> PromotableMemOpInterface<'a, O> for llvm::MemmoveOp<'a> {
    fn loads_from(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemmoveOp::src(ssa, op) == slot.ptr
    }

    fn stores_to(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>) -> bool {
        llvm::MemmoveOp::dst(ssa, op) == slot.ptr
    }

    fn get_stored(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: ValueId) -> ValueId {
        let src = llvm::MemmoveOp::src(rw.ssa(), op);
        copy_stored(rw, src, slot)
    }

    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], _: &mut Vec<Use>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemmoveOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        copy_removable(slot, llvm::MemmoveOp::dst(ssa, op), llvm::MemmoveOp::src(ssa, op), const_of(ssa, llvm::MemmoveOp::len(ssa, op)), v, dl)
    }

    fn remove_blocking_uses(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &[Use], reaching: ValueId) -> Deletion {
        let (dst, src) = (llvm::MemmoveOp::dst(rw.ssa(), op), llvm::MemmoveOp::src(rw.ssa(), op));
        copy_remove(rw, dst, src, slot, reaching)
    }
}

// ---- sroa: the types of parts, the alloca of an aggregate and its accessors ----

/// The most elements an `!llvm.array` has that is destructured
const MAX_ARRAY_ELEMENTS: u64 = 16;

/// The bits of a GEP's constant index (`GEPOp::kDynamicIndex` aside)
const GEP_CONSTANT_BITS: u32 = 29;

/// The index of a part of an LLVM aggregate: an `i32`
fn part(i: u64) -> Attribute<'static> {
    Attribute::of_int(i128::from(i), Type::int(32))
}

/// `DestructurableTypeInterface::getSubelementIndexMap` of `!llvm.struct` (with a body) and
/// `!llvm.array` (of at most 16 elements): the `i32` index of each part
pub(crate) fn subelement_index_map<'a>(ty: &Type<'a>) -> Option<Vec<(Attribute<'a>, Type<'a>)>> {
    match LlvmType::try_from(ty).ok()? {
        LlvmType::Struct { body, .. } => Some(body.filter(|b| !b.is_empty())?.into_iter().enumerate().map(|(i, t)| (part(i as u64), t)).collect()),
        LlvmType::Array(n, _) if n > MAX_ARRAY_ELEMENTS => None,
        LlvmType::Array(n, et) => Some((0..n).map(|i| (part(i), (*et).clone())).collect()),
        _ => None,
    }
}

/// `DestructurableTypeInterface::getTypeAtIndex` of `!llvm.struct` / `!llvm.array`: the part at
/// an `i32` index
pub(crate) fn type_at_index<'a>(ty: &Type<'a>, index: &Attribute<'a>) -> Option<Type<'a>> {
    if !matches!(index, Attribute::Int { ty: Some(t), .. } if *t == Type::int(32)) {
        return None;
    }
    let i = usize::try_from(int_of(index)?).ok()?;
    match LlvmType::try_from(ty).ok()? {
        LlvmType::Struct { body, .. } => body.unwrap_or_default().into_iter().nth(i),
        LlvmType::Array(n, et) => (i < n as usize).then_some(*et),
        _ => None,
    }
}

/// The type in a type attribute
fn type_attr<'a>(a: &Attribute<'a>) -> Option<Type<'a>> {
    match a {
        Attribute::Type(t) => Some(t.clone()),
        _ => None,
    }
}

/// The byte offset a GEP of constant indices reaches from its base
fn gep_offset<'a, O: LlvmSlotsRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, dl: &DataLayout) -> Option<u64> {
    let g = ssa.get::<llvm::GEPOp<'a>>(op)?;
    if !llvm::GEPOp::dynamic_indices(ssa, op).is_empty() {
        return None;
    }
    let raw = g.raw_constant_indices.dense_values().unwrap_or_default();
    let indices: Vec<u64> = raw.into_iter().map(|i| u64::try_from(i).ok()).collect::<Option<_>>()?;
    let mut ty = type_attr(&g.elem_type)?;
    let mut offset = indices.first()? * dl.size(&ty);
    for &i in &indices[1..] {
        ty = match LlvmType::try_from(&ty).ok()? {
            LlvmType::Array(_, et) => {
                offset += i * dl.size(&et);
                *et
            }
            LlvmType::Struct { packed, body: Some(body), .. } => {
                let i = usize::try_from(i).ok().filter(|i| *i < body.len())?;
                for e in &body[..i] {
                    if !packed {
                        offset = offset.next_multiple_of(dl.abi_align(e));
                    }
                    offset += dl.size(e);
                }
                let e = body.into_iter().nth(i)?;
                if !packed {
                    offset = offset.next_multiple_of(dl.abi_align(&e));
                }
                e
            }
            _ => return None,
        };
    }
    Some(offset)
}

/// The part of the slot a GEP reaches and its byte offset in the part (`getSubslotAccessInfo`)
fn subslot_access<'a, O: LlvmSlotsRegistry<'a>>(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, dl: &DataLayout) -> Option<(u64, u64)> {
    let offset = gep_offset(ssa, op, dl)?;
    let in_bounds = |index: u64, offset: u64| (index < 1 << GEP_CONSTANT_BITS).then_some((index, offset));
    if offset >= dl.size(&slot.elem) {
        return None;
    }
    match LlvmType::try_from(&slot.elem).ok()? {
        LlvmType::Array(_, et) => {
            let size = dl.size(&et);
            in_bounds(offset / size, offset % size)
        }
        LlvmType::Struct { packed, body: Some(body), .. } => {
            let mut start = 0u64;
            for (index, e) in body.iter().enumerate() {
                if !packed {
                    start = start.next_multiple_of(dl.abi_align(e));
                    if offset < start {
                        return None;
                    }
                }
                if offset < start + dl.size(e) {
                    return in_bounds(index as u64, offset - start);
                }
                start += dl.size(e);
            }
            None
        }
        _ => None,
    }
}

/// The type of the slot's part at `index`
fn part_type<'s, 'a>(slot: &'s DestructurableMemorySlot<'a>, index: &Attribute<'a>) -> Option<&'s Type<'a>> {
    slot.subelements.iter().find(|(k, _)| k == index).map(|(_, t)| t)
}

/// The subslot at `index`
fn subslot<'s, 'a>(subslots: &'s [(Attribute<'a>, MemorySlot<'a>)], index: &Attribute<'a>) -> Option<&'s MemorySlot<'a>> {
    subslots.iter().find(|(k, _)| k == index).map(|(_, s)| s)
}

fn use_index<'a>(used: &mut Vec<Attribute<'a>>, index: Attribute<'a>) {
    if !used.contains(&index) {
        used.push(index);
    }
}

/// `!llvm.array<n x i8>`: what is left of a part from a byte offset in it
fn bytes(n: u64) -> Type<'static> {
    LlvmType::array(n, Type::int(8))
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAllocationOpInterface<'a, O> for llvm::AllocaOp<'a> {
    /// Its memory, where it allocates one element of a destructurable type
    fn get_destructurable_slots(ssa: &SSA<'a, O>, op: OpId, _: &DataLayout) -> Vec<DestructurableMemorySlot<'a>> {
        let slot = || {
            let a = ssa.get::<llvm::AllocaOp<'a>>(op)?;
            (const_of(ssa, llvm::AllocaOp::array_size(ssa, op)) == Some(1)).then_some(())?;
            let elem = type_attr(&a.elem_type)?;
            let subelements = crate::interfaces::get_subelement_index_map(&elem)?;
            Some(DestructurableMemorySlot { slot: MemorySlot { ptr: ssa.result(op, 0), elem }, subelements })
        };
        slot().into_iter().collect()
    }

    /// An `llvm.alloca` of each used part, of the alloca's array size, after it
    fn destructure(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], new_allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        rw.set_after(op);
        let n = llvm::AllocaOp::array_size(rw.ssa(), op);
        let n_ty = ty(rw, n);
        let loc = rw.ssa().loc(op).cloned();
        let mut out = Vec::new();
        for (at, _) in slot.subelements.iter().filter(|(at, _)| used.contains(at)) {
            let elem = crate::interfaces::get_type_at_index(&slot.slot.elem, at).expect("a used index is a part");
            let alloca = llvm::AllocaOp { elem_type: Attribute::Type(elem.clone()), ..Default::default() };
            let a = rw.create(alloca, llvm::AllocaOp::state(llvm::AllocaOpParts { array_size: n, array_size_ty: n_ty.clone(), res: LlvmType::ptr() }, Vec::new(), loc.clone()));
            new_allocators.push(a);
            out.push((at.clone(), MemorySlot { ptr: rw.ssa().result(a, 0), elem }));
        }
        out
    }

    /// The alloca erased
    fn handle_destructuring_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        rw.erase_op(op);
        None
    }
}

// llvm.load / llvm.store

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::LoadOp<'a> {
    /// It reads no more than the slot holds
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        llvm::LoadOp::addr(ssa, op) != slot.ptr || dl.size(ssa.value_type(ssa.result(op, 0))) <= dl.size(&slot.elem)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::StoreOp<'a> {
    /// It writes no more than the slot holds, and does not store the slot's pointer (it would
    /// escape: what reads it back may access more)
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let (value, addr) = (llvm::StoreOp::value(ssa, op), llvm::StoreOp::addr(ssa, op));
        value != slot.ptr && (addr != slot.ptr || dl.size(ssa.value_type(value)) <= dl.size(&slot.elem))
    }
}

/// A load or store of the slot, not volatile, accessing no more than the first part holds
fn load_store_can_rewire<'a>(volatile: bool, accessed: &Type<'a>, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, dl: &DataLayout) -> bool {
    let first = part(0);
    if volatile || !part_type(slot, &first).is_some_and(|t| dl.size(accessed) <= dl.size(t)) {
        return false;
    }
    use_index(used, first);
    true
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::LoadOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let volatile = ssa.get::<llvm::LoadOp<'a>>(op).is_none_or(|l| l.volatile_);
        load_store_can_rewire(volatile, ssa.value_type(ssa.result(op, 0)), slot, used, dl)
    }

    /// It reads the first part
    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], _: &DataLayout) -> Deletion {
        let ptr = subslot(subslots, &part(0)).expect("subslot 0").ptr;
        rw.set_operand(op, 0, ptr);
        Deletion::Keep
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::StoreOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let value = llvm::StoreOp::value(ssa, op);
        let volatile = ssa.get::<llvm::StoreOp<'a>>(op).is_none_or(|s| s.volatile_);
        value != slot.slot.ptr && load_store_can_rewire(volatile, ssa.value_type(value), slot, used, dl)
    }

    /// It writes the first part
    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], _: &DataLayout) -> Deletion {
        let ptr = subslot(subslots, &part(0)).expect("subslot 0").ptr;
        rw.set_operand(op, 1, ptr);
        Deletion::Keep
    }
}

// llvm.getelementptr

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::GEPOp<'a> {
    /// A GEP of the slot within it: what is left of the slot from there must be accessed safely
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, must_be_safe: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        if llvm::GEPOp::base(ssa, op) != slot.ptr {
            return true;
        }
        let size = dl.size(&slot.elem);
        let Some(offset) = gep_offset(ssa, op, dl).filter(|o| *o < size) else { return false };
        must_be_safe.push(MemorySlot { ptr: ssa.result(op, 0), elem: bytes(size - offset) });
        true
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::GEPOp<'a> {
    /// A GEP of constant indices into one part: what is left of the part from there must be
    /// accessed safely
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, must_be_safe: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let base = llvm::GEPOp::base(ssa, op);
        if base != slot.slot.ptr || !is_ptr(ssa.value_type(base)) {
            return false;
        }
        let Some((index, offset)) = subslot_access(ssa, op, &slot.slot, dl) else { return false };
        let at = part(index);
        let Some(size) = part_type(slot, &at).map(|t| dl.size(t)) else { return false };
        use_index(used, at);
        must_be_safe.push(MemorySlot { ptr: ssa.result(op, 0), elem: bytes(size - offset) });
        true
    }

    /// A GEP of bytes into the part in its place (its base where the offset is 0)
    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let (index, offset) = subslot_access(rw.ssa(), op, &slot.slot, dl).expect("checked by canRewire");
        let new = subslot(subslots, &part(index)).expect("a used part").ptr;
        let res = rw.ssa().result(op, 0);
        let (new_ty, res_ty) = (ty(rw, new), ty(rw, res));
        let to = if offset == 0 && new_ty == res_ty {
            new
        } else {
            let flags = rw.ssa().get::<llvm::GEPOp<'a>>(op).and_then(|g| g.no_wrap_flags.clone());
            let loc = rw.ssa().loc(op).cloned();
            let gep = llvm::GEPOp { raw_constant_indices: Attribute::dense_i32(&[offset]), elem_type: Attribute::Type(Type::int(8)), no_wrap_flags: flags, ..Default::default() };
            rw.put(gep, llvm::GEPOp::state(llvm::GEPOpParts { base: new, dynamic_indices: Vec::new(), base_ty: new_ty, dynamic_indices_ty: Vec::new(), res: res_ty }, Vec::new(), loc))
        };
        rw.replace_all_uses(res, to);
        Deletion::Delete
    }
}

// the memory intrinsics

/// Whether a memory intrinsic of `dst` and `len` writes only within the slot
/// (`definitelyWritesOnlyWithinSlot`)
fn writes_within(dst: ValueId, len: Option<u64>, slot: &MemorySlot<'_>, ptr_ty: &Type<'_>, dl: &DataLayout) -> bool {
    is_ptr(ptr_ty) && dst == slot.ptr && len.is_some_and(|l| l <= dl.size(&slot.elem))
}

/// Whether every part of the slot has an `i32` index (an LLVM aggregate's)
fn all_i32(slot: &DestructurableMemorySlot<'_>) -> bool {
    slot.subelements.iter().all(|(k, _)| matches!(k, Attribute::Int { ty: Some(t), .. } if *t == Type::int(32)))
}

/// A memset of an LLVM aggregate slot, not volatile, within it (`memsetCanRewire`)
fn memset_can_rewire(dst: ValueId, len: Option<u64>, volatile: bool, slot: &DestructurableMemorySlot<'_>, ptr_ty: &Type<'_>, dl: &DataLayout) -> bool {
    LlvmType::try_from(&slot.slot.elem).is_ok() && !volatile && crate::interfaces::get_subelement_index_map(&slot.slot.elem).is_some() && all_i32(slot) && writes_within(dst, len, &slot.slot, ptr_ty, dl)
}

/// A copy of the slot's whole size, not volatile; a copy out of the slot uses every part
/// (`memcpyCanRewire`)
fn copy_can_rewire<'a>(src: ValueId, len: Option<u64>, volatile: bool, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, dl: &DataLayout) -> bool {
    if volatile || crate::interfaces::get_subelement_index_map(&slot.slot.elem).is_none() || !all_i32(slot) || len != Some(dl.size(&slot.slot.elem)) {
        return false;
    }
    if src == slot.slot.ptr {
        slot.subelements.iter().for_each(|(k, _)| use_index(used, k.clone()));
    }
    true
}

/// What a memset of each part is made of
struct Memset<'a> {
    val: ValueId,
    len: u64,
    len_ty: Type<'a>,
    is_volatile: Attribute<'a>,
    inline: bool,
}

/// A memset of each part the memset covers, of the part's size or what is left (`memsetRewire`)
fn memset_rewire<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, m: Memset<'a>, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) {
    let packed = matches!(LlvmType::try_from(&slot.slot.elem), Ok(LlvmType::Struct { packed: true, .. }));
    let mut covered = 0u64;
    for (i, (_, elem)) in slot.subelements.iter().enumerate() {
        if !packed {
            covered = covered.next_multiple_of(dl.abi_align(elem));
        }
        if covered >= m.len {
            break;
        }
        if let Some(sub) = subslot(subslots, &part(i as u64)) {
            let n = (m.len - covered).min(dl.size(elem));
            let (ptr_ty, val_ty) = (ty(rw, sub.ptr), ty(rw, m.val));
            if m.inline {
                let op = llvm::MemsetInlineOp { len: int_attr(u128::from(n), &m.len_ty), is_volatile: m.is_volatile.clone(), ..Default::default() };
                rw.create(op, llvm::MemsetInlineOp::state(llvm::MemsetInlineOpParts { dst: sub.ptr, val: m.val, dst_ty: ptr_ty, val_ty }, Vec::new(), None));
            } else {
                let c = constant(rw, u128::from(n), &m.len_ty);
                let op = llvm::MemsetOp { is_volatile: m.is_volatile.clone(), ..Default::default() };
                rw.create(op, llvm::MemsetOp::state(llvm::MemsetOpParts { dst: sub.ptr, val: m.val, len: c, dst_ty: ptr_ty, val_ty, len_ty: m.len_ty.clone() }, Vec::new(), None));
            }
        }
        covered += dl.size(elem);
    }
}

/// Which copy the parts are copied with
#[derive(Clone, Copy, PartialEq, Eq)]
enum Copy {
    Memcpy,
    MemcpyInline,
    Memmove,
}

/// A copy of each part between its subslot and the same part of the other pointer (`memcpyRewire`)
fn copy_rewire<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, kind: Copy, dst: ValueId, src: ValueId, len_ty: Type<'a>, is_volatile: Attribute<'a>, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) {
    if subslots.is_empty() {
        return;
    }
    let is_dst = slot.slot.ptr == dst;
    let other = if is_dst { src } else { dst };
    let other_ty = ty(rw, other);
    let ptr = LlvmType::ptr();
    for i in 0..slot.subelements.len() as u64 {
        let Some(sub) = subslot(subslots, &part(i)) else { continue };
        let gep = llvm::GEPOp { raw_constant_indices: Attribute::dense_i32(&[0, i]), elem_type: Attribute::Type(slot.slot.elem.clone()), ..Default::default() };
        let in_other = rw.put(gep, llvm::GEPOp::state(llvm::GEPOpParts { base: other, dynamic_indices: Vec::new(), base_ty: other_ty.clone(), dynamic_indices_ty: Vec::new(), res: ptr.clone() }, Vec::new(), None));
        let (d, s) = if is_dst { (sub.ptr, in_other) } else { (in_other, sub.ptr) };
        let (dt, st) = (ty(rw, d), ty(rw, s));
        let n = dl.size(&sub.elem);
        match kind {
            Copy::MemcpyInline => {
                let op = llvm::MemcpyInlineOp { len: int_attr(u128::from(n), &len_ty), is_volatile: is_volatile.clone(), ..Default::default() };
                rw.create(op, llvm::MemcpyInlineOp::state(llvm::MemcpyInlineOpParts { dst: d, src: s, dst_ty: dt, src_ty: st }, Vec::new(), None));
            }
            Copy::Memcpy => {
                let c = constant(rw, u128::from(n), &len_ty);
                let op = llvm::MemcpyOp { is_volatile: is_volatile.clone(), ..Default::default() };
                rw.create(op, llvm::MemcpyOp::state(llvm::MemcpyOpParts { dst: d, src: s, len: c, dst_ty: dt, src_ty: st, len_ty: len_ty.clone() }, Vec::new(), None));
            }
            Copy::Memmove => {
                let c = constant(rw, u128::from(n), &len_ty);
                let op = llvm::MemmoveOp { is_volatile: is_volatile.clone(), ..Default::default() };
                rw.create(op, llvm::MemmoveOp::state(llvm::MemmoveOpParts { dst: d, src: s, len: c, dst_ty: dt, src_ty: st, len_ty: len_ty.clone() }, Vec::new(), None));
            }
        }
    }
}

/// The type of an integer attribute
fn int_type<'a>(a: &Attribute<'a>) -> Type<'a> {
    match a {
        Attribute::Int { ty: Some(t), .. } => t.clone(),
        _ => Type::int(64),
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::MemsetOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        writes_within(llvm::MemsetOp::dst(ssa, op), const_of(ssa, llvm::MemsetOp::len(ssa, op)), slot, ssa.value_type(slot.ptr), dl)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::MemsetOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, _: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemsetOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        memset_can_rewire(llvm::MemsetOp::dst(ssa, op), const_of(ssa, llvm::MemsetOp::len(ssa, op)), v, slot, ssa.value_type(slot.slot.ptr), dl)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let (val, len_v) = (llvm::MemsetOp::val(rw.ssa(), op), llvm::MemsetOp::len(rw.ssa(), op));
        let m = Memset {
            val,
            len: const_of(rw.ssa(), len_v).expect("a constant length"),
            len_ty: ty(rw, len_v),
            is_volatile: rw.ssa().get::<llvm::MemsetOp<'a>>(op).map(|m| m.is_volatile.clone()).unwrap_or(Attribute::Bool(false)),
            inline: false,
        };
        memset_rewire(rw, m, slot, subslots, dl);
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::MemsetInlineOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let len = ssa.get::<llvm::MemsetInlineOp<'a>>(op).and_then(|m| int_of(&m.len));
        writes_within(llvm::MemsetInlineOp::dst(ssa, op), len, slot, ssa.value_type(slot.ptr), dl)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::MemsetInlineOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, _: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let Some(m) = ssa.get::<llvm::MemsetInlineOp<'a>>(op) else { return false };
        memset_can_rewire(llvm::MemsetInlineOp::dst(ssa, op), int_of(&m.len), volatile(&m.is_volatile), slot, ssa.value_type(slot.slot.ptr), dl)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let val = llvm::MemsetInlineOp::val(rw.ssa(), op);
        let (len, is_volatile) = rw.ssa().get::<llvm::MemsetInlineOp<'a>>(op).map(|m| (m.len.clone(), m.is_volatile.clone())).expect("a memset.inline");
        let m = Memset { val, len: int_of(&len).expect("a constant length"), len_ty: int_type(&len), is_volatile, inline: true };
        memset_rewire(rw, m, slot, subslots, dl);
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::MemcpyOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        writes_within(llvm::MemcpyOp::dst(ssa, op), const_of(ssa, llvm::MemcpyOp::len(ssa, op)), slot, ssa.value_type(slot.ptr), dl)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::MemcpyOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemcpyOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        copy_can_rewire(llvm::MemcpyOp::src(ssa, op), const_of(ssa, llvm::MemcpyOp::len(ssa, op)), v, slot, used, dl)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let (dst, src, len) = (llvm::MemcpyOp::dst(rw.ssa(), op), llvm::MemcpyOp::src(rw.ssa(), op), llvm::MemcpyOp::len(rw.ssa(), op));
        let len_ty = ty(rw, len);
        let vol = rw.ssa().get::<llvm::MemcpyOp<'a>>(op).map(|m| m.is_volatile.clone()).unwrap_or(Attribute::Bool(false));
        copy_rewire(rw, Copy::Memcpy, dst, src, len_ty, vol, slot, subslots, dl);
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::MemcpyInlineOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let len = ssa.get::<llvm::MemcpyInlineOp<'a>>(op).and_then(|m| int_of(&m.len));
        writes_within(llvm::MemcpyInlineOp::dst(ssa, op), len, slot, ssa.value_type(slot.ptr), dl)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::MemcpyInlineOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let Some(m) = ssa.get::<llvm::MemcpyInlineOp<'a>>(op) else { return false };
        copy_can_rewire(llvm::MemcpyInlineOp::src(ssa, op), int_of(&m.len), volatile(&m.is_volatile), slot, used, dl)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let (dst, src) = (llvm::MemcpyInlineOp::dst(rw.ssa(), op), llvm::MemcpyInlineOp::src(rw.ssa(), op));
        let (len, vol) = rw.ssa().get::<llvm::MemcpyInlineOp<'a>>(op).map(|m| (m.len.clone(), m.is_volatile.clone())).expect("a memcpy.inline");
        copy_rewire(rw, Copy::MemcpyInline, dst, src, int_type(&len), vol, slot, subslots, dl);
        Deletion::Delete
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::SafeMemorySlotAccessOpInterface<'a, O> for llvm::MemmoveOp<'a> {
    fn ensure_only_safe_accesses(ssa: &SSA<'a, O>, op: OpId, slot: &MemorySlot<'a>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        writes_within(llvm::MemmoveOp::dst(ssa, op), const_of(ssa, llvm::MemmoveOp::len(ssa, op)), slot, ssa.value_type(slot.ptr), dl)
    }
}

impl<'a, O: LlvmSlotsRegistry<'a>> crate::interfaces::DestructurableAccessorOpInterface<'a, O> for llvm::MemmoveOp<'a> {
    fn can_rewire(ssa: &SSA<'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &mut Vec<Attribute<'a>>, _: &mut Vec<MemorySlot<'a>>, dl: &DataLayout) -> bool {
        let v = ssa.get::<llvm::MemmoveOp<'a>>(op).is_none_or(|m| volatile(&m.is_volatile));
        copy_can_rewire(llvm::MemmoveOp::src(ssa, op), const_of(ssa, llvm::MemmoveOp::len(ssa, op)), v, slot, used, dl)
    }

    fn rewire(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, subslots: &[(Attribute<'a>, MemorySlot<'a>)], dl: &DataLayout) -> Deletion {
        let (dst, src, len) = (llvm::MemmoveOp::dst(rw.ssa(), op), llvm::MemmoveOp::src(rw.ssa(), op), llvm::MemmoveOp::len(rw.ssa(), op));
        let len_ty = ty(rw, len);
        let vol = rw.ssa().get::<llvm::MemmoveOp<'a>>(op).map(|m| m.is_volatile.clone()).unwrap_or(Attribute::Bool(false));
        copy_rewire(rw, Copy::Memmove, dst, src, len_ty, vol, slot, subslots, dl);
        Deletion::Delete
    }
}
