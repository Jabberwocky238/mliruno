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
#[mlir::op(
    "spirv.ARM.GraphOutputs",
    format = "$value attr-dict `:` type($value)",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects(),
    types("value" = Tp::Dialect("spirv.arm.tensor"))
)]
pub struct GraphOutputsARMOp<'a> {
    #[slot(value_ty)]
    pub value: Vec<ValueId>,
    pub value_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_graphoutputs_doc {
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
        reject_verify arm_graphoutputs_cover_0 {
            input: r#""builtin.module"() ({
  "spirv.ARM.Graph"() <{function_type = (!spirv.arm.tensor<14x19xi16>) -> !spirv.arm.tensor<14x19xi16>, sym_name = "graph"}> ({
  ^bb0(%arg0: !spirv.arm.tensor<14x19xi16>):
    "spirv.ARM.GraphOutputs"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.ARM.Graph' op attribute 'function_type' failed to satisfy constraint: type attribute of graph type"#,
        }
    }
}
