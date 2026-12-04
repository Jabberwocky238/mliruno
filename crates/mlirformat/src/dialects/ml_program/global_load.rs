#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `ml_program.global_load`: Direct load of a mutable value from a global
///
/// Performs a non-atomic, non-volatile, non-synchronized load from a global
/// that may be mutable.
///
/// It is fully expected that these constraints are not suitable for
/// all situations, and alternative ops should be defined and used for more
/// advanced cases.
///
/// This op is side effecting and may not be valid to use in graph regions
/// without additional consideration to evaluation order constraints. See
/// `global_load_graph` for op which allows for explicit ordering constraints.
///
/// Example:
///
/// ```mlir
/// %0 = ml_program.global_load @foobar : tensor<?xi32>
/// ```
#[mlir::op(
    "ml_program.global_load",
    asm_names = names,
    format = "$global `:` type($result) attr-dict",
    results(result),
    effects(read(operand = 0)),
    ods("global" = C::SymbolRef),
    types("result" = Tp::Not(&Tp::Token))
)]
pub struct GlobalLoadOp<'a> {
    pub global: Attribute<'a>,
    pub result: Type<'a>,
}

/// MLIR's `getAsmResultNames` of the global loads: the leaf of the global's name
fn names<'a, O: crate::Registry<'a>>(op: &GlobalLoadOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(crate::Op::prop(op, "global").as_ref().and_then(crate::asm_leaf).unwrap_or_default())]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept global_load_accept_0 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @global_load_store() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %extracted = tensor.extract %0[] : tensor<i64>
  %1 = arith.muli %extracted, %c127 : i64
  %inserted = tensor.insert %1 into %0[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %1 : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @global_load_store() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %extracted = tensor.extract %global[] : tensor<i64>
    %0 = arith.muli %extracted, %c127_i64 : i64
    %inserted = tensor.insert %0 into %global[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "global_load_store"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "tensor.extract"(%1) : (tensor<i64>) -> i64
    %3 = "arith.muli"(%2, %0) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    %4 = "tensor.insert"(%3, %1) : (i64, tensor<i64>) -> tensor<i64>
    "ml_program.global_store"(%4) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_accept_1 {
            input: r#"ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>

func.func @raw_hazard() -> i64 {
  %c127 = arith.constant 127 : i64
  %0 = ml_program.global_load @global : tensor<i64>
  %1 = ml_program.global_load @global : tensor<i64>
  %inserted = tensor.insert %c127 into %0[] : tensor<i64>
  %extracted = tensor.extract %1[] : tensor<i64>
  ml_program.global_store @global = %inserted : tensor<i64>
  return %extracted : i64
}
"#,
            custom: r#"module {
  ml_program.global private mutable @global(dense<0> : tensor<i64>) : tensor<i64>
  func.func @raw_hazard() -> i64 {
    %c127_i64 = arith.constant 127 : i64
    %global = ml_program.global_load @global : tensor<i64>
    %global_0 = ml_program.global_load @global : tensor<i64>
    %inserted = tensor.insert %c127_i64 into %global[] : tensor<i64>
    %extracted = tensor.extract %global_0[] : tensor<i64>
    ml_program.global_store @global = %inserted : tensor<i64>
    return %extracted : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "global", sym_visibility = "private", type = tensor<i64>, value = dense<0> : tensor<i64>}> : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "raw_hazard"}> ({
    %0 = "arith.constant"() <{value = 127 : i64}> : () -> i64
    %1 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %2 = "ml_program.global_load"() <{global = @global}> : () -> tensor<i64>
    %3 = "tensor.insert"(%0, %1) : (i64, tensor<i64>) -> tensor<i64>
    %4 = "tensor.extract"(%2) : (tensor<i64>) -> i64
    "ml_program.global_store"(%3) <{global = @global}> : (tensor<i64>) -> ()
    "func.return"(%4) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept global_load_accept_2 {
            input: r#"ml_program.global private mutable @"state_tensor"(dense<0.0> : tensor<4x75xf32>) : tensor<4x75xf32>

func.func @global_load_store_tensor() -> tensor<4x75xf32> {
  %c0 = arith.constant 0 : index
  %cst_val = arith.constant 1.0 : f32
  %initial_state = ml_program.global_load @"state_tensor" : tensor<4x75xf32>
  %val = tensor.extract %initial_state[%c0, %c0] : tensor<4x75xf32>
  %next_val = arith.addf %val, %cst_val : f32
  %updated_tensor = tensor.insert %next_val into %initial_state[%c0, %c0] : tensor<4x75xf32>
  ml_program.global_store @"state_tensor" = %updated_tensor : tensor<4x75xf32>
  return %updated_tensor : tensor<4x75xf32>
}
"#,
            custom: r#"module {
  ml_program.global private mutable @state_tensor(dense<0.000000e+00> : tensor<4x75xf32>) : tensor<4x75xf32>
  func.func @global_load_store_tensor() -> tensor<4x75xf32> {
    %c0 = arith.constant 0 : index
    %cst = arith.constant 1.000000e+00 : f32
    %state_tensor = ml_program.global_load @state_tensor : tensor<4x75xf32>
    %extracted = tensor.extract %state_tensor[%c0, %c0] : tensor<4x75xf32>
    %0 = arith.addf %extracted, %cst : f32
    %inserted = tensor.insert %0 into %state_tensor[%c0, %c0] : tensor<4x75xf32>
    ml_program.global_store @state_tensor = %inserted : tensor<4x75xf32>
    return %inserted : tensor<4x75xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.global"() <{is_mutable, sym_name = "state_tensor", sym_visibility = "private", type = tensor<4x75xf32>, value = dense<0.000000e+00> : tensor<4x75xf32>}> : () -> ()
  "func.func"() <{function_type = () -> tensor<4x75xf32>, sym_name = "global_load_store_tensor"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "ml_program.global_load"() <{global = @state_tensor}> : () -> tensor<4x75xf32>
    %3 = "tensor.extract"(%2, %0, %0) : (tensor<4x75xf32>, index, index) -> f32
    %4 = "arith.addf"(%3, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %5 = "tensor.insert"(%4, %2, %0, %0) : (f32, tensor<4x75xf32>, index, index) -> tensor<4x75xf32>
    "ml_program.global_store"(%5) <{global = @state_tensor}> : (tensor<4x75xf32>) -> ()
    "func.return"(%5) : (tensor<4x75xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
