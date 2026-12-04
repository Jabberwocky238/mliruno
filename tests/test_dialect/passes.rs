//! The interfaces the `test` dialect's ops implement in C++ (TestOpDefs.cpp, TestDialect.cpp),
//! for mlirpass's IR (`BodyCx`): beside the op structs, as the orphan rule asks, behind the
//! `passes` feature so that the dialect alone needs nothing above mlirformat.

use mlirformat::interfaces::call_interfaces::{ArgAndResultAttrsOpInterface, CallOpInterface, CallableOpInterface};
use mlirformat::interfaces::control_flow_interfaces::{BranchOpInterface, RegionBranchOpInterface, RegionBranchTerminatorOpInterface};
use mlirformat::interfaces::destination_style_op_interface::DestinationStyleOpInterface;
use mlirformat::interfaces::infer_int_range_interface::InferIntRangeInterface;
use mlirformat::interfaces::memory_slot_interfaces::{DestructurableAllocationOpInterface, PromotableAliaserInterface, PromotableAllocationOpInterface, PromotableOpInterface};
use mlirformat::interfaces::side_effect_interfaces::{ConditionallySpeculatable, MemoryEffectOpInterface};
use mlirformat::interfaces::types::{Callable, ConstantIntRanges, Deletion, DestructurableMemorySlot, EffectInstance, IntegerValueRange, InvocationBounds, MemorySlot, Operand, Point, Resource, Speculatability, Succ, SuccessorOperands};
use mlirformat::interfaces::Implementations;
use mlirformat::{ApInt, Attribute, BlockId, Const, EffectKind, OpId, RegionId, Trait, Type, ValueId};
extern crate alloc;

use mlirformat::func;
use mlirpass::{forward_all_terminator, region_branch_defaults, Body, BodyCx, Dialect, PatternSet, Rewriter};

use crate::test_ops::RegionIfOp;
use crate::test::{AnyCondOp, ConditionallySpeculatableOp, FoldToCallOp, RegionIfYieldOp, FunctionalRegionOp, SideEffectOp, TestBranchOp, TestCallOnDeviceOp, TestCallOp, TestDestinationStyleOp, TestMultiSlotAlloca, TestOpConstant, TestPartialAlias, TestSlotTracker, TestTrackedValue, TestTransparentAlias, TestTransparentCastAlias, TestTransparentDualAlias, TestReflectBoundsOp, TestWithBoundsOp};

/// The op interfaces of the `test` dialect's ops
pub struct TestInterfaces;

impl Dialect for TestInterfaces {
    fn namespace(&self) -> &str {
        "test"
    }

    fn implement(&self, i: &mut Implementations) {
        mlirformat::implement!(i, BodyCx, TestCallOp: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, TestCallOnDeviceOp: ArgAndResultAttrsOpInterface, CallOpInterface);
        mlirformat::implement!(i, BodyCx, FunctionalRegionOp: ArgAndResultAttrsOpInterface, CallableOpInterface);
        mlirformat::implement!(i, BodyCx, TestBranchOp: BranchOpInterface);
        mlirformat::implement!(i, BodyCx, SideEffectOp: MemoryEffectOpInterface);
        mlirformat::implement!(i, BodyCx, ConditionallySpeculatableOp: ConditionallySpeculatable);
        mlirformat::implement!(i, BodyCx, TestWithBoundsOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, TestReflectBoundsOp: InferIntRangeInterface);
        mlirformat::implement!(i, BodyCx, RegionIfOp: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, AnyCondOp: RegionBranchOpInterface);
        mlirformat::implement!(i, BodyCx, TestDestinationStyleOp: DestinationStyleOpInterface);
        mlirformat::implement!(i, BodyCx, TestMultiSlotAlloca: PromotableAllocationOpInterface, DestructurableAllocationOpInterface);
        mlirformat::implement!(i, BodyCx, TestTransparentAlias: PromotableAliaserInterface, PromotableOpInterface);
        mlirformat::implement!(i, BodyCx, TestTransparentCastAlias: PromotableAliaserInterface, PromotableOpInterface);
        mlirformat::implement!(i, BodyCx, TestTransparentDualAlias: PromotableAliaserInterface, PromotableOpInterface);
        mlirformat::implement!(i, BodyCx, TestPartialAlias: PromotableAliaserInterface, PromotableOpInterface);
        mlirformat::implement!(i, BodyCx, TestSlotTracker: PromotableOpInterface);
        mlirformat::implement!(i, BodyCx, RegionIfYieldOp: RegionBranchTerminatorOpInterface);
    }

    /// `TestMemRefElementType` implements `MemRefElementTypeInterface`
    fn memref_element(&self, t: &mlirformat::Extended<'_>) -> bool {
        t.name == "test.memref_element"
    }

    fn canonicalization_patterns(&self, set: &mut PatternSet) {
        TestCanon::patterns(set);
    }

    /// `TestReflectBoundsOp::inferResultRanges`: the range of its operand its `umin`, `umax`,
    /// `smin` and `smax`, unsigned and signed where its type is an integer type
    fn int_ranges_inferred<'a>(&self, b: &mut Body<'a>, op: OpId, args: &[IntegerValueRange]) {
        let Some(Some(range)) = args.first().map(|a| a.0.clone()) else { return };
        let Some(r) = b[op].typed_mut::<TestReflectBoundsOp>() else { return };
        let (uty, sty) = match r.result.element_type() {
            Type::Integer { width, .. } => (Type::Integer { signedness: mlirformat::Signedness::Unsigned, width: *width }, Type::Integer { signedness: mlirformat::Signedness::Signed, width: *width }),
            t => (t.clone(), t.clone()),
        };
        let unsigned = |v: ApInt, t: &Type<'a>| Attribute::integer(if matches!(t, Type::Integer { signedness: mlirformat::Signedness::Unsigned, .. }) { v.unsigned() as i128 } else { v.signed() }, t.clone());
        r.umin = Some(unsigned(range.umin, &uty));
        r.umax = Some(unsigned(range.umax, &uty));
        r.smin = Some(Attribute::integer(range.smin.signed(), sty.clone()));
        r.smax = Some(Attribute::integer(range.smax.signed(), sty));
    }
}

/// `arg_attrs` and `res_attrs` held in the op's fields
macro_rules! arg_and_result_attrs {
    ($($op:ident: $args:expr, $res:expr;)+) => {$(
        impl<'a> ArgAndResultAttrsOpInterface<'a, BodyCx> for $op<'a> {
            fn get_arg_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
                $args(self).unwrap_or_else(|| Attribute::Array(Vec::new()))
            }

            fn get_res_attrs_attr(&self, _: &Body<'a>, _: OpId) -> Attribute<'a> {
                $res(self).unwrap_or_else(|| Attribute::Array(Vec::new()))
            }

            fn set_arg_attrs_attr(&mut self, _: Attribute<'a>) {}

            fn set_res_attrs_attr(&mut self, _: Attribute<'a>) {}

            fn remove_arg_attrs_attr(&self, b: &Body<'a>, op: OpId) -> Attribute<'a> {
                self.get_arg_attrs_attr(b, op)
            }

            fn remove_res_attrs_attr(&self, b: &Body<'a>, op: OpId) -> Attribute<'a> {
                self.get_res_attrs_attr(b, op)
            }
        }
    )+};
}

arg_and_result_attrs! {
    TestCallOp: |_: &TestCallOp<'a>| None, |_: &TestCallOp<'a>| None;
    TestCallOnDeviceOp: |o: &TestCallOnDeviceOp<'a>| o.arg_attrs.clone(), |o: &TestCallOnDeviceOp<'a>| o.res_attrs.clone();
    FunctionalRegionOp: |o: &FunctionalRegionOp<'a>| o.arg_attrs.clone(), |o: &FunctionalRegionOp<'a>| o.res_attrs.clone();
}

/// The callee symbol `callee` names, looked up from the nearest symbol table above `op`
fn resolve_symbol<'a>(b: &Body<'a>, op: OpId, callee: &Attribute<'a>) -> Option<OpId> {
    let Attribute::SymbolRef(path) = callee else { return None };
    b.lookup_nearest(op, path)
}

impl<'a> CallOpInterface<'a, BodyCx> for TestCallOp<'a> {
    fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
        mlirpass::symbol_callee(&self.callee).unwrap_or(Callable::Symbol(Vec::new()))
    }

    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Symbol(path) = callee {
            self.callee = Attribute::SymbolRef(path.into());
        }
    }

    fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
        self.operands.clone()
    }

    fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        (0..self.operands.len()).map(|i| (op, i)).collect()
    }

    fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        resolve_symbol(b, op, &self.callee)
    }

    fn resolve_callable(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        resolve_symbol(b, op, &self.callee)
    }
}

/// `TestCallOnDeviceOp`: its forwarded operands are the callee's arguments, the device operand
/// is not
impl<'a> CallOpInterface<'a, BodyCx> for TestCallOnDeviceOp<'a> {
    fn get_callable_for_callee(&self, _: &Body<'a>, _: OpId) -> Callable<'a> {
        mlirpass::symbol_callee(&self.callee).unwrap_or(Callable::Symbol(Vec::new()))
    }

    fn set_callee_from_callable(&mut self, callee: Callable<'a>) {
        if let Callable::Symbol(path) = callee {
            self.callee = Attribute::SymbolRef(path.into());
        }
    }

    fn get_arg_operands(&self, _: &Body<'a>, _: OpId) -> Vec<ValueId> {
        self.forwarded_operands.clone()
    }

    fn get_arg_operands_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        (0..self.forwarded_operands.len()).map(|i| (op, i)).collect()
    }

    fn resolve_callable_in_table(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        resolve_symbol(b, op, &self.callee)
    }

    fn resolve_callable(&self, b: &Body<'a>, op: OpId) -> Option<OpId> {
        resolve_symbol(b, op, &self.callee)
    }
}

/// `FunctionalRegionOp`: its region is callable, of the arguments its entry block takes and the
/// results its function type says
impl<'a> CallableOpInterface<'a, BodyCx> for FunctionalRegionOp<'a> {
    fn get_callable_region(&self, _: &Body<'a>, _: OpId) -> Option<RegionId> {
        Some(self.body)
    }

    fn get_argument_types(&self, b: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        b[self.body].blocks.first().map(|e| b[*e].args.iter().map(|a| b[*a].ty.clone()).collect()).unwrap_or_default()
    }

    fn get_result_types(&self, _: &Body<'a>, _: OpId) -> Vec<Type<'a>> {
        match &self.result {
            Type::Function(f) => f.results.to_vec(),
            _ => Vec::new(),
        }
    }
}

impl<'a> BranchOpInterface<'a, BodyCx> for TestBranchOp<'a> {
    fn get_successor_operands(&self, _: &Body<'a>, _: OpId, _: u32) -> SuccessorOperands<'a> {
        mlirpass::group_successor(self, 0)
    }

    fn get_successor_block_argument(&self, b: &Body<'a>, op: OpId, operand_index: u32) -> Option<ValueId> {
        mlirpass::successor_block_argument(self, b, op, operand_index)
    }

    fn get_successor_for_operands(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Option<BlockId> {
        Some(self.target)
    }

    fn are_types_compatible(&self, _: &Body<'a>, _: OpId, lhs: Type<'a>, rhs: Type<'a>) -> bool {
        lhs == rhs
    }
}

/// `SideEffectOp`: the effects its `effects` attribute lists, each a dictionary of `effect`
/// (`allocate`, `free`, `read`, `write`), a resource key and what it is on (`on_result`)
impl<'a> MemoryEffectOpInterface<'a, BodyCx> for SideEffectOp<'a> {
    fn get_effects(&self, b: &Body<'a>, op: OpId) -> Vec<EffectInstance> {
        let Some(Attribute::Array(effects)) = b[op].get("effects") else { return Vec::new() };
        effects
            .iter()
            .filter_map(|e| {
                let Attribute::Dict(d) = e else { return None };
                let has = |k: &str| d.iter().any(|a| a.name == k);
                let kind = match d.iter().find(|a| a.name == "effect").and_then(|a| a.value.as_ref()) {
                    Some(Attribute::Str { lit, .. }) => match &**lit {
                        "allocate" => EffectKind::Allocate,
                        "free" => EffectKind::Free,
                        "read" => EffectKind::Read,
                        "write" => EffectKind::Write,
                        _ => return None,
                    },
                    _ => return None,
                };
                let resource = if has("test_resource") {
                    Resource::Test
                } else if has("test_nonaddressable_resource") {
                    Resource::TestNonAddressable
                } else if has("test_nonaddressable_resource_a") {
                    Resource::TestNonAddressableA
                } else if has("test_nonaddressable_resource_b") {
                    Resource::TestNonAddressableB
                } else {
                    Resource::Default
                };
                let value = has("on_result").then(|| b[op].results[0]);
                Some(EffectInstance { kind, value, resource })
            })
            .collect()
    }
}

/// `ConditionallySpeculatableOp`: speculatable when its input is a constant
impl<'a> ConditionallySpeculatable<'a, BodyCx> for ConditionallySpeculatableOp<'a> {
    fn get_speculatability(&self, b: &Body<'a>, _: OpId) -> Speculatability {
        match b.def_op(self.input) {
            Some(d) if b.has(d, Trait::ConstantLike) => Speculatability::Speculatable,
            _ => Speculatability::NotSpeculatable,
        }
    }
}

/// `TestWithBoundsOp`: its result in the bounds its attributes give
impl<'a> InferIntRangeInterface<'a, BodyCx> for TestWithBoundsOp<'a> {
    fn infer_result_ranges(&self, b: &Body<'a>, op: OpId, _: &[ConstantIntRanges], set: &mut dyn FnMut(ValueId, ConstantIntRanges)) {
        let width = match &self.fake_val {
            Type::Integer { width, .. } => *width,
            _ => 64,
        };
        let at = |a: &Attribute<'a>| ApInt::new(width, Const::try_from(a).ok().and_then(|c| c.as_int()).map_or(0, |i| i.signed()));
        set(b[op].results[0], ConstantIntRanges { umin: at(&self.umin), umax: at(&self.umax), smin: at(&self.smin), smax: at(&self.smax) });
    }

    fn infer_result_ranges_from_optional(&self, b: &Body<'a>, op: OpId, args: &[IntegerValueRange], set: &mut dyn FnMut(ValueId, IntegerValueRange)) {
        let args: Vec<ConstantIntRanges> = args.iter().filter_map(|a| a.0.clone()).collect();
        self.infer_result_ranges(b, op, &args, &mut |v, r| set(v, IntegerValueRange(Some(r))));
    }
}

/// `TestReflectBoundsOp`: its result in the range of its operand
impl<'a> InferIntRangeInterface<'a, BodyCx> for TestReflectBoundsOp<'a> {
    fn infer_result_ranges(&self, b: &Body<'a>, op: OpId, args: &[ConstantIntRanges], set: &mut dyn FnMut(ValueId, ConstantIntRanges)) {
        if let Some(r) = args.first() {
            set(b[op].results[0], r.clone());
        }
    }

    mlirpass::int_range_from_known!();
}

/// `RegionIfOp`: from the op into its then or else region, both into its join region, the join
/// region back to the op; its operands go to the then and else regions' arguments
impl<'a> RegionBranchOpInterface<'a, BodyCx> for RegionIfOp<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        self.operand.clone()
    }

    fn get_successor_regions(&self, b: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        let Point::Terminator(t) = point else { return vec![Succ::Region(0), Succ::Region(1)] };
        let region = b[t].parent.and_then(|blk| b[blk].parent);
        if region == Some(self.join_region) { vec![Succ::Parent] } else { vec![Succ::Region(2)] }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        match successor {
            Succ::Region(r) => b.region_args(op, r as usize, 0),
            Succ::Parent => b[op].results.to_vec(),
        }
    }

    /// Each region runs at most once
    fn get_region_invocation_bounds(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        vec![InvocationBounds { lower: 0, upper: Some(1) }; 3]
    }

    region_branch_defaults!(but_bounds);
}

/// `AnyCondOp`: from the op into its region, from the region out of the op; its region runs once
impl<'a> RegionBranchOpInterface<'a, BodyCx> for AnyCondOp<'a> {
    fn get_entry_successor_operands(&self, _: &Body<'a>, _: OpId, _: Succ) -> Vec<ValueId> {
        Vec::new()
    }

    fn get_successor_regions(&self, _: &Body<'a>, _: OpId, point: Point) -> Vec<Succ> {
        match point {
            Point::Parent => vec![Succ::Region(0)],
            Point::Terminator(_) => vec![Succ::Parent],
        }
    }

    fn get_successor_inputs(&self, b: &Body<'a>, op: OpId, successor: Succ) -> Vec<ValueId> {
        match successor {
            Succ::Region(_) => Vec::new(),
            Succ::Parent => b[op].results.to_vec(),
        }
    }

    fn get_region_invocation_bounds(&self, _: &Body<'a>, _: OpId, _: &[Option<Attribute<'a>>]) -> Vec<InvocationBounds> {
        vec![InvocationBounds { lower: 1, upper: Some(1) }]
    }

    region_branch_defaults!(but_bounds);
}

forward_all_terminator!(RegionIfYieldOp);

/// The `test` dialect's canonicalization patterns (TestPatterns.cpp)
pub struct TestCanon;

#[mlirpass::patterns]
impl TestCanon {
    /// `FoldToCallOpPattern`: `test.fold_to_call_op` is a `func.call` of its callee
    #[rewrite(FoldToCallOp)]
    fn fold_to_call<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, f: FoldToCallOp<'a>) -> bool {
        rw.replace_box(op, Box::new(func::Call { callee: f.callee, ..Default::default() }));
        true
    }
}

/// `TestDestinationStyleOp::getDpsInitsMutable`: its `outputs`, after its `inputs`
impl<'a> DestinationStyleOpInterface<'a, BodyCx> for TestDestinationStyleOp<'a> {
    fn get_dps_inits_mutable(&self, _: &Body<'a>, op: OpId) -> Vec<Operand> {
        (0..self.outputs.len()).map(|k| (op, self.inputs.len() + k)).collect()
    }
}

/// TestMultiSlotAlloca's: a slot for each memref result; `test.constant 42` its default; once
/// promoted, the op without the slot's result (none if it was the last)
impl<'a> PromotableAllocationOpInterface<'a, BodyCx> for TestMultiSlotAlloca<'a> {
    fn get_promotable_slots(&self, b: &Body<'a>, op: OpId) -> Vec<MemorySlot<'a>> {
        b[op].results.iter().filter_map(|r| match &b[*r].ty {
            Type::Shaped(s) => Some(MemorySlot { ptr: *r, elem: (*s.elem).clone() }),
            _ => None,
        }).collect()
    }

    fn get_default_value(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &MemorySlot<'a>) -> ValueId {
        let loc = rw.body[op].loc();
        let c = rw.emit(TestOpConstant { value: Attribute::of_int(42.into(), Type::int(32)), result: slot.elem.clone(), ..Default::default() });
        if loc.is_some() {
            rw.body[c].set_loc(loc);
        }
        rw.body[c].results[0]
    }

    fn handle_block_argument(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: &MemorySlot<'a>, _: ValueId) {}

    fn handle_promotion_complete(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &MemorySlot<'a>, default: ValueId) -> Option<OpId> {
        if rw.body[default].uses.is_empty()
            && let Some(d) = rw.body.def_op(default)
        {
            rw.erase_op(d);
        }
        self.without_slot(rw, op, slot.ptr)
    }
}

impl<'a> TestMultiSlotAlloca<'a> {
    /// createNewMultiAllocaWithoutSlot: `op` gone, or remade without the result `ptr`
    fn without_slot(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, ptr: ValueId) -> Option<OpId> {
        let results = rw.body[op].results.to_vec();
        if results.len() == 1 {
            rw.erase_op(op);
            return None;
        }
        let remaining: Vec<ValueId> = results.into_iter().filter(|r| *r != ptr).collect();
        let types = remaining.iter().map(|r| rw.body[*r].ty.clone()).collect();
        let loc = rw.body[op].loc();
        let saved = rw.ip;
        rw.set_before(op);
        let new = rw.emit(TestMultiSlotAlloca { results: types, ..Default::default() });
        rw.ip = saved;
        if loc.is_some() {
            rw.body[new].set_loc(loc);
        }
        for (old, new) in remaining.into_iter().zip(rw.body[new].results.to_vec()) {
            rw.replace_all_uses(old, new);
        }
        rw.erase_op(op);
        Some(new)
    }
}

/// A slot of each result whose memref type destructures; destructured into a single-element
/// `test.multi_slot_alloca` of each index used, after the op
impl<'a> DestructurableAllocationOpInterface<'a, BodyCx> for TestMultiSlotAlloca<'a> {
    fn get_destructurable_slots(&self, b: &Body<'a>, op: OpId) -> Vec<DestructurableMemorySlot<'a>> {
        let slot = |r: &ValueId| {
            let ty = b[*r].ty.clone();
            let subelements = b.type_subelements(&ty)?;
            Some(DestructurableMemorySlot { slot: MemorySlot { ptr: *r, elem: ty }, subelements })
        };
        b[op].results.iter().filter_map(slot).collect()
    }

    fn destructure(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>, used: &[Attribute<'a>]) -> (Vec<(Attribute<'a>, MemorySlot<'a>)>, Vec<OpId>) {
        let saved = rw.ip;
        rw.set_after(op);
        let loc = rw.body[op].loc();
        let mut allocators = Vec::new();
        let mut map = Vec::new();
        for index in used {
            let Some((_, elem)) = slot.subelements.iter().find(|(i, _)| i == index) else { continue };
            let ty = Type::Shaped(alloc::boxed::Box::new(mlirformat::Shaped { kind: mlirformat::ShapedKind::MemRef, shape: Some(Vec::new()), elem: elem.clone().into(), extras: Vec::new() }));
            let sub = rw.emit(TestMultiSlotAlloca { results: alloc::vec![ty], ..Default::default() });
            if loc.is_some() {
                rw.body[sub].set_loc(loc.clone());
            }
            allocators.push(sub);
            map.push((index.clone(), MemorySlot { ptr: rw.body[sub].results[0], elem: elem.clone() }));
        }
        rw.ip = saved;
        (map, allocators)
    }

    fn handle_destructuring_complete(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, slot: &DestructurableMemorySlot<'a>) -> Option<OpId> {
        self.without_slot(rw, op, slot.slot.ptr)
    }
}

/// A `builtin.unrealized_conversion_cast` of `inputs` to `ty` at `op`'s location
fn cast_at<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, inputs: Vec<ValueId>, ty: Type<'a>) -> ValueId {
    let input_types = inputs.iter().map(|v| rw.body[*v].ty.clone()).collect();
    let loc = rw.body[op].loc();
    let c = rw.emit(mlirformat::builtin::UnrealizedConversionCast { inputs, input_types, outputs: alloc::vec![ty], ..Default::default() });
    if loc.is_some() {
        rw.body[c].set_loc(loc);
    }
    rw.body[c].results[0]
}

/// The memref result `r` as a slot
fn memref_slot<'a>(b: &Body<'a>, r: ValueId) -> Option<MemorySlot<'a>> {
    match &b[r].ty {
        Type::Shaped(s) => Some(MemorySlot { ptr: r, elem: (*s.elem).clone() }),
        _ => None,
    }
}

/// The aliasing test ops: the uses of their results all block; once promoted they go
macro_rules! transparent_uses {
    ($($op:ident),+) => {$(
        impl<'a> PromotableOpInterface<'a, BodyCx> for $op<'a> {
            fn can_uses_be_removed(&self, b: &Body<'a>, op: OpId, _: &[Operand], _: &mlirpass::DataLayout) -> (bool, Vec<Operand>) {
                (true, b[op].results.iter().flat_map(|r| b[*r].uses.iter().map(|u| (u.op, u.index as usize))).collect())
            }

            fn remove_blocking_uses(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: &[Operand]) -> Deletion {
                Deletion::Delete
            }

            fn requires_replaced_values(&self, _: &Body<'a>, _: OpId) -> bool {
                false
            }

            fn visit_replaced_values(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: &[(OpId, ValueId)]) {}
        }
    )+};
}

transparent_uses!(TestTransparentAlias, TestTransparentCastAlias, TestTransparentDualAlias, TestPartialAlias);

/// The slot aliases of a single-result aliasing op, of its source alone
macro_rules! result_alias {
    ($($op:ident),+) => {$(
        impl<'a> $op<'a> {
            fn result_aliases(&self, b: &Body<'a>, op: OpId, pointer: Operand) -> Vec<MemorySlot<'a>> {
                if b[pointer.0].operands().get(pointer.1) != Some(&self.source) {
                    return Vec::new();
                }
                memref_slot(b, b[op].results[0]).into_iter().collect()
            }
        }
    )+};
}

result_alias!(TestTransparentAlias, TestTransparentCastAlias, TestPartialAlias);

/// TestTransparentAlias's: its result, holding the value as is
impl<'a> PromotableAliaserInterface<'a, BodyCx> for TestTransparentAlias<'a> {
    fn get_promotable_slot_aliases(&self, b: &Body<'a>, op: OpId, pointer: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        self.result_aliases(b, op, pointer)
    }

    fn project_slot_value_to_alias_value(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: Operand, _: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId) -> ValueId {
        value
    }

    fn project_alias_value_to_slot_value(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: Operand, _: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, _: ValueId) -> ValueId {
        value
    }
}

/// TestTransparentCastAlias's and TestTransparentDualAlias's: values cast between the types
macro_rules! cast_projections {
    () => {
        fn project_slot_value_to_alias_value(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Operand, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
            if rw.body[value].ty == alias.elem {
                return value;
            }
            cast_at(rw, op, alloc::vec![value], alias.elem.clone())
        }

        fn project_alias_value_to_slot_value(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Operand, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, _: ValueId) -> ValueId {
            if rw.body[value].ty == parent.elem {
                return value;
            }
            cast_at(rw, op, alloc::vec![value], parent.elem.clone())
        }
    };
}

impl<'a> PromotableAliaserInterface<'a, BodyCx> for TestTransparentCastAlias<'a> {
    fn get_promotable_slot_aliases(&self, b: &Body<'a>, op: OpId, pointer: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        self.result_aliases(b, op, pointer)
    }

    cast_projections!();
}

/// Both results, at their own signedness
impl<'a> PromotableAliaserInterface<'a, BodyCx> for TestTransparentDualAlias<'a> {
    fn get_promotable_slot_aliases(&self, b: &Body<'a>, op: OpId, pointer: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        if b[pointer.0].operands().get(pointer.1) != Some(&self.source) {
            return Vec::new();
        }
        b[op].results.iter().filter_map(|r| memref_slot(b, *r)).collect()
    }

    cast_projections!();
}

/// A part of the value: taken out by a cast of it, put in by a cast of it and the whole
impl<'a> PromotableAliaserInterface<'a, BodyCx> for TestPartialAlias<'a> {
    fn get_promotable_slot_aliases(&self, b: &Body<'a>, op: OpId, pointer: Operand, _: &MemorySlot<'a>) -> Vec<MemorySlot<'a>> {
        self.result_aliases(b, op, pointer)
    }

    fn project_slot_value_to_alias_value(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Operand, _: &MemorySlot<'a>, alias: &MemorySlot<'a>, value: ValueId) -> ValueId {
        cast_at(rw, op, alloc::vec![value], alias.elem.clone())
    }

    fn project_alias_value_to_slot_value(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, _: Operand, parent: &MemorySlot<'a>, _: &MemorySlot<'a>, value: ValueId, reaching: ValueId) -> ValueId {
        cast_at(rw, op, alloc::vec![value, reaching], parent.elem.clone())
    }
}

/// TestSlotTracker's: removable if its source is its one blocking use; after promotion, a
/// `test.tracked_value` of each value stored, after the op that stored it
impl<'a> PromotableOpInterface<'a, BodyCx> for TestSlotTracker<'a> {
    fn can_uses_be_removed(&self, b: &Body<'a>, _: OpId, blocking: &[Operand], _: &mlirpass::DataLayout) -> (bool, Vec<Operand>) {
        let ok = matches!(blocking, [(o, k)] if b[*o].operands().get(*k) == Some(&self.source));
        (ok, Vec::new())
    }

    fn remove_blocking_uses(&self, _: &mut Rewriter<'_, 'a>, _: OpId, _: &[Operand]) -> Deletion {
        Deletion::Delete
    }

    fn requires_replaced_values(&self, _: &Body<'a>, _: OpId) -> bool {
        true
    }

    fn visit_replaced_values(&self, rw: &mut Rewriter<'_, 'a>, op: OpId, defs: &[(OpId, ValueId)]) {
        let loc = rw.body[op].loc();
        for (at, value) in defs {
            rw.set_after(*at);
            let value_ty = rw.body[*value].ty.clone();
            let t = rw.emit(TestTrackedValue { value: *value, name: self.name.clone(), value_ty, ..Default::default() });
            if loc.is_some() {
                rw.body[t].set_loc(loc.clone());
            }
        }
    }
}
