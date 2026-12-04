#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.KHR.AssumeTrue`: TBD
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// spirv.KHR.AssumeTrue %arg
/// ```
#[mlir::op(
    "spirv.KHR.AssumeTrue",
    format = "$condition attr-dict",
    kinds(operands = [K::Bool]),
    types("condition" = Tp::Int(
        Some(1),
        Some(Sign::Signless)
    ))
)]
pub struct KHRAssumeTrueOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept khr_assumetrue_accept_0 {
            input: r#"func.func @assume_true(%arg : i1) -> () {
  spirv.KHR.AssumeTrue %arg
  spirv.Return
}
"#,
            custom: r#"module {
  func.func @assume_true(%arg0: i1) {
    spirv.KHR.AssumeTrue %arg0
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "assume_true"}> ({
  ^bb0(%arg0: i1):
    "spirv.KHR.AssumeTrue"(%arg0) : (i1) -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept khr_assumetrue_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires
  #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]> {

  spirv.func @assume_true(%arg : i1) "None" {
    spirv.KHR.AssumeTrue %arg
    spirv.Return
  }

  spirv.func @expect_scalar_int(%val : i32, %expected : i32) -> i32 "None" {
    %0 = spirv.KHR.Expect %val, %expected : i32
    spirv.ReturnValue %0 : i32
  }

  spirv.func @expect_scalar_bool(%val : i1, %expected : i1) -> i1 "None" {
    %0 = spirv.KHR.Expect %val, %expected : i1
    spirv.ReturnValue %0 : i1
  }

  spirv.func @expect_vector_int(%val : vector<4xi32>, %expected : vector<4xi32>) -> vector<4xi32> "None" {
    %0 = spirv.KHR.Expect %val, %expected : vector<4xi32>
    spirv.ReturnValue %0 : vector<4xi32>
  }

  spirv.func @expect_vector_bool(%val : vector<4xi1>, %expected : vector<4xi1>) -> vector<4xi1> "None" {
    %0 = spirv.KHR.Expect %val, %expected : vector<4xi1>
    spirv.ReturnValue %0 : vector<4xi1>
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]> {
    spirv.func @assume_true(%arg0: i1) "None" {
      spirv.KHR.AssumeTrue %arg0
      spirv.Return
    }
    spirv.func @expect_scalar_int(%arg0: i32, %arg1: i32) -> i32 "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : i32
      spirv.ReturnValue %0 : i32
    }
    spirv.func @expect_scalar_bool(%arg0: i1, %arg1: i1) -> i1 "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : i1
      spirv.ReturnValue %0 : i1
    }
    spirv.func @expect_vector_int(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi32> "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : vector<4xi32>
      spirv.ReturnValue %0 : vector<4xi32>
    }
    spirv.func @expect_vector_bool(%arg0: vector<4xi1>, %arg1: vector<4xi1>) -> vector<4xi1> "None" {
      %0 = spirv.KHR.Expect %arg0, %arg1 : vector<4xi1>
      spirv.ReturnValue %0 : vector<4xi1>
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage, ExpectAssumeKHR], [SPV_KHR_expect_assume]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "assume_true"}> ({
    ^bb0(%arg8: i1):
      "spirv.KHR.AssumeTrue"(%arg8) : (i1) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i32, i32) -> i32, sym_name = "expect_scalar_int"}> ({
    ^bb0(%arg6: i32, %arg7: i32):
      %3 = "spirv.KHR.Expect"(%arg6, %arg7) : (i32, i32) -> i32
      "spirv.ReturnValue"(%3) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1, i1) -> i1, sym_name = "expect_scalar_bool"}> ({
    ^bb0(%arg4: i1, %arg5: i1):
      %2 = "spirv.KHR.Expect"(%arg4, %arg5) : (i1, i1) -> i1
      "spirv.ReturnValue"(%2) : (i1) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi32>, sym_name = "expect_vector_int"}> ({
    ^bb0(%arg2: vector<4xi32>, %arg3: vector<4xi32>):
      %1 = "spirv.KHR.Expect"(%arg2, %arg3) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
      "spirv.ReturnValue"(%1) : (vector<4xi32>) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (vector<4xi1>, vector<4xi1>) -> vector<4xi1>, sym_name = "expect_vector_bool"}> ({
    ^bb0(%arg0: vector<4xi1>, %arg1: vector<4xi1>):
      %0 = "spirv.KHR.Expect"(%arg0, %arg1) : (vector<4xi1>, vector<4xi1>) -> vector<4xi1>
      "spirv.ReturnValue"(%0) : (vector<4xi1>) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
