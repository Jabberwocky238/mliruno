#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.yield`: loop yield and termination operation
///
/// The `scf.yield` operation yields an SSA value from the SCF dialect op region and
/// terminates the regions. The semantics of how the values are yielded is
/// defined by the parent operation.
/// If `scf.yield` has any operands, the operands must match the parent
/// operation's results.
/// If the parent operation defines no values, then the `scf.yield` may be
/// left out in the custom syntax and the builders will insert one implicitly.
/// Otherwise, it has to be present in the syntax to indicate which values are
/// yielded.
#[mlir::op("scf.yield", format = "attr-dict ($results^ `:` type($results))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, HasParent = [crate::dialects::scf::ExecuteRegion, crate::dialects::scf::For, crate::dialects::scf::If, crate::dialects::scf::IndexSwitch, crate::dialects::scf::While], IsTerminator, ReturnLike), effects())]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}
