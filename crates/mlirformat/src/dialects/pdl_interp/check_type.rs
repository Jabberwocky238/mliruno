#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_type`: Compare a type to a known value
///
/// `pdl_interp.check_type` operations compare a type with a statically known
/// type. On success, this operation branches to the true destination, otherwise
/// the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_type %type is i32 -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.check_type", format = "$value `is` $type attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("type" = C::Type(None)))]
pub struct CheckTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.type")]
    pub value_ty: Type<'a>,
}
