#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xegpu.truncf`: It performs floating point truncation from higher precision to lower precision.
///
/// The `xegpu.truncf` operation truncates floating point values from a higher
/// precision type to a lower precision type.
/// Converts `f16` and `bf16` to microscaling float types.
/// Rounding mode defaults to round to nearest even.
///
/// Example:
/// ```mlir
///   %res = xegpu.truncf %src : vector<16xf16> -> vector<16xf8E5M2>
/// ```
#[mlir::op("xegpu.truncf", format = "$source attr-dict `:` qualified(type($source)) `->` qualified(type($result))", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), kinds(operands = [K::Vector], results = [K::Vector]))]
pub struct TruncfOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}
