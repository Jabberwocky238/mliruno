#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Undef`: Make an intermediate object whose value is undefined.
///
/// Result Type is the type of object to make.
///
/// Each consumption of Result `<id>` yields an arbitrary, possibly different
/// bit pattern or abstract value resulting in possibly different concrete,
/// abstract, or opaque values.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.Undef : f32
/// %1 = spirv.Undef : !spirv.struct<!spirv.array<4 x vector<4xi32>>>
/// ```
#[mlir::op("spirv.Undef", format = "attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct UndefOp<'a> {
    pub result: Type<'a>,
}
