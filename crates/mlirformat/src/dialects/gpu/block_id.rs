#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns the block id, i.e. the index of the current block within the grid
/// along the x, y, or z `dimension`.
///
/// Example:
///
/// ```mlir
/// %bIdY = gpu.block_id y
/// ```
///
/// If `upper_bound` is set, or if one can be inferred from `known_grid_size`-type
/// annotations in context, executions where the block index in `dimension` would
/// be greater than or equal to that bound cause undefined behavior. `upper_bound`
/// takes priority over bounds inferrable from context.
///
/// There is an implicit upper bound of `kMaxDim` (currently uint32_t::max).
#[mlir::op("gpu.block_id", format = "$dimension (`upper_bound` $upper_bound^)? attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("dimension" = C::DialectCases("gpu.dim", Pick::OneOf(&["x", "y", "z"])), "upper_bound" = C::Index), kinds(results = [K::Index]))]
pub struct BlockIdOp<'a> {
    #[attr(dialect = "gpu<dim")]
    pub dimension: Attribute<'a>,
    #[attr(int = "index")]
    pub upper_bound: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}
