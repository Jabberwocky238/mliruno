#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.switch_attribute`: Switch on the value of an `Attribute`
///
/// `pdl_interp.switch_attribute` operations compare the value of a given
/// attribute with a set of constant attributes. If the value matches one of the
/// provided case values the destination for that case value is taken, otherwise
/// the default destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.switch_attribute %attr to [10, true](^10Dest, ^trueDest) -> ^defaultDest
/// ```
#[mlir::op("pdl_interp.switch_attribute", format = "$attribute `to` $caseValues `(` $cases `)` attr-dict `->` $defaultDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct SwitchAttributeOp<'a> {
    #[slot(attribute_ty)]
    pub attribute: ValueId,
    #[attr(name = "caseValues")]
    pub case_values: Attribute<'a>,
    #[successor(name = "defaultDest")]
    pub default_dest: BlockId,
    #[successor]
    pub cases: Vec<BlockId>,
    #[dtype(is = "!pdl.attribute")]
    pub attribute_ty: Type<'a>,
}
