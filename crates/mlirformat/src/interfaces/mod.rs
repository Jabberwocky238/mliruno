//! Op interfaces: the base [`OpInterface`], and one interface a file

#[allow(unused_imports)]
use crate::ir::*;
#[allow(unused_imports)]
use crate::*;
use mlircontext::SSA;
#[allow(unused_imports)]
use alloc::{boxed::Box, collections::BTreeMap, string::String, sync::Arc, vec, vec::Vec};

mod alignment_attr_op_interface;
mod allocation_op_interface;
mod arg_and_result_attrs_op_interface;
mod arith_fast_math_interface;
mod arith_integer_overflow_flags_interface;
mod arith_non_neg_flag_interface;
mod arith_rounding_mode_interface;
mod branch_op_interface;
mod call_op_interface;
mod callable_op_interface;
mod cast_op_interface;
mod conditionally_speculatable;
mod conversion_pattern_descriptor_op_interface;
mod data_layout_op_interface;
mod destination_style_op_interface;
mod destructurable_allocation_op_interface;
mod find_payload_replacement_op_interface;
mod function_op_interface;
mod in_parallel_op_interface;
mod indexing_map_op_interface;
mod infer_int_divisibility_op_interface;
mod infer_int_range_interface;
mod infer_shaped_type_op_interface;
mod infer_strided_metadata_op_interface;
mod infer_type_op_interface;
mod loop_like_op_interface;
mod maskable_op_interface;
mod masking_op_interface;
mod memory_effect_op_interface;
mod memory_space_cast_op_interface;
mod normal_form_checked_op_interface;
mod offset_size_and_stride_op_interface;
mod op_asm_op_interface;
mod parallel_combining_op_interface;
mod promotable_aliaser_interface;
mod promotable_allocation_op_interface;
mod promotable_mem_op_interface;
mod promotable_op_interface;
mod promotable_region_op_interface;
mod region_branch_op_interface;
mod region_branch_terminator_op_interface;
mod region_kind_interface;
mod select_like_op_interface;
mod shaped_dim_op_interface;
mod subset_extraction_op_interface;
mod subset_insertion_op_interface;
mod subset_op_interface;
mod symbol_op_interface;
mod symbol_user_op_interface;
mod tiling_interface;
mod transform_op_interface;
mod type_converter_builder_op_interface;
mod vector_transfer_op_interface;
mod vector_unroll_op_interface;
mod view_like_op_interface;
mod weighted_branch_op_interface;
mod weighted_region_branch_op_interface;

pub use alignment_attr_op_interface::AlignmentAttrOpInterface;
pub use allocation_op_interface::AllocationOpInterface;
pub use arg_and_result_attrs_op_interface::ArgAndResultAttrsOpInterface;
pub use arith_fast_math_interface::ArithFastMathInterface;
pub use arith_integer_overflow_flags_interface::ArithIntegerOverflowFlagsInterface;
pub use arith_non_neg_flag_interface::ArithNonNegFlagInterface;
pub use arith_rounding_mode_interface::ArithRoundingModeInterface;
pub use branch_op_interface::{case_successor, group_successor, is_branch_op, selector_of, successor_block_argument, successor_for_operands, successor_operands, BranchOpInterface, BranchOpInterfaceOps, BranchOpInterfaceVisitor};
pub use call_op_interface::{call, CallOpInterface, CallOpInterfaceOps, CallOpInterfaceVisitor, CallParts};
pub use callable_op_interface::{callable, CallableOpInterface, CallableOpInterfaceOps, CallableOpInterfaceVisitor, CallableParts};
pub use cast_op_interface::{cast_compatible, cast_elementwise, cast_float_width, cast_index_int, cast_int_width, cast_one_to_one, cast_same_container, cast_shaped, is_cast_op, CastOpInterface, CastOpInterfaceOps, CastOpInterfaceVisitor};
pub use conditionally_speculatable::ConditionallySpeculatable;
pub use conversion_pattern_descriptor_op_interface::ConversionPatternDescriptorOpInterface;
pub use data_layout_op_interface::DataLayoutOpInterface;
pub use destination_style_op_interface::{dps_inits, DestinationStyleOpInterface, DestinationStyleOpInterfaceOps, DestinationStyleOpInterfaceVisitor};
pub use destructurable_allocation_op_interface::DestructurableAllocationOpInterface;
pub use find_payload_replacement_op_interface::FindPayloadReplacementOpInterface;
pub use function_op_interface::{function_type_of, function_type_with, is_function, FunctionOpInterface, FunctionOpInterfaceOps, FunctionOpInterfaceVisitor};
pub use in_parallel_op_interface::InParallelOpInterface;
pub use indexing_map_op_interface::{indexing_maps, static_loop_ranges, IndexingMapOpInterface, IndexingMapOpInterfaceOps, IndexingMapOpInterfaceVisitor};
pub use infer_int_divisibility_op_interface::InferIntDivisibilityOpInterface;
pub use infer_int_range_interface::InferIntRangeInterface;
pub use infer_shaped_type_op_interface::InferShapedTypeOpInterface;
pub use infer_strided_metadata_op_interface::InferStridedMetadataOpInterface;
pub use infer_type_op_interface::InferTypeOpInterface;
pub use loop_like_op_interface::{is_defined_outside_of_loop, loop_like, LoopLikeOpInterface, LoopLikeOpInterfaceOps, LoopLikeOpInterfaceVisitor, LoopParts};
pub use maskable_op_interface::MaskableOpInterface;
pub use masking_op_interface::MaskingOpInterface;
pub use memory_effect_op_interface::MemoryEffectOpInterface;
pub use memory_space_cast_op_interface::MemorySpaceCastOpInterface;
pub use normal_form_checked_op_interface::NormalFormCheckedOpInterface;
pub use offset_size_and_stride_op_interface::{mixed_offsets_sizes_strides, offset_size_and_stride_start, same_offsets_sizes_strides, OffsetSizeAndStrideOpInterface, OffsetSizeAndStrideOpInterfaceOps, OffsetSizeAndStrideOpInterfaceVisitor};
pub use op_asm_op_interface::OpAsmOpInterface;
pub use parallel_combining_op_interface::ParallelCombiningOpInterface;
pub use promotable_aliaser_interface::PromotableAliaserInterface;
pub use promotable_allocation_op_interface::PromotableAllocationOpInterface;
pub use promotable_mem_op_interface::PromotableMemOpInterface;
pub use promotable_op_interface::PromotableOpInterface;
pub use promotable_region_op_interface::PromotableRegionOpInterface;
pub use region_branch_op_interface::{entry_successor_operands, is_region_branch_op, predecessor_values, predecessors, region_invocation_bounds, successor_inputs, successor_regions, RegionBranchOpInterface, RegionBranchOpInterfaceOps, RegionBranchOpInterfaceVisitor};
pub use region_branch_terminator_op_interface::{is_region_branch_terminator, terminator_successor_operands, RegionBranchTerminatorOpInterface, RegionBranchTerminatorOpInterfaceOps, RegionBranchTerminatorOpInterfaceVisitor};
pub use region_kind_interface::RegionKindInterface;
pub use select_like_op_interface::SelectLikeOpInterface;
pub use shaped_dim_op_interface::ShapedDimOpInterface;
pub use subset_extraction_op_interface::SubsetExtractionOpInterface;
pub use subset_insertion_op_interface::SubsetInsertionOpInterface;
pub use subset_op_interface::SubsetOpInterface;
pub use symbol_op_interface::{symbol, symbol_uses_in, SymbolOpInterface, SymbolOpInterfaceOps, SymbolOpInterfaceVisitor, SymbolParts};
pub use symbol_user_op_interface::SymbolUserOpInterface;
pub use tiling_interface::TilingInterface;
pub use transform_op_interface::TransformOpInterface;
pub use type_converter_builder_op_interface::TypeConverterBuilderOpInterface;
pub use vector_transfer_op_interface::VectorTransferOpInterface;
pub use vector_unroll_op_interface::VectorUnrollOpInterface;
pub use view_like_op_interface::{view_source, ViewLikeOpInterface, ViewLikeOpInterfaceOps, ViewLikeOpInterfaceVisitor};
pub use weighted_branch_op_interface::WeightedBranchOpInterface;
pub use weighted_region_branch_op_interface::WeightedRegionBranchOpInterface;

/// An operand slot: the op and the operand's index in it (`OpOperand`)
pub type Operand = (OpId, usize);

/// An index known as a constant, or a value (`OpFoldResult`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ofr {
    C(i64),
    V(ValueId),
}

/// Where control comes from in a region branch op: the op itself, or a terminator in one of
/// its regions (`RegionBranchPoint`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Point {
    Parent,
    Terminator(OpId),
}

/// Where control goes in a region branch op: back to the op, or into its `n`th region
/// (`RegionSuccessor`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Succ {
    Parent,
    Region(usize),
}

/// The operands a branch passes to a successor (`SuccessorOperands`): the successor's first
/// `produced` arguments the op makes itself, the rest are the operands at `operands`. Those
/// are the op's operand group `group`, or, with `split`, the `k`th part of it the segment
/// attribute `split.0` cuts (`split.1` = `k`), as C++'s `MutableOperandRange` keeps its
/// `OperandSegment`: what an edit of them resizes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuccessorOperands<'a> {
    pub produced: usize,
    pub operands: core::ops::Range<usize>,
    pub group: usize,
    pub split: Option<(Str<'a>, usize)>,
}

/// How often a region runs each time its op does (`InvocationBounds`); `upper` unknown when `None`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvocationBounds {
    pub lower: u32,
    pub upper: Option<u32>,
}

/// What a region's blocks are (`RegionKind`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionKind {
    SsaCfg,
    Graph,
}

/// Whether an op can be run where it may not have been (`Speculation::Speculatability`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speculatability {
    NotSpeculatable,
    Speculatable,
    RecursivelySpeculatable,
}

/// Where a buffer's allocation may move (`HoistingKind`, a bit mask): out of loops
/// ([`LOOP`](Self::LOOP)), up to a dominating block ([`BLOCK`](Self::BLOCK))
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HoistingKind(pub u8);

impl HoistingKind {
    pub const NONE: Self = Self(0);
    pub const LOOP: Self = Self(1);
    pub const BLOCK: Self = Self(2);

    pub fn contains(self, k: Self) -> bool {
        self.0 & k.0 != 0
    }
}

impl core::ops::BitOr for HoistingKind {
    type Output = Self;

    fn bitor(self, o: Self) -> Self {
        Self(self.0 | o.0)
    }
}

/// A symbol's visibility (`SymbolTable::Visibility`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility {
    Public,
    Private,
    Nested,
}

/// A use of a symbol: the op that names it and the path it names it by (`SymbolTable::SymbolUse`)
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolUse<'a> {
    pub user: OpId,
    pub path: Vec<Str<'a>>,
}

/// What a call calls: a symbol, or a value (`CallInterfaceCallable`)
#[derive(Debug, Clone, PartialEq)]
pub enum Callable<'a> {
    Symbol(Vec<Str<'a>>),
    Value(ValueId),
}

/// The memory a side effect is on
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resource {
    Default,
    AutomaticAllocationScope,
    Test,
    TestNonAddressable,
    TestNonAddressableSubA,
    TestNonAddressableSubB,
    TestNonAddressableA,
    TestNonAddressableB,
    AccRuntimeCounters,
    AccConstruct,
    AccCurrentDeviceId,
}

impl Resource {
    const TABLE: &[(&str, Resource)] = &[
        ("DefaultResource", Resource::Default),
        ("AutomaticAllocationScopeResource", Resource::AutomaticAllocationScope),
        ("TestResource", Resource::Test),
        ("RuntimeCounters", Resource::AccRuntimeCounters),
        ("ConstructResource", Resource::AccConstruct),
        ("CurrentDeviceIdResource", Resource::AccCurrentDeviceId),
    ];

    pub fn parent(self) -> Option<Self> {
        match self {
            Resource::Default => None,
            Resource::TestNonAddressableA => Some(Resource::TestNonAddressableSubA),
            Resource::TestNonAddressableB => Some(Resource::TestNonAddressableSubB),
            _ => Some(Resource::Default),
        }
    }

    pub fn addressable(self) -> bool {
        !matches!(
            self,
            Resource::TestNonAddressable
                | Resource::TestNonAddressableSubA
                | Resource::TestNonAddressableSubB
                | Resource::TestNonAddressableA
                | Resource::TestNonAddressableB
                | Resource::AccRuntimeCounters
                | Resource::AccConstruct
                | Resource::AccCurrentDeviceId
        )
    }

    pub fn under(self, other: Self) -> bool {
        core::iter::successors(Some(self), |r| r.parent()).any(|r| r == other)
    }

    pub fn disjoint(self, other: Self) -> bool {
        !self.under(other) && !other.under(self)
    }
}

impl From<&str> for Resource {
    fn from(name: &str) -> Self {
        Self::TABLE.iter().find(|(n, _)| *n == name).map_or(Resource::Default, |(_, r)| *r)
    }
}

/// A memory effect of an op (`SideEffects::EffectInstance<MemoryEffects::Effect>`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectInstance {
    pub kind: EffectKind,
    pub value: Option<ValueId>,
    pub resource: Resource,
}

impl EffectInstance {
    pub const fn on(kind: EffectKind, value: Option<ValueId>) -> Self {
        Self { kind, value, resource: Resource::Default }
    }

    pub fn conflicts(&self, read: &EffectInstance) -> bool {
        !self.resource.disjoint(read.resource)
            && !(read.value.is_some() && !self.resource.addressable())
            && !(self.value.is_some() && !read.resource.addressable())
    }
}

/// A slot of memory an allocation makes: its pointer and the type it holds (`MemorySlot`)
#[derive(Debug, Clone, PartialEq)]
pub struct MemorySlot<'a> {
    pub ptr: ValueId,
    pub elem: Type<'a>,
}

/// A memory slot made of parts, each reached by an index attribute (`DestructurableMemorySlot`)
#[derive(Debug, Clone, PartialEq)]
pub struct DestructurableMemorySlot<'a> {
    pub slot: MemorySlot<'a>,
    pub subelements: Vec<(Attribute<'a>, Type<'a>)>,
}

/// Whether a memory op goes once its slot is promoted (`DeletionKind`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deletion {
    Keep,
    Delete,
}

/// A size in bits, scaled by the vector length when `scalable` (`llvm::TypeSize`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeSize {
    pub bits: u64,
    pub scalable: bool,
}

/// A range of a loop's iteration space: offset, size and stride (`Range`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Range {
    pub offset: Ofr,
    pub size: Ofr,
    pub stride: Ofr,
}

/// A loop of a tiled op's iteration space (`utils::IteratorType`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IteratorType {
    Parallel,
    Reduction,
}

/// How a reduction is tiled (`ReductionTilingStrategy`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReductionTilingStrategy {
    FullReduction,
    PartialReductionOuterReduction,
    PartialReductionOuterParallel,
}

/// How an inner tile lines up with the dimension it tiles (`InnerTileAlignment`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InnerTileAlignment {
    Aligned,
    Unaligned,
    Unknown,
}

/// What tiling an op made: the tiled ops, the values for its results, and the slices it
/// took of its operands (`TilingResult`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TilingResult {
    pub tiled_ops: Vec<OpId>,
    pub tiled_values: Vec<ValueId>,
    pub generated_slices: Vec<OpId>,
}

/// What merging partial reductions made (`MergeResult`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MergeResult {
    pub merge_ops: Vec<OpId>,
    pub replacements: Vec<ValueId>,
}

/// A slice of a hyperrectangle: offsets, sizes and strides (`HyperrectangularSlice`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HyperrectangularSlice {
    pub offsets: Vec<Ofr>,
    pub sizes: Vec<Ofr>,
    pub strides: Vec<Ofr>,
}

/// The integer range of a value, both signed and unsigned (`ConstantIntRanges`)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstantIntRanges {
    pub umin: ApInt,
    pub umax: ApInt,
    pub smin: ApInt,
    pub smax: ApInt,
}

/// The integer range of a value, if one is known (`IntegerValueRange`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IntegerValueRange(pub Option<ConstantIntRanges>);

/// What a value is known to be divisible by (`IntegerDivisibility`)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntegerDivisibility {
    pub unsigned: u64,
    pub signed: u64,
}

/// The ranges of a strided memref's offset, sizes and strides (`StridedMetadataRange`)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StridedMetadataRange {
    pub offsets: Vec<ConstantIntRanges>,
    pub sizes: Vec<ConstantIntRanges>,
    pub strides: Vec<ConstantIntRanges>,
}

/// What a shaped result's type is known to be: its dims (dynamic as `None`), element type and
/// attribute, any of which may be unknown (`ShapedTypeComponents`)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ShapedTypeComponents<'a> {
    pub dims: Option<Vec<Option<i64>>>,
    pub element: Option<Type<'a>>,
    pub attr: Option<Attribute<'a>>,
}

/// What a transform IR value is associated with: payload ops for an op handle, payload values
/// for a value handle, attributes for a parameter
#[derive(Clone, Debug, PartialEq)]
pub enum TransformPayload<'a> {
    Ops(Vec<OpId>),
    Values(Vec<ValueId>),
    Params(Vec<Attribute<'a>>),
}

impl<'a> TransformPayload<'a> {
    pub fn ops(&self) -> &[OpId] {
        match self {
            TransformPayload::Ops(o) => o,
            _ => &[],
        }
    }

    pub fn values(&self) -> &[ValueId] {
        match self {
            TransformPayload::Values(v) => v,
            _ => &[],
        }
    }

    pub fn params(&self) -> &[Attribute<'a>] {
        match self {
            TransformPayload::Params(p) => p,
            _ => &[],
        }
    }

    pub fn len(&self) -> usize {
        match self {
            TransformPayload::Ops(o) => o.len(),
            TransformPayload::Values(v) => v.len(),
            TransformPayload::Params(p) => p.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// DiagnosedSilenceableFailure: success, a failure the enclosing transform may recover from, or
/// one it may not, with the op the message is about
#[derive(Clone, Debug, PartialEq)]
pub enum Diagnosed {
    Success,
    Silenceable(Option<OpId>, String),
    Definite(Option<OpId>, String),
}

impl Diagnosed {
    pub fn succeeded(&self) -> bool {
        matches!(self, Diagnosed::Success)
    }
}

/// TransformState: the payload each transform IR value in scope is associated with
#[derive(Clone, Debug, Default)]
pub struct TransformState<'a> {
    pub mapping: BTreeMap<ValueId, TransformPayload<'a>>,
}

impl<'a> TransformState<'a> {
    pub fn payload(&self, v: ValueId) -> Option<&TransformPayload<'a>> {
        self.mapping.get(&v)
    }

    pub fn payload_ops(&self, v: ValueId) -> &[OpId] {
        self.mapping.get(&v).map_or(&[], TransformPayload::ops)
    }

    pub fn payload_values(&self, v: ValueId) -> &[ValueId] {
        self.mapping.get(&v).map_or(&[], TransformPayload::values)
    }

    pub fn params(&self, v: ValueId) -> &[Attribute<'a>] {
        self.mapping.get(&v).map_or(&[], TransformPayload::params)
    }

    pub fn set(&mut self, v: ValueId, p: TransformPayload<'a>) {
        self.mapping.insert(v, p);
    }

    /// Drops the erased payload op `op` from every handle
    pub fn forget(&mut self, op: OpId) {
        for p in self.mapping.values_mut() {
            if let TransformPayload::Ops(o) = p {
                o.retain(|x| *x != op);
            }
        }
    }

    /// Points every handle to `old` at `new` instead
    pub fn replace(&mut self, old: OpId, new: OpId) {
        for p in self.mapping.values_mut() {
            if let TransformPayload::Ops(o) = p {
                for x in o.iter_mut().filter(|x| **x == old) {
                    *x = new;
                }
            }
        }
    }
}

/// TransformResults: the payload of each result of the transform op applied, by result
#[derive(Clone, Debug, Default)]
pub struct TransformResults<'a> {
    pub results: BTreeMap<ValueId, TransformPayload<'a>>,
}

impl<'a> TransformResults<'a> {
    pub fn set(&mut self, result: ValueId, p: TransformPayload<'a>) {
        self.results.insert(result, p);
    }
}

/// The integer `v` is, when a constant-like op makes it (its `value` property a splat integer)
pub(crate) fn constant_int<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, v: ValueId) -> Option<ApInt> {
    let d = ssa.defining_op(v)?;
    if !ssa.spec(d).traits.set.constant_like {
        return None;
    }
    let value = crate::Registry::prop(ssa.op(d), "value")?;
    mlircontext::Const::try_from(&value).ok()?.as_int()
}

/// The trip count of a loop from `lb` to `ub` by `step`, compared signed or not, where it is
/// known (upstream `constantTripCount`, less its `ub = lb + c` case: mlirformat does not look
/// into arith)
pub(crate) fn constant_trip_count<'a, O: crate::Registry<'a>>(ssa: &SSA<'a, O>, lb: ValueId, ub: ValueId, step: ValueId, signed: bool) -> Option<ApInt> {
    use core::cmp::Ordering;
    const INDEX_BITS: u32 = 64;
    let width = |v: ValueId| match ssa.value_type(v) {
        Type::Index => Some(INDEX_BITS),
        t => t.int_width().map(|w| w.0),
    };
    let w = width(lb)?;
    if width(ub)? != w {
        return None;
    }
    if lb == ub {
        return Some(ApInt::zero(w));
    }
    let (l, u, s) = (constant_int(ssa, lb), constant_int(ssa, ub), constant_int(ssa, step));
    if l.is_some_and(ApInt::is_zero) && ub == step {
        return Some(ApInt::new(w, 1));
    }
    let (l, u, s) = (l?, u?, s?);
    if s.is_zero() || (signed && s.is_negative()) {
        return None;
    }
    let le = if signed { u.scmp(l) != Ordering::Greater } else { u.ucmp(l) != Ordering::Greater };
    if le {
        return Some(ApInt::zero(w));
    }
    let diff = u.sub(l);
    let (q, r) = (diff.udiv(s)?, diff.urem(s)?);
    Some(if r.is_zero() { q } else { q.add(ApInt::new(w, 1)) })
}

/// The arguments of region `r`'s entry block from the `skip`th on (none when it has no block)
pub(crate) fn entry_args<O: mlircontext::Registry>(ssa: &SSA<'_, O>, r: RegionId, skip: usize) -> Vec<ValueId> {
    ssa.blocks(r).first().map(|b| ssa.args(*b).get(skip..).unwrap_or_default().to_vec()).unwrap_or_default()
}

/// What region successor `successor` of `op` receives: region `r`'s entry arguments (less `skip`
/// of region 0's), or `op`'s results
pub(crate) fn region_inputs<O: mlircontext::Registry>(ssa: &SSA<'_, O>, op: OpId, successor: Succ, skip: usize) -> Vec<ValueId> {
    match successor {
        Succ::Region(r) => entry_args(ssa, ssa.region(op, r), if r == 0 { skip } else { 0 }),
        Succ::Parent => ssa.results(op).to_vec(),
    }
}
