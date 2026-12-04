#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.AtomicIAdd`: Perform the following steps atomically with respect to any other atomic     accesses within Scope to the same location:
///
/// 1) load through Pointer to get an Original Value,
///
/// 2) get a New Value by integer addition of Original Value and Value, and
///
/// 3) store the New Value back through Pointer.
///
/// The instruction’s result is the Original Value.
///
/// Result Type must be an integer type scalar.
///
///  The type of Value must be the same as Result Type.  The type of the
/// value pointed to by Pointer must be the same as Result Type.
///
/// Memory must be a valid memory Scope.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = spirv.AtomicIAdd <Device> <None> %pointer, %value :
///                     !spirv.ptr<i32, StorageBuffer>
/// ```
#[mlir::op(
    "spirv.AtomicIAdd",
    format = "$memory_scope $semantics $pointer `,` $value attr-dict `:` type($pointer)",
    results(result),
    ods(
        "memory_scope" = C::DialectCases(
            "spirv.scope",
            Pick::OneOf(&[
                "CrossDevice",
                "Device",
                "Workgroup",
                "Subgroup",
                "Invocation",
                "QueueFamily",
                "ShaderCallKHR"
            ])
        ),
        "semantics" = C::Dialect("spirv.memory_semantics")
    ),
    kinds(
        operands = [
            K::Any,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "pointer" = Tp::Dialect("spirv.ptr"),
        "value" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ])
    ),
    matches(
        "`value` type matches pointee type of `pointer`" = With(
            "pointer",
            "value",
            Xf::SpirvPointee
        ),
        "`result` type matches pointee type of `pointer`" = With(
            "pointer",
            "result",
            Xf::SpirvPointee
        )
    )
)]
pub struct AtomicIAddOp<'a> {
    #[slot(pointer_ty)]
    pub pointer: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(dialect = "spirv.scope")]
    pub memory_scope: Attribute<'a>,
    #[attr(dialect = "spirv.memory_semantics")]
    pub semantics: Attribute<'a>,
    pub pointer_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub value_ty: Type<'a>,
    #[dtype(el = pointer_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept atomiciadd_accept_0 {
            input: r#"func.func @atomic_iadd(%ptr : !spirv.ptr<i32, StorageBuffer>, %value : i32) -> i32 {
  %0 = spirv.AtomicIAdd <Workgroup> <None> %ptr, %value : !spirv.ptr<i32, StorageBuffer>
  return %0 : i32
}


func.func @atomic_idecrement(%ptr : !spirv.ptr<i32, StorageBuffer>) -> i32 {
  %0 = spirv.AtomicIDecrement <Workgroup> <None> %ptr : !spirv.ptr<i32, StorageBuffer>
  return %0 : i32
}


func.func @atomic_iincrement(%ptr : !spirv.ptr<i32, StorageBuffer>) -> i32 {
  %0 = spirv.AtomicIIncrement <Workgroup> <None> %ptr : !spirv.ptr<i32, StorageBuffer>
  return %0 : i32
}


func.func @atomic_isub(%ptr : !spirv.ptr<i32, StorageBuffer>, %value : i32) -> i32 {
  %0 = spirv.AtomicISub <Workgroup> <None> %ptr, %value : !spirv.ptr<i32, StorageBuffer>
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @atomic_iadd(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) -> i32 {
    %0 = spirv.AtomicIAdd <Workgroup> <None> %arg0, %arg1 : !spirv.ptr<i32, StorageBuffer>
    return %0 : i32
  }
  func.func @atomic_idecrement(%arg0: !spirv.ptr<i32, StorageBuffer>) -> i32 {
    %0 = spirv.AtomicIDecrement <Workgroup> <None> %arg0 : !spirv.ptr<i32, StorageBuffer>
    return %0 : i32
  }
  func.func @atomic_iincrement(%arg0: !spirv.ptr<i32, StorageBuffer>) -> i32 {
    %0 = spirv.AtomicIIncrement <Workgroup> <None> %arg0 : !spirv.ptr<i32, StorageBuffer>
    return %0 : i32
  }
  func.func @atomic_isub(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32) -> i32 {
    %0 = spirv.AtomicISub <Workgroup> <None> %arg0, %arg1 : !spirv.ptr<i32, StorageBuffer>
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> i32, sym_name = "atomic_iadd"}> ({
  ^bb0(%arg4: !spirv.ptr<i32, StorageBuffer>, %arg5: i32):
    %3 = "spirv.AtomicIAdd"(%arg4, %arg5) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>) -> i32, sym_name = "atomic_idecrement"}> ({
  ^bb0(%arg3: !spirv.ptr<i32, StorageBuffer>):
    %2 = "spirv.AtomicIDecrement"(%arg3) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, StorageBuffer>) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>) -> i32, sym_name = "atomic_iincrement"}> ({
  ^bb0(%arg2: !spirv.ptr<i32, StorageBuffer>):
    %1 = "spirv.AtomicIIncrement"(%arg2) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, StorageBuffer>) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!spirv.ptr<i32, StorageBuffer>, i32) -> i32, sym_name = "atomic_isub"}> ({
  ^bb0(%arg0: !spirv.ptr<i32, StorageBuffer>, %arg1: i32):
    %0 = "spirv.AtomicISub"(%arg0, %arg1) <{memory_scope = #spirv.scope<Workgroup>, semantics = #spirv.memory_semantics<None>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atomiciadd_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @arg_0 bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
  spirv.GlobalVariable @arg_1 bind(0, 1) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>

  spirv.func @inline_into_selection_region() "None" {
    %1 = spirv.Constant 0 : i32
    %2 = spirv.mlir.addressof @arg_0 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    %3 = spirv.mlir.addressof @arg_1 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    %4 = spirv.AccessChain %2[%1] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
    %5 = spirv.Load "StorageBuffer" %4 : i32
    %6 = spirv.SGreaterThan %5, %1 : i32
    spirv.mlir.selection {
      spirv.BranchConditional %6, ^bb1, ^bb2
    ^bb1: // pred: ^bb0
      %7 = spirv.AccessChain %3[%1] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
      spirv.FunctionCall @atomic_add(%5, %7) : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
      spirv.Branch ^bb2
    ^bb2 : // 2 preds: ^bb0, ^bb1
      spirv.mlir.merge
    }
    spirv.Return
  }
  spirv.func @atomic_add(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>) "None" {
    %0 = spirv.AtomicIAdd <Device> <AcquireRelease> %arg1, %arg0 : !spirv.ptr<i32, StorageBuffer>
    spirv.Return
  }
  spirv.EntryPoint "GLCompute" @inline_into_selection_region
  spirv.ExecutionMode @inline_into_selection_region "LocalSize", 32, 1, 1
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @arg_0 bind(0, 0) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    spirv.GlobalVariable @arg_1 bind(0, 1) : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
    spirv.func @inline_into_selection_region() "None" {
      %cst0_i32 = spirv.Constant 0 : i32
      %arg_0_addr = spirv.mlir.addressof @arg_0 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %arg_1_addr = spirv.mlir.addressof @arg_1 : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %0 = spirv.AccessChain %arg_0_addr[%cst0_i32] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
      %1 = spirv.Load "StorageBuffer" %0 : i32
      %2 = spirv.SGreaterThan %1, %cst0_i32 : i32
      spirv.mlir.selection {
        spirv.BranchConditional %2, ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        %3 = spirv.AccessChain %arg_1_addr[%cst0_i32] : !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32 -> !spirv.ptr<i32, StorageBuffer>
        spirv.FunctionCall @atomic_add(%1, %3) : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        spirv.Branch ^bb2
      ^bb2:  // 2 preds: ^bb0, ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @atomic_add(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>) "None" {
      %0 = spirv.AtomicIAdd <Device> <AcquireRelease> %arg1, %arg0 : !spirv.ptr<i32, StorageBuffer>
      spirv.Return
    }
    spirv.EntryPoint "GLCompute" @inline_into_selection_region
    spirv.ExecutionMode @inline_into_selection_region "LocalSize", 32, 1, 1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 0 : i32, descriptor_set = 0 : i32, sym_name = "arg_0", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.GlobalVariable"() <{binding = 1 : i32, descriptor_set = 0 : i32, sym_name = "arg_1", type = !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "inline_into_selection_region"}> ({
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.mlir.addressof"() <{variable = @arg_0}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %3 = "spirv.mlir.addressof"() <{variable = @arg_1}> : () -> !spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>
      %4 = "spirv.AccessChain"(%2, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
      %5 = "spirv.Load"(%4) : (!spirv.ptr<i32, StorageBuffer>) -> i32
      %6 = "spirv.SGreaterThan"(%5, %1) : (i32, i32) -> i1
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%6)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        %7 = "spirv.AccessChain"(%3, %1) : (!spirv.ptr<!spirv.struct<(i32 [0])>, StorageBuffer>, i32) -> !spirv.ptr<i32, StorageBuffer>
        "spirv.FunctionCall"(%5, %7) <{callee = @atomic_add}> : (i32, !spirv.ptr<i32, StorageBuffer>) -> ()
        "spirv.Branch"()[^bb2] : () -> ()
      ^bb2:  // 2 preds: ^bb0, ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, !spirv.ptr<i32, StorageBuffer>) -> (), sym_name = "atomic_add"}> ({
    ^bb0(%arg0: i32, %arg1: !spirv.ptr<i32, StorageBuffer>):
      %0 = "spirv.AtomicIAdd"(%arg1, %arg0) <{memory_scope = #spirv.scope<Device>, semantics = #spirv.memory_semantics<AcquireRelease>}> : (!spirv.ptr<i32, StorageBuffer>, i32) -> i32
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.EntryPoint"() <{execution_model = #spirv.execution_model<GLCompute>, fn = @inline_into_selection_region, interface = []}> : () -> ()
    "spirv.ExecutionMode"() <{execution_mode = #spirv.execution_mode<LocalSize>, fn = @inline_into_selection_region, values = [32 : i32, 1 : i32, 1 : i32]}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
