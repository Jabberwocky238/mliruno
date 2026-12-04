#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.tile`: OpenMP tile operation
///
/// Represents the OpenMP tile directive introduced in OpenMP 5.1.
///
/// The construct partitions the logical iteration space of the affected loops
/// into equally-sized tiles, then creates two sets of nested loops. The outer
/// loops, called the grid loops, iterate over all tiles. The inner loops,
/// called the intratile loops, iterate over the logical iterations of a tile.
/// The sizes clause determines the size of a tile.
///
/// Currently, the affected loops must be rectangular (the tripcount of the
/// inner loop must not depend on any iv of an surrounding affected loop) and
/// perfectly nested (except for the innermost affected loop, no operations
/// other than the nested loop and the terminator in the loop body).
///
/// The `sizes` clauses defines the size of a grid over a multi-dimensional
/// logical iteration space. This grid is used for loop transformations such as
/// `tile` and `strip`. The size per dimension can be a variable, but only
/// values that are not at least 2 make sense. It is not specified what happens
/// when smaller values are used, but should still result in a loop nest that
/// executes each logical iteration once.
#[mlir::op("omp.tile", format = "custom<LoopTransformClis>($generatees, $applyees) oilist( `sizes` `(` $sizes `:` type($sizes) `)` ) attr-dict", traits(AttrSizedOperandSegments))]
pub struct TileOp<'a> {
    #[slot(generatees_ty)]
    pub generatees: Vec<ValueId>,
    #[slot(applyees_ty)]
    pub applyees: Vec<ValueId>,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    #[dtype(is = "!omp.cli")]
    pub generatees_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub applyees_ty: Type<'a>,
    pub sizes_ty: Vec<Type<'a>>,
}
