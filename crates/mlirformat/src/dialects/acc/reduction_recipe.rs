#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction.recipe`: reduction recipe
///
/// Declares an OpenACC reduction recipe. The operation requires two
/// mandatory regions and one optional region.
///
///   1. The initializer region specifies how to initialize the local reduction
///      value. The region has a first argument that contains the original value
///      that needs to be reduced, followed by bounds arguments (if any) in order
///      from innermost to outermost dimension. It is expected to `acc.yield` the
///      initialized reduction value.
///   2. The combiner region contains a sequence of operations to combine two
///      values of the reduction type into one. It has the first reduction value,
///      the second reduction value, followed by bounds arguments (if any) in the
///      same order. It is expected to `acc.yield` the combined value.
///   3. The optional destroy region specifies how to destruct the value when it
///      reaches its end of life. It takes the original value, the reduction value,
///      and bounds arguments (if any) in the same order.
///
/// Example:
///
/// ```mlir
/// acc.reduction.recipe @reduction_add_memref : memref<10x20xf32> reduction_operator<add> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to initialize the local
///   // reduction value as specified in 2.5.15
///   %alloca = memref.alloca() : memref<10x20xf32>
///   %cst = arith.constant 0.0 : f32
///   linalg.fill ins(%cst : f32) outs(%alloca : memref<10x20xf32>)
///   acc.yield %alloca : memref<10x20xf32>
/// } combiner {
/// ^bb0(%lhs: memref<10x20xf32>, %rhs: memref<10x20xf32>):
///   // combiner region contains a sequence of operations to combine
///   // two values into one.
///   linalg.add ins(%lhs, %rhs : memref<10x20xf32>, memref<10x20xf32>)
///              outs(%lhs : memref<10x20xf32>)
///   acc.yield %lhs : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %reduction: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.reduction.recipe @reduction_add_slice : memref<10x20xf32> reduction_operator<add> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   %cst = arith.constant 0.0 : f32
///   linalg.fill ins(%cst : f32) outs(%slice_alloc : memref<?x?xf32>)
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } combiner {
/// ^bb0(%lhs: memref<10x20xf32>, %rhs: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds to operate only on the slice portion
///   %lb_inner = acc.get_lowerbound %bounds_inner : (!acc.data_bounds_ty) -> index
///   %lb_outer = acc.get_lowerbound %bounds_outer : (!acc.data_bounds_ty) -> index
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///
///   // Create subviews to access only the slice portions
///   %lhs_slice = memref.subview %lhs[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///   %rhs_slice = memref.subview %rhs[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///
///   // Combine only the slice portions
///   linalg.add ins(%lhs_slice, %rhs_slice : memref<?x?xf32, strided<[20, 1], offset: ?>>, memref<?x?xf32, strided<[20, 1], offset: ?>>)
///              outs(%lhs_slice : memref<?x?xf32, strided<[20, 1], offset: ?>>)
///   acc.yield %lhs : memref<10x20xf32>
/// }
///
/// // The reduction symbol is then used in the corresponding operation.
/// acc.parallel reduction(@reduction_add_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
///
/// The following table lists the valid operators and the initialization values
/// according to OpenACC 3.3:
///
/// |------------------------------------------------|
/// |        C/C++          |        Fortran         |
/// |-----------------------|------------------------|
/// | operator | init value | operator | init value  |
/// |     +    |      0     |     +    |      0      |
/// |     *    |      1     |     *    |      1      |
/// |    max   |    least   |    max   |    least    |
/// |    min   |   largest  |    min   |   largest   |
/// |     &    |     ~0     |   iand   | all bits on |
/// |     |    |      0     |    ior   |      0      |
/// |     ^    |      0     |   ieor   |      0      |
/// |    &&    |      1     |   .and.  |    .true.   |
/// |    ||    |      0     |    .or.  |   .false.   |
/// |          |            |   .eqv.  |    .true.   |
/// |          |            |  .neqv.  |   .false.   |
/// -------------------------------------------------|
#[mlir::op("acc.reduction.recipe", format = "$sym_name `:` $type attr-dict-with-keyword `reduction_operator` $reductionOperator `init` $initRegion `combiner` $combinerRegion (`destroy` $destroyRegion^)?", traits(AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "type" = C::Type(None), "reductionOperator" = C::DialectCases("acc.reduction_operator", Pick::OneOf(&["none", "add", "mul", "max", "min", "iand", "ior", "xor", "eqv", "neqv", "land", "lor", "maximumf", "minimumf", "maxnumf", "minnumf"]))))]
pub struct ReductionRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "combinerRegion")]
    pub combiner_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}
