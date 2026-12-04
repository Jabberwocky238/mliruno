#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `smt.set_logic`: set the logic for the SMT solver
#[mlir::op("smt.set_logic", format = "$logic attr-dict", traits(HasParent = [SolverOp]), ods("logic" = C::Str))]
pub struct SetLogicOp<'a> {
    pub logic: Attribute<'a>,
}
