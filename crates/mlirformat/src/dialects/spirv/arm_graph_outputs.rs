#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ARM.GraphOutputs`: Define graph outputs.
///
/// Values are the graph outputs values and must match the GraphOutputs Type
/// operand of the OpTypeGraphARM type of the OpGraphARM body this
/// instruction is in.
///
/// This instruction must be the last instruction in a block.
///
/// #### Example:
///
/// ```mlir
/// spirv.ARM.Graph @graph(%arg0 : !spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16> {
///     spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi16>
/// }
/// ```
#[mlir::op("spirv.ARM.GraphOutputs", format = "$value attr-dict `:` type($value)", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct GraphOutputsARMOp<'a> {
    #[slot(value_ty)]
    pub value: Vec<ValueId>,
    pub value_ty: Vec<Type<'a>>,
}
