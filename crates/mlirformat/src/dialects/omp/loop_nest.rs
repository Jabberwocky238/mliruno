#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.loop_nest`: rectangular loop nest
///
/// This operation represents a rectangular loop nest which may be collapsed
/// and/or tiled. For each rectangular loop of the nest represented by an
/// instance of this operation, lower and upper bounds, as well as a step
/// variable, must be defined. The collapse clause specifies how many loops
/// that should be collapsed (1 if no collapse is done) after any tiling is
/// performed. The tiling sizes is represented by the tile sizes clause.
///
/// The lower and upper bounds specify a half-open range: the range includes the
/// lower bound but does not include the upper bound. If the `loop_inclusive`
/// attribute is specified then the upper bound is also included.
///
/// The body region can contain any number of blocks. The region is terminated
/// by an `omp.yield` instruction without operands. The induction variables,
/// represented as entry block arguments to the loop nest operation's single
/// region, match the types of the `loop_lower_bounds`, `loop_upper_bounds` and
/// `loop_steps` arguments.
///
/// ```mlir
/// omp.loop_nest (%i1, %i2) : i32 = (%c0, %c0) to (%c10, %c10) step (%c1, %c1) collapse(2) tiles(5,5) {
///   %a = load %arrA[%i1, %i2] : memref<?x?xf32>
///   %b = load %arrB[%i1, %i2] : memref<?x?xf32>
///   %sum = arith.addf %a, %b : f32
///   store %sum, %arrC[%i1, %i2] : memref<?x?xf32>
///   omp.yield
/// }
/// ```
///
/// This is a temporary simplified definition of a loop based on existing OpenMP
/// loop operations intended to serve as a stopgap solution until the long-term
/// representation of canonical loops is defined. Specifically, this operation
/// is intended to serve as a unique source for loop information during the
/// transition to making `omp.distribute`, `omp.simd`, `omp.taskloop.wrapper` and
/// `omp.wsloop` wrapper operations. It is not intended to help with the
/// addition of support for loop transformations, non-rectangular loops and
/// non-perfectly nested loops.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("omp.loop_nest", segments = "none", traits(HasRecursiveMemoryEffects), ods("loop_inclusive" = C::Unit, "tile_sizes" = C::DenseArray { elem: Elem::Int(64), order: None, min: None }))]
pub struct LoopNestOp<'a> {
    #[slot(loop_lower_bounds_ty)]
    pub loop_lower_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_upper_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_steps: Vec<ValueId>,
    #[attr(int = "i64", default = "1", optional)]
    pub collapse_num_loops: Option<Attribute<'a>>,
    pub loop_inclusive: bool,
    #[attr(dense = "i64")]
    pub tile_sizes: Option<Attribute<'a>>,
    pub region: RegionId,
    pub loop_lower_bounds_ty: Vec<Type<'a>>,
}
