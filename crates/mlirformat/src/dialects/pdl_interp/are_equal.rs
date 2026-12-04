#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.are_equal`: Check if two positional values or ranges are equivalent
///
/// `pdl_interp.are_equal` operations compare two positional values for
/// equality. On success, this operation branches to the true destination,
/// otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.are_equal %result1, %result2 : !pdl.value -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.are_equal", format = "$lhs `,` $rhs `:` type($lhs) attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator, SameTypeOperands), effects())]
pub struct AreEqualOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    pub lhs_ty: Type<'a>,
}
