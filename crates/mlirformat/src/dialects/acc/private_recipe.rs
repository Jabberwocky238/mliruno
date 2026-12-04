#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.private.recipe`: privatization recipe
///
/// Declares an OpenACC privatization recipe. The operation requires one
/// mandatory and one optional region.
///
///   1. The initializer region specifies how to allocate and initialize a new
///      private value. For example in Fortran, a derived-type might have a
///      default initialization. The region has an argument that contains the
///      original value that needs to be privatized, followed by bounds arguments
///      (if any) in order from innermost to outermost dimension. The region
///      must yield the privatized copy.
///   2. The destroy region specifies how to destruct the value when it reaches
///      its end of life. It takes the original value, the privatized value, and
///      bounds arguments (if any) in the same order as the init region.
///
/// A single privatization recipe can be used for multiple operand if they have
/// the same type and do not require a specific default initialization.
///
/// Example:
///
/// ```mlir
/// acc.private.recipe @privatization_memref : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>):
///   // init region contains a sequence of operations to create and
///   // initialize the copy. It yields the privatized copy.
///   %alloca = memref.alloca() : memref<10x20xf32>
///   acc.yield %alloca : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>):
///   // destroy region is empty since alloca is automatically cleaned up
///   acc.terminator
/// }
///
/// // Example with bounds for array slicing:
/// acc.private.recipe @privatization_slice : memref<10x20xf32> init {
/// ^bb0(%original: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Extract bounds and create appropriately sized allocation
///   %extent_inner = acc.get_extent %bounds_inner : (!acc.data_bounds_ty) -> index
///   %extent_outer = acc.get_extent %bounds_outer : (!acc.data_bounds_ty) -> index
///   %slice_alloc = memref.alloca(%extent_outer, %extent_inner) : memref<?x?xf32>
///   // ... base pointer adjustment logic ...
///   acc.yield %result : memref<10x20xf32>
/// } destroy {
/// ^bb0(%original: memref<10x20xf32>, %privatized: memref<10x20xf32>, %bounds_inner: !acc.data_bounds_ty, %bounds_outer: !acc.data_bounds_ty):
///   // Cleanup is automatic for alloca-based allocations
///   acc.terminator
/// }
///
/// // The privatization symbol is then used in the corresponding operation.
/// acc.parallel private(@privatization_memref -> %a : memref<10x20xf32>) {
/// }
/// ```
#[mlir::op("acc.private.recipe", format = "$sym_name `:` $type attr-dict-with-keyword `init` $initRegion (`destroy` $destroyRegion^)?", traits(AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "type" = C::Type(None)))]
pub struct PrivateRecipeOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[region(name = "initRegion")]
    pub init_region: RegionId,
    #[region(name = "destroyRegion")]
    pub destroy_region: RegionId,
}
