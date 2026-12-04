#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.Expect`: Provides a hint to the optimizer that the value is likely to equal the expected value.
///
/// Result Type must be a scalar or vector of integer type or Boolean type.
///
/// Value and Expected Value must be of Result Type. Result is the same as
/// Value.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %2 = spirv.KHR.Expect %0, %1 : i32
/// %5 = spirv.KHR.Expect %3, %4 : vector<4xi1>
/// ```
#[mlir::op("spirv.KHR.Expect", format = "$value `,` $expectedValue attr-dict `:` type($result)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct KHRExpectOp<'a> {
    #[slot(result)]
    pub value: ValueId,
    #[slot(result, name = "expectedValue")]
    pub expected_value: ValueId,
    pub result: Type<'a>,
}
