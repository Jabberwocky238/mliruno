#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.extract`: Extract the item at the specified index in a range
///
/// `pdl_interp.extract` operations are used to extract an item from a range
/// at the specified index. If the index is out of range, returns null.
///
/// Example:
///
/// ```mlir
/// // Extract the value at index 1 from a range of values.
/// %ops = pdl_interp.extract 1 of %values : !pdl.value
/// ```
#[mlir::op("pdl_interp.extract", format = "$index `of` $range `:` type($result) attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("index" = C::Int { width: 32, sign: Sign::Signless, min: Some(0), cases: None }))]
pub struct ExtractOp<'a> {
    #[slot(range_ty)]
    pub range: ValueId,
    #[attr(int = "i32")]
    pub index: Attribute<'a>,
    #[dtype(range = result, strip = "pdl.range")]
    pub range_ty: Type<'a>,
    pub result: Type<'a>,
}
