#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.yield`: Yield values to parent operation
///
/// The `affine.yield` yields zero or more SSA values from an affine op region and
/// terminates the region. The semantics of how the values yielded are used
/// is defined by the parent operation.
/// If `affine.yield` has any operands, the operands must match the parent
/// operation's results.
/// If the parent operation defines no values, then the `affine.yield` may be
/// left out in the custom syntax and the builders will insert one implicitly.
/// Otherwise, it has to be present in the syntax to indicate which values are
/// yielded.
#[mlir::op("affine.yield", format = "attr-dict ($operands^ `:` type($operands))?", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, MemRefsNormalizable, ReturnLike), effects())]
pub struct AffineYieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}
