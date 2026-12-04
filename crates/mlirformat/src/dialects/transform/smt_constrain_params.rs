#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.smt.constrain_params`: Express contraints on params interpreted as symbolic values
///
/// Allows expressing constraints on params using the SMT dialect.
///
/// Each Transform-dialect param provided as an operand has a corresponding
/// argument of SMT-type in the region. The SMT-Dialect ops in the region use
/// these params-as-SMT-vars as operands, thereby expressing relevant
/// constraints on their allowed values.
///
/// Computations w.r.t. passed-in params can also be expressed through the
/// region's SMT-ops. Namely, the constraints express relationships to other
/// SMT-variables which can then be yielded from the region (with `smt.yield`).
///
/// The semantics of this op is that all the ops in the region together express
/// a constraint on the params-interpreted-as-smt-vars. The op fails in case the
/// expressed constraint is not satisfiable per SMTLIB semantics. Otherwise the
/// op succeeds and any one satisfying assignment is used to map the
/// SMT-variables yielded in the region to `transform.param`s.
///
/// ---
///
/// TODO: currently the operational semantics per the Transform interpreter is
/// to always fail. The intention is build out support for hooking in your own
/// operational semantics so you can invoke your favourite solver to determine
/// satisfiability of the corresponding constraint problem.
#[mlir::op("transform.smt.constrain_params", format = "`(` $params `)` attr-dict `:` functional-type($params, $results) $body", results(results))]
pub struct ConstrainParamsOp<'a> {
    #[slot(params_ty)]
    pub params: Vec<ValueId>,
    pub body: RegionId,
    pub params_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
