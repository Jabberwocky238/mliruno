#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.solver`: create a solver instance within a lifespan
///
/// This operation defines an SMT context with a solver instance. SMT operations
/// are only valid when being executed between the start and end of the region
/// of this operation. Any invocation outside is undefined. However, they do not
/// have to be direct children of this operation. For example, it is allowed to
/// have SMT operations in a `func.func` which is only called from within this
/// region. No SMT value may enter or exit the lifespan of this region (such
/// that no value created from another SMT context can be used in this scope and
/// the solver can deallocate all state required to keep track of SMT values at
/// the end).
///
/// As a result, the region is comparable to an entire SMT-LIB script, but
/// allows for concrete operations and control-flow. Concrete values may be
/// passed in and returned to influence the computations after the `smt.solver`
/// operation.
///
/// Example:
/// ```mlir
/// %0:2 = smt.solver (%in) {smt.some_attr} : (i8) -> (i8, i32) {
/// ^bb0(%arg0: i8):
///   %c = smt.declare_fun "c" : !smt.bool
///   smt.assert %c
///   %1 = smt.check sat {
///     %c1_i32 = arith.constant 1 : i32
///     smt.yield %c1_i32 : i32
///   } unknown {
///     %c0_i32 = arith.constant 0 : i32
///     smt.yield %c0_i32 : i32
///   } unsat {
///     %c-1_i32 = arith.constant -1 : i32
///     smt.yield %c-1_i32 : i32
///   } -> i32
///   smt.yield %arg0, %1 : i8, i32
/// }
/// ```
#[mlir::op("smt.solver", format = "`(` $inputs `)` attr-dict `:` functional-type($inputs, $results) $bodyRegion", results(results), traits(IsIsolatedFromAbove, SingleBlock, SingleBlockImplicitTerminator = YieldOp))]
pub struct SolverOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
