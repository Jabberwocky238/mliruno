use super::*;

#[mlir::op(
    "func.constant",
    asm_name = "f",
    format = "$value attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("value" = C::FlatSymbolRef)
)]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
            input: r#"func.func private @callee(%arg0: tensor<1xi64>) -> tensor<1xi64> {
  return %arg0 : tensor<1xi64>
}

func.func private @caller_using_constant(%arg0: tensor<1xi64>) -> tensor<1xi64> {
  %fn = func.constant @callee : (tensor<1xi64>) -> tensor<1xi64>
  %result = func.call_indirect %fn(%arg0) : (tensor<1xi64>) -> tensor<1xi64>
  return %result : tensor<1xi64>
}
"#,
            custom: r#"module {
  func.func private @callee(%arg0: tensor<1xi64>) -> tensor<1xi64> {
    return %arg0 : tensor<1xi64>
  }
  func.func private @caller_using_constant(%arg0: tensor<1xi64>) -> tensor<1xi64> {
    %f = constant @callee : (tensor<1xi64>) -> tensor<1xi64>
    %0 = call_indirect %f(%arg0) : (tensor<1xi64>) -> tensor<1xi64>
    return %0 : tensor<1xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi64>) -> tensor<1xi64>, sym_name = "callee", sym_visibility = "private"}> ({
  ^bb0(%arg1: tensor<1xi64>):
    "func.return"(%arg1) : (tensor<1xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<1xi64>) -> tensor<1xi64>, sym_name = "caller_using_constant", sym_visibility = "private"}> ({
  ^bb0(%arg0: tensor<1xi64>):
    %0 = "func.constant"() <{value = @callee}> : () -> ((tensor<1xi64>) -> tensor<1xi64>)
    %1 = "func.call_indirect"(%0, %arg0) : ((tensor<1xi64>) -> tensor<1xi64>, tensor<1xi64>) -> tensor<1xi64>
    "func.return"(%1) : (tensor<1xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_1 {
            input: r#"gpu.module @kernels {
    func.func @hello(%arg0 : f32) {
        %tid_x = gpu.thread_id x
        %csti8 = arith.constant 2 : i8
        gpu.printf "Hello from %lld, %d, %f\n", %tid_x, %csti8, %arg0  : index, i8, f32
        return
    }
    gpu.func @hello_indirect() kernel { 
        %cstf32 = arith.constant 3.0 : f32
        %func_ref = func.constant @hello : (f32) -> ()
        func.call_indirect %func_ref(%cstf32) : (f32) -> ()
        gpu.return
    }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    func.func @hello(%arg0: f32) {
      %thread_id_x = gpu.thread_id x
      %c2_i8 = arith.constant 2 : i8
      gpu.printf "Hello from %lld, %d, %f\0A", %thread_id_x, %c2_i8, %arg0 : index, i8, f32
      return
    }
    gpu.func @hello_indirect() kernel {
      %cst = arith.constant 3.000000e+00 : f32
      %f = func.constant @hello : (f32) -> ()
      func.call_indirect %f(%cst) : (f32) -> ()
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "func.func"() <{function_type = (f32) -> (), sym_name = "hello"}> ({
    ^bb0(%arg0: f32):
      %2 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %3 = "arith.constant"() <{value = 2 : i8}> : () -> i8
      "gpu.printf"(%2, %3, %arg0) <{format = "Hello from %lld, %d, %f\0A"}> : (index, i8, f32) -> ()
      "func.return"() : () -> ()
    }) : () -> ()
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      %0 = "arith.constant"() <{value = 3.000000e+00 : f32}> : () -> f32
      %1 = "func.constant"() <{value = @hello}> : () -> ((f32) -> ())
      "func.call_indirect"(%1, %0) : ((f32) -> (), f32) -> ()
      "gpu.return"() : () -> ()
    }) {sym_name = "hello_indirect"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
