#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.ARM.Graph`: Declare or define a SPIR-V graph
///
/// This op declares or defines a SPIR-V graph using one region, which
/// contains one or more blocks.
///
/// This op is not allowed to implicitly capture global values, and all external
/// references must use function arguments or symbol references. This op itself
/// defines a symbol that is unique in the enclosing module op.
///
/// Note that this op does not have a 1:1 mapping to the SPIR-V ops representing
/// a graph. Indeed during serialization a single GraphARMOp is serialized into
/// several different SPIR-V ops: OpGraphARM, OpGraphInputARM and OpGraphEndARM.
/// There are as many occurences of OpGraphInputARM ops as many inputs in the
/// graph. Deserialization maps that set of operations into a single GraphARMOp.
///
/// This op itself takes no operands and generates no results. Its region
/// can take zero or more arguments and return one or more values.
///
/// ```text
/// spv-graph-arm-op ::= `spirv.ARM.Graph` function-signature
///                     region
/// ```
///
/// #### Example:
///
/// ```mlir
/// spirv.ARM.Graph @graph(%arg0: !spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16> {
///     spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi16>
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "spirv.ARM.Graph",
    verifier,
    custom,
    traits(
        AutomaticAllocationScope,
        IsIsolatedFromAbove
    ),
    ods(
        "entry_point" = C::Bool,
        "sym_name" = C::Str
    )
)]
pub struct GraphARMOp<'a> {
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub entry_point: Option<Attribute<'a>>,
    pub sym_name: Attribute<'a>,
    pub body: RegionId,
}

/// `spirv.ARM.Graph @g(%a: t) -> r attributes {..} { .. }`
impl<'a> crate::Parse<'a> for GraphARMOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func_as::<GraphARMOp<'a>, O>(p, None, &[], &mut crate::op::NoExtra, false)
    }
}

impl<'a> crate::Print<'a> for GraphARMOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::op::print_func_as(self, op, p, None, &[], &[], |_| Ok(()), false)
    }
}

impl<'a> crate::VerifyOp<'a> for GraphARMOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::in_module(v)?;
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_graph_doc {
            input: r#"spirv.ARM.Graph @graph(%arg0: !spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16> {
    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi16>
}
"#,
            custom: r#"module {
  spirv.ARM.Graph @graph(%arg0: !spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16> {
    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<14x19xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16>, sym_name = "graph"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<14x19xi16>):
    "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<14x19xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_graph_cover_0 {
            input: r#"spirv.ARM.Graph @interface_var(%arg: !spirv.arm.tensor<1xf32> {spirv.interface_var_abi = #spirv.interface_var_abi<(0, 0)>}) -> (
    !spirv.arm.tensor<1xf32> {spirv.interface_var_abi = #spirv.interface_var_abi<(0, 1)>}
) { spirv.ARM.GraphOutputs %arg : !spirv.arm.tensor<1xf32> }
"#,
            custom: r#"module {
  spirv.ARM.Graph @interface_var(%arg0: !spirv.arm.tensor<1xf32> {spirv.interface_var_abi = #spirv.interface_var_abi<(0, 0)>}) -> (!spirv.arm.tensor<1xf32> {spirv.interface_var_abi = #spirv.interface_var_abi<(0, 1)>}) {
    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{arg_attrs = [{spirv.interface_var_abi = #spirv.interface_var_abi<(0, 0)>}], function_type = (!spirv.arm.tensor<1xf32>) -> !spirv.arm.tensor<1xf32>, res_attrs = [{spirv.interface_var_abi = #spirv.interface_var_abi<(0, 1)>}], sym_name = "interface_var"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<1xf32>):
    "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_graph_variant7_hand_cover_0 {
            input: r#"spirv.module Logical Vulkan requires #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph]> {
  spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1xi8>) -> (!spirv.arm.tensor<1xi8>) attributes {entry_point = true} {
    spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1xi8>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical Vulkan requires #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph]> {
    spirv.ARM.Graph @g(%arg0: !spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1xi8> attributes {entry_point = true} {
      spirv.ARM.GraphOutputs %arg0 : !spirv.arm.tensor<1xi8>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<Vulkan>, vce_triple = #spirv.vce<v1.6, [VulkanMemoryModel, Shader, Int8, TensorsARM, GraphARM], [SPV_ARM_tensors, SPV_ARM_graph]>}> ({
    "spirv.ARM.Graph"() <{entry_point = true, function_type = (!spirv.arm.tensor<1xi8>) -> !spirv.arm.tensor<1xi8>, sym_name = "g"}> ({
    ^bb0(%arg0: !spirv.arm.tensor<1xi8>):
      "spirv.ARM.GraphOutputs"(%arg0) : (!spirv.arm.tensor<1xi8>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for GraphARMOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for GraphARMOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for GraphARMOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for GraphARMOp<'a> {}
