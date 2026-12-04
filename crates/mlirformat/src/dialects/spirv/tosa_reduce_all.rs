#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.Tosa.ReduceAll`: Reduce All operator.
///
/// Reduces a tensor along the given axis with a Logical AND operation.
///
/// References:
///   * https://github.khronos.org/SPIRV-Registry/extended/TOSA.001000.1.html#_reduce_all
///   * https://www.mlplatform.org/tosa/tosa_spec_1_0_1.html#_reduce_all
///
/// #### Example:
/// ```mlir
/// %1 = spirv.Tosa.ReduceAll axis = 2, %input1 : !spirv.arm.tensor<18x22x23x12xi1> -> !spirv.arm.tensor<18x22x1x12xi1>
/// ```
#[mlir::op("spirv.Tosa.ReduceAll", format = "`axis` `=` $axis `,` $input attr-dict `:` qualified(type($input)) `->` qualified(type($output))", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct TosaReduceAllOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub axis: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output: Type<'a>,
}
