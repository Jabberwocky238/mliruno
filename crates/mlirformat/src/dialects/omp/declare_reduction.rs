#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.declare_reduction`: declares a reduction kind
///
/// Declares an OpenMP reduction kind. This requires two mandatory and four
/// optional regions.
///
///   1. The optional alloc region specifies how to allocate the thread-local
///      reduction value. This region should not contain control flow and all
///      IR should be suitable for inlining straight into an entry block. In
///      the common case this is expected to contain only allocas. It is
///      expected to `omp.yield` the allocated value on all control paths.
///      If allocation is conditional (e.g. only allocate if the mold is
///      allocated), this should be done in the initilizer region and this
///      region not included. The alloc region is not used for by-value
///      reductions (where allocation is implicit).
///   2. The initializer region specifies how to initialize the thread-local
///      reduction value. This is usually the neutral element of the reduction.
///      For convenience, the region has an argument that contains the value
///      of the reduction accumulator at the start of the reduction. If an alloc
///      region is specified, there is a second block argument containing the
///      address of the allocated memory. The initializer region is expected to
///      `omp.yield` the new value on all control flow paths.
///   3. The reduction region specifies how to combine two values into one, i.e.
///      the reduction operator. It accepts the two values as arguments and is
///      expected to `omp.yield` the combined value on all control flow paths.
///   4. The atomic reduction region is optional and specifies how two values
///      can be combined atomically given local accumulator variables. It is
///      expected to store the combined value in the first accumulator variable.
///   5. The cleanup region is optional and specifies how to clean up any memory
///      allocated by the initializer region. The region has an argument that
///      contains the value of the thread-local reduction accumulator. This will
///      be executed after the reduction has completed.
///   6. The DataPtrPtr region specifies how to access the base address of a
///      descriptor. This is used, in particular, for GPU reductions in order
///      know where partial reduction results are stored in remote lanes.
///
/// Note that the MLIR type system does not allow for type-polymorphic
/// reductions. Separate reduction declarations should be created for different
/// element and accumulator types.
///
/// For initializer and reduction regions, the operand to `omp.yield` must
/// match the parent operation's results.
///
/// * `$byref_element_type`: For by-ref reductions, we want to keep track of the
///   boxed/allocated type.  For example, for a `real, allocatable` variable,
///   `real` should be stored in this attribute.
#[mlir::op("omp.declare_reduction", format = "$sym_name `:` $type attr-dict-with-keyword ( `alloc` $allocRegion^)? `init` $initializerRegion `combiner` $reductionRegion ( `atomic` $atomicReductionRegion^)? ( `cleanup` $cleanupRegion^)? ( `data_ptr_ptr` $dataPtrPtrRegion^)?", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "type" = C::Type(None), "byref_element_type" = C::Type(None)))]
pub struct DeclareReductionOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub byref_element_type: Option<Attribute<'a>>,
    #[region(name = "allocRegion")]
    pub alloc_region: RegionId,
    #[region(name = "initializerRegion")]
    pub initializer_region: RegionId,
    #[region(name = "reductionRegion")]
    pub reduction_region: RegionId,
    #[region(name = "atomicReductionRegion")]
    pub atomic_reduction_region: RegionId,
    #[region(name = "cleanupRegion")]
    pub cleanup_region: RegionId,
    #[region(name = "dataPtrPtrRegion")]
    pub data_ptr_ptr_region: RegionId,
}
