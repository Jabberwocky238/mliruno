#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the number of thread blocks in the grid along the x, y, or z
/// `dimension`.
///
/// Example:
///
/// ```mlir
/// %gDimZ = gpu.grid_dim z
/// ```
///
///
/// If `known_grid_size` is set on an this operation's enclosing `gpu.func`,
/// or `gpu.known_grid_size` is set on an enclosing `FunctionOpInterface`
/// implementor, or if the enclosing `gpu.launch` specifies a constant size for
/// `dimension`'s grid length, these contextual facts may be used to infer that this
/// operation has a constant value, though such a transformation will not be
/// performed by canonicalization or the default constant folder. Executions which
/// cause that constant-value assumption to be false incur undefined behavior.
///
/// If `upper_bound` is set, executions where the grid size in `dimension` would
/// exceed `upper_bound` cause undefined behavior.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op("gpu.grid_dim", format = "$dimension (`upper_bound` $upper_bound^)? attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dimension" = C::DialectCases("gpu.dim", Pick::OneOf(&["x", "y", "z"])), "upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct GridDimOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
