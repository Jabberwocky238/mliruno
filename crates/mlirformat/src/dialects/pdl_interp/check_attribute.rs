#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.check_attribute`: Check the value of an `Attribute`
///
/// `pdl_interp.check_attribute` operations compare the value of a given
/// attribute with a constant value. On success, this operation branches to the
/// true destination, otherwise the false destination is taken.
///
/// Example:
///
/// ```mlir
/// pdl_interp.check_attribute %attr is 10 -> ^matchDest, ^failureDest
/// ```
#[mlir::op("pdl_interp.check_attribute", format = "$attribute `is` $constantValue attr-dict `->` $trueDest `,` $falseDest", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct CheckAttributeOp<'a> {
    #[slot(attribute_ty)]
    pub attribute: ValueId,
    #[attr(name = "constantValue")]
    pub constant_value: Attribute<'a>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[dtype(is = "!pdl.attribute")]
    pub attribute_ty: Type<'a>,
}
