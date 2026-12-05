//! The memory slot interfaces of `test`'s mem2reg and sroa ops, as upstream's `TestOpDefs.cpp`
//! implements them: `test.multi_slot_alloca` allocates a slot per result (its default value a
//! `test.constant` 42); the aliases pass a slot through (casting where the types differ);
//! `test.slot_tracker` marks each value a load it depends on was replaced with.

use mlircontext::{Attribute, Contains, OpId, OperationState, Type, Use, ValueId, SSA};
use mlirformat::builtin::{UnrealizedConversionCast, UnrealizedConversionCastParts};
use mlirformat::{Deletion, DestructurableMemorySlot, MemorySlot, Operand};
use mlirpass::{get_subelement_index_map, DataLayout, DestructurableAllocationOpInterface, PromotableAliaserInterface, PromotableAllocationOpInterface, PromotableOpInterface, Rewriter};

use super::test::{TestMultiSlotAlloca, TestMultiSlotAllocaParts, TestOpConstant, TestOpConstantParts, TestPartialAlias, TestSlotTracker, TestTrackedValue, TestTrackedValueParts, TestTransparentAlias, TestTransparentCastAlias, TestTransparentDualAlias};

/// The element type of memref `ty`
fn elem<'a>(ty: &Type<'a>) -> Type<'a> {
    match ty {
        Type::Shaped(s) => (*s.elem).clone(),
        t => t.clone(),
    }
}

/// The slot of each value of `vs`
fn slots<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, vs: &[ValueId]) -> Vec<MemorySlot<'a>> {
    vs.iter().map(|v| MemorySlot { ptr: *v, elem: elem(ssa.value_type(*v)) }).collect()
}

/// `createNewMultiAllocaWithoutSlot`: the alloca made again without the result `ptr` (gone where
/// it was its only one)
fn without_slot<'a, O: mlirformat::Registry<'a> + Contains<TestMultiSlotAlloca<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, ptr: ValueId) -> Option<OpId> {
    let results = rw.ssa().results(op).to_vec();
    if results.len() == 1 {
        rw.erase_op(op);
        return None;
    }
    let remaining: Vec<ValueId> = results.into_iter().filter(|r| *r != ptr).collect();
    let types = remaining.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let loc = rw.ssa().loc(op).cloned();
    rw.set_before(op);
    let made = rw.create(TestMultiSlotAlloca::default(), TestMultiSlotAlloca::state(TestMultiSlotAllocaParts { results: types }, Vec::new(), loc));
    let new_results = rw.ssa().results(made).to_vec();
    for (old, new) in remaining.into_iter().zip(new_results) {
        rw.replace_all_uses(old, new);
    }
    rw.erase_op(op);
    Some(made)
}

impl<'a, O: mlirformat::Registry<'a> + Contains<TestMultiSlotAlloca<'a>> + Contains<TestOpConstant<'a>>> PromotableAllocationOpInterface<'a, O> for TestMultiSlotAlloca<'a> {
    fn get_promotable_slots(ssa: &SSA<'a, O>, op: OpId) -> Vec<MemorySlot<'a>> {
        slots(ssa, ssa.results(op))
    }

    /// A `test.constant` 42 of the slot's type
    fn get_default_value(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>) -> ValueId {
        let loc = rw.ssa().loc(op).cloned();
        let value = Attribute::Int { lit: "42".into(), ty: Some(Type::int(32)) };
        rw.put(TestOpConstant { value, ..Default::default() }, TestOpConstant::state(TestOpConstantParts { result: slot.elem.clone() }, Vec::new(), loc))
    }

    fn handle_promotion_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &MemorySlot<'a>, default: Option<ValueId>) -> Option<OpId> {
        if let Some(d) = default.filter(|d| rw.ssa().uses(*d).is_empty()).and_then(|d| rw.ssa().defining_op(d)) {
            rw.erase_op(d);
        }
        without_slot(rw, op, slot.ptr)
    }
}

impl<'a, O: mlirformat::Registry<'a> + Contains<TestMultiSlotAlloca<'a>>> DestructurableAllocationOpInterface<'a, O> for TestMultiSlotAlloca<'a> {
    /// Each result of a destructurable memref type
    fn get_destructurable_slots(ssa: &SSA<'a, O>, op: OpId, _: &DataLayout) -> Vec<DestructurableMemorySlot<'a>> {
        let slot = |r: &ValueId| {
            let ty = ssa.value_type(*r).clone();
            get_subelement_index_map(&ty).map(|subelements| DestructurableMemorySlot { slot: MemorySlot { ptr: *r, elem: ty }, subelements })
        };
        ssa.results(op).iter().filter_map(slot).collect()
    }

    /// A `test.multi_slot_alloca` of a memref of rank 0 per index used, after the op
    fn destructure(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>], new_allocators: &mut Vec<OpId>) -> Vec<(Attribute<'a>, MemorySlot<'a>)> {
        rw.set_after(op);
        let loc = rw.ssa().loc(op).cloned();
        let mut out = Vec::new();
        for index in used {
            let Some((_, elem)) = slot.subelements.iter().find(|(i, _)| i == index) else { continue };
            let ty = Type::Shaped(Box::new(mlircontext::Shaped { kind: mlircontext::ShapedKind::MemRef, shape: Some(Vec::new()), elem: elem.clone().into(), extras: Vec::new() }));
            let made = rw.create(TestMultiSlotAlloca::default(), TestMultiSlotAlloca::state(TestMultiSlotAllocaParts { results: vec![ty] }, Vec::new(), loc.clone()));
            new_allocators.push(made);
            out.push((index.clone(), MemorySlot { ptr: rw.ssa().result(made, 0), elem: elem.clone() }));
        }
        out
    }

    fn handle_destructuring_complete(rw: &mut Rewriter<'_, 'a, O>, op: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        without_slot(rw, op, slot.slot.ptr)
    }
}

/// Every use of the results of `op`
fn result_uses<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<Use> {
    ssa.results(op).iter().flat_map(|r| ssa.uses(*r).iter().copied()).collect()
}

/// `builtin.unrealized_conversion_cast` of `inputs` to `ty`, before `op`
fn cast<'a, O: mlirformat::Registry<'a> + Contains<UnrealizedConversionCast<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, inputs: Vec<ValueId>, ty: Type<'a>) -> ValueId {
    let input_types = inputs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    let loc = rw.ssa().loc(op).cloned();
    let parts = UnrealizedConversionCastParts { inputs, input_types, outputs: vec![ty] };
    rw.put(UnrealizedConversionCast::default(), UnrealizedConversionCast::state(parts, Vec::new(), loc))
}

/// `value` as type `ty`: itself where it has it, else cast
fn as_type<'a, O: mlirformat::Registry<'a> + Contains<UnrealizedConversionCast<'a>>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, value: ValueId, ty: &Type<'a>) -> ValueId {
    if rw.ssa().value_type(value) == ty {
        return value;
    }
    cast(rw, op, vec![value], ty.clone())
}

/// The slots of the results of an alias of its source (none of another operand)
fn aliases<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, operand: Operand) -> Vec<MemorySlot<'a>> {
    if operand.1 != 0 {
        return Vec::new();
    }
    slots(ssa, ssa.results(op))
}

// ---- the aliases: their uses are blocking, they go ----

impl<'a, O: mlirformat::Registry<'a>> PromotableOpInterface<'a, O> for TestTransparentAlias<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new_blocking: &mut Vec<Use>, _: &DataLayout) -> bool {
        new_blocking.extend(result_uses(ssa, op));
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: mlirformat::Registry<'a>> PromotableAliaserInterface<'a, O> for TestTransparentAlias<'a> {
    fn get_promotable_slot_aliases(ssa: &SSA<'a, O>, op: OpId, operand: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        aliases(ssa, op, operand)
    }

    fn project_to_alias(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId) -> ValueId {
        value
    }

    fn project_to_slot(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, _: ValueId) -> ValueId {
        value
    }
}

impl<'a, O: mlirformat::Registry<'a>> PromotableOpInterface<'a, O> for TestTransparentCastAlias<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new_blocking: &mut Vec<Use>, _: &DataLayout) -> bool {
        new_blocking.extend(result_uses(ssa, op));
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: mlirformat::Registry<'a> + Contains<UnrealizedConversionCast<'a>>> PromotableAliaserInterface<'a, O> for TestTransparentCastAlias<'a> {
    fn get_promotable_slot_aliases(ssa: &SSA<'a, O>, op: OpId, operand: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        aliases(ssa, op, operand)
    }

    fn project_to_alias(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
        as_type(rw, op, value, &alias.elem)
    }

    fn project_to_slot(rw: &mut Rewriter<'_, 'a, O>, op: OpId, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, _: ValueId) -> ValueId {
        as_type(rw, op, value, &parent.elem)
    }
}

impl<'a, O: mlirformat::Registry<'a>> PromotableOpInterface<'a, O> for TestTransparentDualAlias<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new_blocking: &mut Vec<Use>, _: &DataLayout) -> bool {
        new_blocking.extend(result_uses(ssa, op));
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: mlirformat::Registry<'a> + Contains<UnrealizedConversionCast<'a>>> PromotableAliaserInterface<'a, O> for TestTransparentDualAlias<'a> {
    fn get_promotable_slot_aliases(ssa: &SSA<'a, O>, op: OpId, operand: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        aliases(ssa, op, operand)
    }

    fn project_to_alias(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
        as_type(rw, op, value, &alias.elem)
    }

    fn project_to_slot(rw: &mut Rewriter<'_, 'a, O>, op: OpId, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, _: ValueId) -> ValueId {
        as_type(rw, op, value, &parent.elem)
    }
}

impl<'a, O: mlirformat::Registry<'a>> PromotableOpInterface<'a, O> for TestPartialAlias<'a> {
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, _: &[Use], new_blocking: &mut Vec<Use>, _: &DataLayout) -> bool {
        new_blocking.extend(result_uses(ssa, op));
        true
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }
}

impl<'a, O: mlirformat::Registry<'a> + Contains<UnrealizedConversionCast<'a>>> PromotableAliaserInterface<'a, O> for TestPartialAlias<'a> {
    fn get_promotable_slot_aliases(ssa: &SSA<'a, O>, op: OpId, operand: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        aliases(ssa, op, operand)
    }

    /// The sub-value extracted: a cast of one input
    fn project_to_alias(rw: &mut Rewriter<'_, 'a, O>, op: OpId, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
        cast(rw, op, vec![value], alias.elem.clone())
    }

    /// The sub-value inserted into the reaching definition: a cast of both
    fn project_to_slot(rw: &mut Rewriter<'_, 'a, O>, op: OpId, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, reaching: ValueId) -> ValueId {
        cast(rw, op, vec![value, reaching], parent.elem.clone())
    }
}

// ---- test.slot_tracker ----

impl<'a, O: mlirformat::Registry<'a> + Contains<TestSlotTracker<'a>> + Contains<TestTrackedValue<'a>>> PromotableOpInterface<'a, O> for TestSlotTracker<'a> {
    /// Its one use of the slot, as its source
    fn can_uses_be_removed(ssa: &SSA<'a, O>, op: OpId, blocking: &[Use], _: &mut Vec<Use>, _: &DataLayout) -> bool {
        matches!(blocking, [u] if ssa.operands(u.op)[u.index as usize] == TestSlotTracker::source(ssa, op))
    }

    fn remove_blocking_uses(_: &mut Rewriter<'_, 'a, O>, _: OpId, _: &[Use]) -> Deletion {
        Deletion::Delete
    }

    fn requires_replaced_values(_: &SSA<'a, O>, _: OpId) -> bool {
        true
    }

    /// A `test.tracked_value` of its name after each definition
    fn visit_replaced_values(rw: &mut Rewriter<'_, 'a, O>, op: OpId, replaced: &[(OpId, ValueId)]) {
        let Some(name) = rw.ssa().get::<TestSlotTracker<'a>>(op).map(|t| t.name.clone()) else { return };
        let loc = rw.ssa().loc(op).cloned();
        for &(def, value) in replaced {
            rw.set_after(def);
            let value_ty = rw.ssa().value_type(value).clone();
            let new: OperationState<'a> = TestTrackedValue::state(TestTrackedValueParts { value, value_ty }, Vec::new(), loc.clone());
            rw.create(TestTrackedValue { name: name.clone(), ..Default::default() }, new);
        }
    }
}
