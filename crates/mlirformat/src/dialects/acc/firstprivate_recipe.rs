#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.firstprivate.recipe`: privatization recipe
///
/// Declares an OpenACC privatization recipe with copy of the initial value.
/// The operation requires two mandatory regions and one optional.
///
///   1. The initializer region specifies how to allocate and initialize a new
///      private value. For example in Fortran, a derived-type might have a
///      default initialization. The region has an argument that contains the
///      original value that needs to be privatized, followed by bounds arguments
///      (if any) in order from innermost to outermost dimension. The region must
///      yield the privatized copy.
///   2. The copy region specifies how to copy the initial value to the newly
///      created private value. It takes the original value, the privatized
///      value, followed by bounds arguments (if any) in the same order.
///   3. The destroy region specifies how to destruct the value when it reaches
///      its end of life. It takes the original value, the privatized value, and
///      bounds arguments (if any) in the same order. It is optional.
///
/// A single privatization recipe can be used for multiple operand if they have
/// the same type and do not require a specific default initialization.
///
/// Example:
///
/// ```mlir
/// acc.firstprivate.recipe @firstprivate_memref : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to create and
///   // initialize the copy. It yields the privatized copy.
///   %alloca = memref.alloca() : memref<10x20xf32>
///   acc.yield %alloca : memref<10x20xf32>
/// } copy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // copy region contains a sequence of operations to copy the initial value
///   // of the firstprivate value to the newly created value.
///   memref.copy %original, %privatized : memref<10x20xf32> to memref<10x20xf32>
///   acc.terminator
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.firstprivate.recipe @firstprivate_slice : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } copy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Copy the slice portion from original to privatized
///   %lb_inner = acc.get_lowerbound %bounds_inner : (!acc.data_bounds_ty) -> index
///   %lb_outer = acc.get_lowerbound %bounds_outer : (!acc.data_bounds_ty) -> index
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %subview = memref.subview %original[%lb_outer, %lb_inner][%extent_outer, %extent_inner][1, 1]
///     : memref<10x20xf32> to memref<?x?xf32, strided<[20, 1], offset: ?>>
///   // Copy subview to privatized...
///   acc.terminator
/// }
///
/// // The privatization symbol is then used in the corresponding operation.
/// acc.parallel firstprivate(@firstprivate_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
#[mlir::op("acc.firstprivate.recipe", format = "$sym_name `:` $type attr-dict-with-keyword `init` $initRegion `copy` $copyRegion (`destroy` $destroyRegion^)?", traits(AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "type" = C::Type(None)))]
pub struct FirstprivateRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "copyRegion")]
    pub copy_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}
