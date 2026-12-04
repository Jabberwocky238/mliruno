#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.GroupUMin`: An unsigned integer minimum group operation specified for all values of     X specified by invocations in the group.
///
/// Behavior is undefined if not all invocations of this module within
/// Execution reach this point of execution.
///
/// Behavior is undefined unless all invocations within Execution execute
/// the same dynamic instance of this instruction.
///
/// Result Type  must be a scalar or vector of integer type.
///
/// Execution is a Scope. It must be either Workgroup or Subgroup.
///
/// The identity I for Operation is UINT_MAX when X is 32 bits wide and
/// ULONG_MAX when X is 64 bits wide.
///
/// The type of X must be the same as Result Type.
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.GroupUMin <Workgroup> <Reduce> %value : i32
/// ```
#[mlir::op("spirv.GroupUMin", format = "$execution_scope $group_operation $x attr-dict `:` type($x)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects(), ods("execution_scope" = C::DialectCases("spirv.scope", Pick::OneOf(&["CrossDevice", "Device", "Workgroup", "Subgroup", "Invocation", "QueueFamily", "ShaderCallKHR"])), "group_operation" = C::DialectCases("spirv.group_operation", Pick::OneOf(&["Reduce", "InclusiveScan", "ExclusiveScan", "ClusteredReduce", "PartitionedReduceNV", "PartitionedInclusiveScanNV", "PartitionedExclusiveScanNV"]))))]
pub struct GroupUMinOp<'a> {
    #[slot(result)]
    pub x: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub execution_scope: Attribute<'a>,
    #[attr(dialect = "spirv.group_operation")]
    pub group_operation: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept groupumin_doc {
            input: r#"func.func @f(%value: i32) {
  %0 = spirv.GroupUMin <Workgroup> <Reduce> %value : i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32) {
    %0 = spirv.GroupUMin <Workgroup> <Reduce> %arg0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32):
    %0 = "spirv.GroupUMin"(%arg0) <{execution_scope = #spirv.scope<Workgroup>, group_operation = #spirv.group_operation<Reduce>}> : (i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
