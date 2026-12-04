#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.iterator`: OpenMP iterator modifier
///
/// The result of `omp.iterator` is an abstract handle of type
/// `!omp.iterated<T>`, representing the list of yielded values. This handle
/// can be directly consumed by OpenMP clauses that accept iterator modifiers,
/// such as `affinity`, `map`, `to`, `from`, or `depend`.
///
/// Example:
///   %it = omp.iterator(%i, %j) =
///     (%lb_i to %ub_i step %st_i, %lb_j to %ub_j step %st_j) {
///     %addr = ...
///     omp.yield(%addr)
///   } -> !omp.iterated<ptr>
#[mlir::op("omp.iterator", format = "`(` custom<IteratorHeader>($region, $loop_lower_bounds, $loop_upper_bounds, $loop_steps, type($loop_lower_bounds), type($loop_upper_bounds), type($loop_steps)) `->` qualified(type($iterated)) attr-dict", results(iterated), traits(AttrSizedOperandSegments, SingleBlock), ods("loop_inclusive" = C::Unit))]
pub struct IteratorOp<'a> {
    #[slot(loop_lower_bounds_ty)]
    pub loop_lower_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_upper_bounds: Vec<ValueId>,
    #[slot(loop_lower_bounds_ty)]
    pub loop_steps: Vec<ValueId>,
    pub loop_inclusive: bool,
    pub region: RegionId,
    pub loop_lower_bounds_ty: Vec<Type<'a>>,
    #[dtype(strip = "omp.iterated")]
    pub iterated: Type<'a>,
}
