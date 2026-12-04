#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_types`: Compare a range of types to a range of known values
///
/// `pdl_interp.check_types` operations compare a range of types with a
/// statically known range of types. On success, this operation branches
/// to the true destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_types %type are [i32, i64] -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.check_types", format = "$value `are` $types attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("types" = C::TypeArray))]
pub struct CheckTypesOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    pub types: Attribute<'a>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.range<type>", strip = "pdl.range")]
    pub value_ty: Type<'a>,
}
