//! Op interfaces: the base [`OpInterface`], and one interface a file

#[allow(unused_imports)]
use crate::ir::*;
#[allow(unused_imports)]
use crate::*;
#[allow(unused_imports)]
use alloc::{boxed::Box, collections::BTreeMap, string::String, sync::Arc, vec, vec::Vec};
use core::any::TypeId;
use core::marker::PhantomData;
use core::ptr::NonNull;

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
mod destructurable_accessor_op_interface;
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
mod memory_space_cast_consumer_op_interface;
mod memory_space_cast_op_interface;
mod normal_form_checked_op_interface;
mod offset_size_and_stride_op_interface;
mod op_asm_op_interface;
mod parallel_combining_op_interface;
mod partial_reduction_op_interface;
mod pattern_descriptor_op_interface;
mod promotable_aliaser_interface;
mod promotable_allocation_op_interface;
mod promotable_mem_op_interface;
mod promotable_op_interface;
mod promotable_region_op_interface;
mod region_branch_op_interface;
mod region_branch_terminator_op_interface;
mod region_kind_interface;
mod reify_ranked_shaped_type_op_interface;
mod safe_memory_slot_access_op_interface;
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
pub use branch_op_interface::BranchOpInterface;
pub use call_op_interface::CallOpInterface;
pub use callable_op_interface::CallableOpInterface;
pub use cast_op_interface::CastOpInterface;
pub use conditionally_speculatable::ConditionallySpeculatable;
pub use conversion_pattern_descriptor_op_interface::ConversionPatternDescriptorOpInterface;
pub use data_layout_op_interface::DataLayoutOpInterface;
pub use destination_style_op_interface::DestinationStyleOpInterface;
pub use destructurable_accessor_op_interface::DestructurableAccessorOpInterface;
pub use destructurable_allocation_op_interface::DestructurableAllocationOpInterface;
pub use find_payload_replacement_op_interface::FindPayloadReplacementOpInterface;
pub use function_op_interface::FunctionOpInterface;
pub use in_parallel_op_interface::InParallelOpInterface;
pub use indexing_map_op_interface::IndexingMapOpInterface;
pub use infer_int_divisibility_op_interface::InferIntDivisibilityOpInterface;
pub use infer_int_range_interface::InferIntRangeInterface;
pub use infer_shaped_type_op_interface::InferShapedTypeOpInterface;
pub use infer_strided_metadata_op_interface::InferStridedMetadataOpInterface;
pub use infer_type_op_interface::InferTypeOpInterface;
pub use loop_like_op_interface::LoopLikeOpInterface;
pub use maskable_op_interface::MaskableOpInterface;
pub use masking_op_interface::MaskingOpInterface;
pub use memory_effect_op_interface::MemoryEffectOpInterface;
pub use memory_space_cast_consumer_op_interface::MemorySpaceCastConsumerOpInterface;
pub use memory_space_cast_op_interface::MemorySpaceCastOpInterface;
pub use normal_form_checked_op_interface::NormalFormCheckedOpInterface;
pub use offset_size_and_stride_op_interface::OffsetSizeAndStrideOpInterface;
pub use op_asm_op_interface::OpAsmOpInterface;
pub use parallel_combining_op_interface::ParallelCombiningOpInterface;
pub use partial_reduction_op_interface::PartialReductionOpInterface;
pub use pattern_descriptor_op_interface::PatternDescriptorOpInterface;
pub use promotable_aliaser_interface::PromotableAliaserInterface;
pub use promotable_allocation_op_interface::PromotableAllocationOpInterface;
pub use promotable_mem_op_interface::PromotableMemOpInterface;
pub use promotable_op_interface::PromotableOpInterface;
pub use promotable_region_op_interface::PromotableRegionOpInterface;
pub use region_branch_op_interface::RegionBranchOpInterface;
pub use region_branch_terminator_op_interface::RegionBranchTerminatorOpInterface;
pub use region_kind_interface::RegionKindInterface;
pub use reify_ranked_shaped_type_op_interface::ReifyRankedShapedTypeOpInterface;
pub use safe_memory_slot_access_op_interface::SafeMemorySlotAccessOpInterface;
pub use select_like_op_interface::SelectLikeOpInterface;
pub use shaped_dim_op_interface::ShapedDimOpInterface;
pub use subset_extraction_op_interface::SubsetExtractionOpInterface;
pub use subset_insertion_op_interface::SubsetInsertionOpInterface;
pub use subset_op_interface::SubsetOpInterface;
pub use symbol_op_interface::SymbolOpInterface;
pub use symbol_user_op_interface::SymbolUserOpInterface;
pub use tiling_interface::TilingInterface;
pub use transform_op_interface::TransformOpInterface;
pub use type_converter_builder_op_interface::TypeConverterBuilderOpInterface;
pub use vector_transfer_op_interface::VectorTransferOpInterface;
pub use vector_unroll_op_interface::VectorUnrollOpInterface;
pub use view_like_op_interface::ViewLikeOpInterface;
pub use weighted_branch_op_interface::WeightedBranchOpInterface;
pub use weighted_region_branch_op_interface::WeightedRegionBranchOpInterface;

/// The base of every op interface: each interface trait has it as its supertrait
/// (`trait BranchOpInterface<'a, C: Context>: OpInterface<'a>`), and every op struct implements
/// it (`#[mlir::op]` writes the impl, `interfaces(..)` names what it offers; with
/// `interfaces(hand)` the op file writes it).
///
/// An op is seen as an interface through [`as_interface`](Self::as_interface) alone, chosen by
/// the interface's type: no name, no table, no registry. An op that does not override it is no
/// interface at all, so a new interface (one of a downstream crate or a plugin too) is `None`
/// for every op that does not offer it.
///
/// An op that names an interface in `interfaces(..)` and does not implement it does not compile:
///
/// ```compile_fail
/// use mlirformat::{mlir, OpInterface, Interface};
///
/// trait Named<'a>: OpInterface<'a> {
///     fn label(&self) -> &'static str;
/// }
///
/// impl Interface for dyn Named<'static> {
///     type Dyn<'a> = dyn Named<'a> + 'a;
/// }
///
/// #[mlir::op("demo.nop", format = "attr-dict", interfaces(Named))]
/// pub struct Nop<'a> {}
/// ```
///
/// and with the `impl` it does:
///
/// ```
/// use mlirformat::{mlir, OpInterface, Interface};
///
/// trait Named<'a>: OpInterface<'a> {
///     fn label(&self) -> &'static str;
/// }
///
/// impl Interface for dyn Named<'static> {
///     type Dyn<'a> = dyn Named<'a> + 'a;
/// }
///
/// #[mlir::op("demo.nop", format = "attr-dict", interfaces(Named))]
/// pub struct Nop<'a> {}
///
/// impl<'a> Named<'a> for Nop<'a> {
///     fn label(&self) -> &'static str {
///         "nop"
///     }
/// }
/// ```
pub trait OpInterface<'a>: Op<'a> {
    /// Offers the op to `want` as each interface its struct implements
    /// (`want.offer::<dyn BranchOpInterface<'static, C>>(|| self as &dyn BranchOpInterface<'a, C>)`);
    /// by default as none. Use [`cast`].
    #[inline]
    fn as_interface<'s>(&'s self, want: &mut Want<'_, 's, 'a>) {
        let _ = want;
    }
}

/// An interface, as the key [`OpInterface::as_interface`] chooses by: implemented for its trait
/// object of `'static` (`dyn I<'static, C>`), with `Dyn<'a>` the trait object of any lifetime
pub trait Interface: 'static {
    type Dyn<'a>: ?Sized + 'a;
}

/// What [`cast`] asks an op for: one interface, by its key, and where the op puts itself seen
/// as it
pub struct Want<'w, 's, 'a: 's> {
    key: TypeId,
    /// An `Option<&'s I::Dyn<'a>>` of the `I` whose `TypeId` is `key`, borrowed for `'w`
    slot: NonNull<()>,
    _slot: PhantomData<&'w mut Option<&'s &'a ()>>,
}

impl<'w, 's, 'a: 's> Want<'w, 's, 'a> {
    /// Asks for the interface `I`, to be put in `slot`
    #[inline]
    pub fn new<I: Interface + ?Sized>(slot: &'w mut Option<&'s I::Dyn<'a>>) -> Self {
        Self { key: TypeId::of::<I>(), slot: NonNull::from(slot).cast(), _slot: PhantomData }
    }

    /// The key of the interface asked for
    #[inline]
    pub fn key(&self) -> TypeId {
        self.key
    }

    /// Whether the interface asked for is `I`
    #[inline]
    pub fn wants<I: Interface + ?Sized>(&self) -> bool {
        self.key == TypeId::of::<I>()
    }

    /// Gives the op as `I`, made by `get`, if `I` is the interface asked for
    #[inline]
    pub fn offer<I: Interface + ?Sized>(&mut self, get: impl FnOnce() -> &'s I::Dyn<'a>) -> &mut Self {
        if self.wants::<I>() {
            // SAFETY: `slot` is an `Option<&'s J::Dyn<'a>>` of the `J` whose `TypeId` is `key`
            // (`new`), and that is `I`'s: `I` is `J`, so `I::Dyn<'a>` is `J::Dyn<'a>`. `Want`
            // is invariant in `'s` and `'a` and holds the slot borrowed mutably for `'w`.
            unsafe { *self.slot.cast::<Option<&'s I::Dyn<'a>>>().as_ptr() = Some(get()) };
        }
        self
    }
}

/// `op` as the interface `I`, if its struct offers it ([`OpInterface::as_interface`]):
/// `cast::<dyn BranchOpInterface<'static, C>>(op)`
#[inline]
pub fn cast<'s, 'a: 's, I: Interface + ?Sized>(op: &'s (dyn Op<'a> + 'a)) -> Option<&'s I::Dyn<'a>> {
    let mut got = None;
    op.interfaces().as_interface(&mut Want::new::<I>(&mut got));
    got
}

/// Whether `op`'s struct offers the interface `I`
#[inline]
pub fn implements<'a, I: Interface + ?Sized>(op: &(dyn Op<'a> + 'a)) -> bool {
    cast::<I>(op).is_some()
}

/// The IR an interface method sees, named by a type of no lifetime of its own (`TypeId` asks
/// for `'static`): `Ir<'a>` is what a method reads the op's IR from, `Builder<'r, 'a>` what one
/// that makes IR (an `OpBuilder`, a `RewriterBase` in C++) makes it with, and `DataLayout` what
/// answers the size and alignment of a type (`mlir::DataLayout`).
pub trait Context: 'static {
    type Ir<'a>: ?Sized;
    type Builder<'r, 'a: 'r>: ?Sized;
    type DataLayout: ?Sized;
    /// RewritePatternSet: the rewrite patterns a pattern descriptor adds to
    type Patterns: ?Sized;
    /// The conversion patterns a conversion pattern descriptor adds to
    type ConversionPatterns<'a>: ?Sized;
    type TypeConverter<'a>: ?Sized;
    type ConversionTarget<'a>: ?Sized;
}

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
