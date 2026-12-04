#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.private`: Provides declaration of [first]private logic.
///
/// This operation provides a declaration of how to implement the
/// [first]privatization of a variable. The dialect users should provide
/// which type should be allocated for this variable. The allocated (usually by
/// alloca) variable is passed to the initialization region which does everything
/// else (e.g. initialization of Fortran runtime descriptors). Information about
/// how to initialize the copy from the original item should be given in the
/// copy region, and if needed, how to deallocate memory (allocated by the
/// initialization region) in the dealloc region.
///
/// Examples:
///
/// * `private(x)` would not need any regions because no initialization is
///   required by the standard for i32 variables and this is not firstprivate.
/// ```mlir
/// omp.private {type = private} @x.privatizer : i32
/// ```
///
/// * `firstprivate(x)` would be emitted as:
/// ```mlir
/// omp.private {type = firstprivate} @x.privatizer : i32 copy {
/// ^bb0(%arg0: !fir.ref<i32>, %arg1: !fir.ref<i32>):
/// // %arg0 is the original host variable.
/// // %arg1 represents the memory allocated for this private variable.
/// ... copy from host to the privatized clone ....
/// omp.yield(%arg1 : !fir.ref<i32>)
/// }
/// ```
///
/// * `private(x)` for "allocatables" would be emitted as:
/// ```mlir
/// omp.private {type = private} @x.privatizer : !some.type init {
/// ^bb0(%arg0: !some.pointer<!some.type>, %arg1: !some.pointer<!some.type>):
/// // initialize %arg1, using %arg0 as a mold for allocations.
/// // For example if %arg0 is a heap allocated array with a runtime determined
/// // length and !some.type is a runtime type descriptor, the init region
/// // will read the array length from %arg0, and heap allocate an array of the
/// // right length and initialize %arg1 to contain the array allocation and
/// // length.
/// omp.yield(%arg1 : !some.pointer<!some.type>)
/// } dealloc {
/// ^bb0(%arg0: !some.pointer<!some.type>):
/// // ... deallocate memory allocated by the init region...
/// // In the example above, this will free the heap allocated array data.
/// omp.yield
/// }
/// ```
///
/// There are no restrictions on the body except for:
/// - The `dealloc` regions has a single argument.
/// - The `init` & `copy` regions have 2 arguments.
/// - All three regions are terminated by `omp.yield` ops.
/// The above restrictions and other obvious restrictions (e.g. verifying the
/// type of yielded values) are verified by the custom op verifier. The actual
/// contents of the blocks inside all regions are not verified.
///
/// Instances of this op would then be used by ops that model directives that
/// accept data-sharing attribute clauses.
///
/// The `sym_name` attribute provides a symbol by which the privatizer op can be
/// referenced by other dialect ops.
///
/// The `type` attribute is the type of the value being privatized. This type
/// will be implicitly allocated in MLIR->LLVMIR conversion and passed as the
/// second argument to the init region. Therefore the type of arguments to
/// the regions should be a type which represents a pointer to `type`.
///
/// The `data_sharing_type` attribute specifies whether privatizer corresponds
/// to a `private` or a `firstprivate` clause.
#[mlir::op("omp.private", format = "$data_sharing_type $sym_name `:` $type (`init` $init_region^)? (`copy` $copy_region^)? (`dealloc` $dealloc_region^)? attr-dict", traits(IsIsolatedFromAbove), ods("sym_name" = C::Str, "data_sharing_type" = C::DialectCases("omp.data_sharing_type", Pick::OneOf(&["private", "firstprivate"]))))]
pub struct PrivateClauseOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub data_sharing_type: Attribute<'a>,
    pub init_region: RegionId,
    pub copy_region: RegionId,
    pub dealloc_region: RegionId,
}
