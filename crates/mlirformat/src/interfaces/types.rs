//! The values the op interface traits ([`crate::interfaces`]) take and give: what MLIR's C++
//! interfaces pass as `OpFoldResult`, `RegionSuccessor`, `MemorySlot`, `TilingResult` and the like.

use alloc::vec::Vec;

use crate::{ApInt, Attribute, EffectKind, Str, Type};

use crate::{OpId, ValueId};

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
