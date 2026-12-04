#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_type`: Switch on a `Type` value
///
/// `pdl_interp.switch_type` operations compare a type with a set of statically
/// known types. If the value matches one of the provided case values the
/// destination for that case value is taken, otherwise the default destination
/// is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_type %type to [i32, i64] -> ^i32Dest, ^i64Dest, ^defaultDest
/// ```
#[mlir::op("pdl_interp.switch_type", format = "$value `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects(), ods("caseValues" = C::TypeArray))]
pub struct SwitchTypeOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.type")]
    pub value_ty: Type<'a>,
}
