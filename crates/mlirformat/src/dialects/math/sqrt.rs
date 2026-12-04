use super::*;

#[mlir::op(
    "math.sqrt",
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
pub struct SqrtOp<'a> {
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
        accept sqrt_accept_0 {
            input: r#"module @test_module {
  func.func @math_sqrt_div(%arg : f32) -> f32 {
    %sqrt = math.sqrt %arg : f32
    %result = arith.divf %arg, %sqrt fastmath<afn> : f32
    func.return %result : f32
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_sqrt_div(%arg0: f32) -> f32 {
    %0 = math.sqrt %arg0 : f32
    %1 = arith.divf %arg0, %0 fastmath<afn> : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "math_sqrt_div"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "arith.divf"(%arg0, %0) <{fastmath = #arith.fastmath<afn>}> : (f32, f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sqrt_accept_1 {
            input: r#"func.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64) {
  %0 = math.exp %arg0 : f32
  %1 = math.exp2 %arg0 : f32
  %2 = math.sqrt %arg0 : f32
  %3 = math.sqrt %arg4 : f64
  func.return
}
"#,
            custom: r#"module {
  func.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64) {
    %0 = math.exp %arg0 : f32
    %1 = math.exp2 %arg0 : f32
    %2 = math.sqrt %arg0 : f32
    %3 = math.sqrt %arg4 : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, i32, i32, f64) -> (), sym_name = "ops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64):
    %0 = "math.exp"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.exp2"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %2 = "math.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %3 = "math.sqrt"(%arg4) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sqrt_accept_2 {
            input: r#"module @test_module {
  func.func @math_sqrt(%arg_f32 : f32, %arg_f64 : f64) -> (f32, f64) {
    %result32 = math.sqrt %arg_f32 : f32
    %result64 = math.sqrt %arg_f64 : f64
    func.return %result32, %result64 : f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_sqrt(%arg0: f32, %arg1: f64) -> (f32, f64) {
    %0 = math.sqrt %arg0 : f32
    %1 = math.sqrt %arg1 : f64
    return %0, %1 : f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f32, f64) -> (f32, f64), sym_name = "math_sqrt"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "math.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %1 = "math.sqrt"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0, %1) : (f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
