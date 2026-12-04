use super::*;

#[mlir::op(
    "math.erfc",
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
pub struct ErfcOp<'a> {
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
        accept erfc_accept_0 {
            input: r#"module @test_module {
  func.func @math_erfc(%arg_f32 : f32, %arg_f64 : f64) -> (f32, f64) {
    %result32 = math.erfc %arg_f32 : f32
    %result64 = math.erfc %arg_f64 : f64
    func.return %result32, %result64 : f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_erfc(%arg0: f32, %arg1: f64) -> (f32, f64) {
    %0 = math.erfc %arg0 : f32
    %1 = math.erfc %arg1 : f64
    return %0, %1 : f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f32, f64) -> (f32, f64), sym_name = "math_erfc"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "math.erfc"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.erfc"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1) : (f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept erfc_accept_1 {
            input: r#"module @test_module {
  func.func @math_unary_16bit(%arg_f16 : f16, %arg_bf16 : bf16) -> (f16, bf16) {
    %resultf16 = math.cbrt %arg_f16 : f16
    %resultbf16 = math.erfc %arg_bf16 : bf16
    func.return %resultf16, %resultbf16 : f16, bf16
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_unary_16bit(%arg0: f16, %arg1: bf16) -> (f16, bf16) {
    %0 = math.cbrt %arg0 : f16
    %1 = math.erfc %arg1 : bf16
    return %0, %1 : f16, bf16
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f16, bf16) -> (f16, bf16), sym_name = "math_unary_16bit"}> ({
  ^bb0(%arg0: f16, %arg1: bf16):
    %0 = "math.cbrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f16) -> f16
    %1 = "math.erfc"(%arg1) <{fastmath = #arith.fastmath<none>}> : (bf16) -> bf16
    "func.return"(%0, %1) : (f16, bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept erfc_accept_2 {
            input: r#"module @test_module {
  func.func @math_erfc(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = math.erfc %arg_f16 : f16
    %result32 = math.erfc %arg_f32 : f32
    %result64 = math.erfc %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_erfc(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
    %0 = math.erfc %arg0 : f16
    %1 = math.erfc %arg1 : f32
    %2 = math.erfc %arg2 : f64
    return %0, %1, %2 : f16, f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "math_erfc"}> ({
  ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
    %0 = "math.erfc"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f16) -> f16
    %1 = "math.erfc"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.erfc"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
