#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.ordered`: ordered construct without region
///
/// The ordered construct without region is a stand-alone directive that
/// specifies cross-iteration dependencies in a doacross loop nest.
///
/// The `doacross_depend_type` attribute refers to either the DEPEND(SOURCE)
/// clause or the DEPEND(SINK: vec) clause.
///
/// The `doacross_num_loops` attribute specifies the number of loops in the
/// doacross nest.
///
/// The `doacross_depend_vars` is a variadic list of operands that specifies the
/// index of the loop iterator in the doacross nest for the DEPEND(SOURCE)
/// clause or the index of the element of "vec" for the DEPEND(SINK: vec)
/// clause. It contains the operands in multiple "vec" when multiple
/// DEPEND(SINK: vec) clauses exist in one ORDERED directive.
#[mlir::op("omp.ordered", format = "( `depend_type` `` $doacross_depend_type^)? ( `depend_vec` `(` $doacross_depend_vars^ `:` type($doacross_depend_vars) `)` )? attr-dict", ods("doacross_depend_type" = C::DialectCases("omp.clause_depend", Pick::OneOf(&["dependsource", "dependsink"]))))]
pub struct OrderedOp<'a> {
    #[slot(doacross_depend_vars_ty)]
    pub doacross_depend_vars: Vec<ValueId>,
    #[attr(dialect = "omp<clause_depend")]
    pub doacross_depend_type: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub doacross_num_loops: Option<Attribute<'a>>,
    pub doacross_depend_vars_ty: Vec<Type<'a>>,
}
