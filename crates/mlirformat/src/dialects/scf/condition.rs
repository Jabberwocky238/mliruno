#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from scf.gen.rs ----

/// `scf.condition`: loop continuation condition
///
/// This operation accepts the continuation (i.e., inverse of exit) condition
/// of the `scf.while` construct. If its first argument is true, the "after"
/// region of `scf.while` is executed, with the remaining arguments forwarded
/// to the entry block of the region. Otherwise, the loop terminates.
#[mlir::op("scf.condition", format = "`(` $condition `)` attr-dict ($args^ `:` type($args))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::scf::While], IsTerminator), effects())]
pub struct ConditionOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub args_ty: Vec<Type<'a>>,
}
