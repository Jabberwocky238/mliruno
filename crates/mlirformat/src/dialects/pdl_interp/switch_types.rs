#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_types`: Switch on a range of `Type` values
///
/// `pdl_interp.switch_types` operations compare a range of types with a set of
/// statically known ranges. If the value matches one of the provided case
/// values the destination for that case value is taken, otherwise the default
/// destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_types %type is [[i32], [i64, i64]] -> ^i32Dest, ^i64Dest, ^defaultDest
/// ```
#[mlir::op("pdl_interp.switch_types", format = "$value `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct SwitchTypesOp<'a> {
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.range<type>", strip = "pdl.range")]
    pub value_ty: Type<'a>,
}
