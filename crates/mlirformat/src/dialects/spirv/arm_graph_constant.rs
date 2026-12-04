#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ARM.GraphConstant`: Declare a graph constant.
///
/// Declare a graph constant.
/// Result Type must be an OpTypeTensorARM.
/// GraphConstantID must be a 32-bit integer literal.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.ARM.GraphConstant { graph_constant_id = 42 : i32 } : !spirv.arm.tensor<2x3xi16>
/// ```
///
/// GraphConstantID is a unique identifier which is use to map the contants
/// defined by GraphConstantARM in the SPIRV module with the one provided at
/// shader creation time via the VkDataGraphPipelineShaderModuleCreateInfoARM.
/// That Vulkan structure provides a list of VkDataGraphPipelineConstantARM
/// which contains the bindings from id to data. (For more details see
/// https://registry.khronos.org/vulkan/specs/latest/html/vkspec.html#graphs)
#[mlir::op("spirv.ARM.GraphConstant", format = "attr-dict `:` type($output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("graph_constant_id" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct GraphConstantARMOp<'a> {
    #[attr(int = "i32")]
    pub graph_constant_id: Attribute<'a>,
    pub output: Type<'a>,
}
