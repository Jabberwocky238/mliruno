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
use mlirformat::{Deletion, MemorySlot};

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

fn bitcast<'a, O: LlvmSlotsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, v: ValueId, to: &Type<'a>) -> ValueId {
    let from = ty(rw, v);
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

impl<'a, O: LlvmSlotsRegistry<'a> + Contains<llvm::GEPOp<'a>>> PromotableOpInterface<'a, O> for llvm::GEPOp<'a> {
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
