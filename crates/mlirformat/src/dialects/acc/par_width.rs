#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.par_width`: Specify parallel width for a GPU dimension
///
/// The `acc.par_width` operation specifies the parallel width for a
/// given GPU parallel dimension. It is used as an input to
/// `acc.compute_region` to define the launch configuration.
///
/// The optional `launchArg` operand provides a known width value. When
/// absent, the width is unknown and must be determined later (either at
/// compile time by analysis or at runtime).
///
/// Examples:
///
/// ```mlir
/// // Known width from SSA value
/// %w1 = acc.par_width %vector_len {par_dim = #acc.par_dim<thread_x>}
///
/// // Unknown width (to be computed later)
/// %w2 = acc.par_width {par_dim = #acc.par_dim<block_x>}
/// ```
#[mlir::op("acc.par_width", format = "($launchArg^)? attr-dict", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(results = [K::Index]))]
pub struct ParWidthOp<'a> {
    #[slot(launch_arg_ty, name = "launchArg")]
    pub launch_arg: Vec<ValueId>,
    #[attr(dialect = "acc.par_dim")]
    pub par_dim: Attribute<'a>,
    #[dtype(is = index)]
    pub launch_arg_ty: Type<'a>,
    #[dtype(is = index)]
    pub output: Type<'a>,
}
