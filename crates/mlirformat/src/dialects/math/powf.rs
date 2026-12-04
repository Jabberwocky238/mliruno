use super::*;

#[mlir::op(
    "math.powf",
    format = "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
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
        "lhs" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "rhs" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct PowFOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept powf_accept_0 {
            input: r#"func.func @powf(%arg0 : f64) {
  %0 = math.powf %arg0, %arg0 : f64
  func.return
}
"#,
            custom: r#"module {
  func.func @powf(%arg0: f64) {
    %0 = math.powf %arg0, %arg0 : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> (), sym_name = "powf"}> ({
  ^bb0(%arg0: f64):
    %0 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept powf_accept_1 {
            input: r#"func.func @fastmath(%arg0 : f32, %arg1 : vector<4xf32>) {
  %0 = math.trunc %arg0 fastmath<fast> : f32
  %1 = math.powf %arg0, %arg0 fastmath<afn> : f32
  %2 = math.sqrt %arg0 fastmath<none> : f32
  %3 = math.fma %arg0, %arg0, %arg0 fastmath<reassoc,nnan,ninf,nsz,arcp,contract,afn> : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @fastmath(%arg0: f32, %arg1: vector<4xf32>) {
    %0 = math.trunc %arg0 fastmath<fast> : f32
    %1 = math.powf %arg0, %arg0 fastmath<afn> : f32
    %2 = math.sqrt %arg0 : f32
    %3 = math.fma %arg0, %arg0, %arg0 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, vector<4xf32>) -> (), sym_name = "fastmath"}> ({
  ^bb0(%arg0: f32, %arg1: vector<4xf32>):
    %0 = "math.trunc"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    %1 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<afn>}> : (f32, f32) -> f32
    %2 = "math.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    %3 = "math.fma"(%arg0, %arg0, %arg0) <{fastmath = #arith.fastmath<fast>}> : (f32, f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept powf_accept_2 {
            input: r#"module @test_module {
  func.func @math_powf(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = math.powf %arg_f16, %arg_f16 : f16
    %result32 = math.powf %arg_f32, %arg_f32 : f32
    %result64 = math.powf %arg_f64, %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @math_powf(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
    %0 = math.powf %arg0, %arg0 : f16
    %1 = math.powf %arg1, %arg1 : f32
    %2 = math.powf %arg2, %arg2 : f64
    return %0, %1, %2 : f16, f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "math_powf"}> ({
  ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
    %0 = "math.powf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    %1 = "math.powf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %2 = "math.powf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
    "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
