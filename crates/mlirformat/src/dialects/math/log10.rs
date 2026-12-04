use super::*;

#[mlir::op(
    "math.log10",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    types(
        "operand" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct Log10Op<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept log10_accept_0 {
            input: r#"module @test_module {
  func.func @math_log10(%arg_f32 : f32, %arg_f64 : f64) -> (f32, f64) {
    %result32 = math.log10 %arg_f32 : f32
    %result64 = math.log10 %arg_f64 : f64
    func.return %result32, %result64 : f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_log10(%arg0: f32, %arg1: f64) -> (f32, f64) {
    %0 = math.log10 %arg0 : f32
    %1 = math.log10 %arg1 : f64
    return %0, %1 : f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f32, f64) -> (f32, f64), sym_name = "math_log10"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "math.log10"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.log10"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1) : (f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log10_accept_1 {
            input: r#"module @test_module {
  func.func @math_log10(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = math.log10 %arg_f16 : f16
    %result32 = math.log10 %arg_f32 : f32
    %result64 = math.log10 %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_log10(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
    %0 = math.log10 %arg0 : f16
    %1 = math.log10 %arg1 : f32
    %2 = math.log10 %arg2 : f64
    return %0, %1, %2 : f16, f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "math_log10"}> ({
  ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
    %0 = "math.log10"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f16) -> f16
    %1 = "math.log10"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.log10"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept log10_accept_2 {
            input: r#"gpu.module @test_module {
  func.func @gpu_log10(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = math.log10 %arg_f16 : f16
    %result32 = math.log10 %arg_f32 : f32
    %result64 = math.log10 %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_log10(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
      %0 = math.log10 %arg0 : f16
      %1 = math.log10 %arg1 : f32
      %2 = math.log10 %arg2 : f64
      return %0, %1, %2 : f16, f32, f64
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "gpu_log10"}> ({
    ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
      %0 = "math.log10"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f16) -> f16
      %1 = "math.log10"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %2 = "math.log10"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
      "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
