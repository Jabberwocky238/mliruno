#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.is_not_null`: Check if a positional value is non-null
///
/// `pdl_interp.is_not_null` operations check that a positional value or range
/// exists. For ranges, this does not mean that the range was simply empty. On
/// success, this operation branches to the true destination. Otherwise, the
/// false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.is_not_null %value : !pdl.value -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.is_not_null", format = "$value `:` type($value) attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct IsNotNullOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    pub value_ty: Type<'a>,
}
