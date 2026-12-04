use super::*;

#[mlir::op(
    "arith.remf",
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
pub struct RemF<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(name = "fastmath", dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept remf_accept_0 {
            input: r#"module @test_module {
  func.func @arith_remf(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = arith.remf %arg_f16, %arg_f16 : f16
    %result32 = arith.remf %arg_f32, %arg_f32 : f32
    %result64 = arith.remf %arg_f64, %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module @test_module {
  func.func @arith_remf(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
    %0 = arith.remf %arg0, %arg0 : f16
    %1 = arith.remf %arg1, %arg1 : f32
    %2 = arith.remf %arg2, %arg2 : f64
    return %0, %1, %2 : f16, f32, f64
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "test_module"}> ({
  "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "arith_remf"}> ({
  ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
    %0 = "arith.remf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
    %1 = "arith.remf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %2 = "arith.remf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
    "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept remf_accept_1 {
            input: r#"gpu.module @test_module {
  func.func @gpu_fmod(%arg_f16 : f16, %arg_f32 : f32, %arg_f64 : f64) -> (f16, f32, f64) {
    %result16 = arith.remf %arg_f16, %arg_f16 : f16
    %result32 = arith.remf %arg_f32, %arg_f32 : f32
    %result64 = arith.remf %arg_f64, %arg_f64 : f64
    func.return %result16, %result32, %result64 : f16, f32, f64
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_fmod(%arg0: f16, %arg1: f32, %arg2: f64) -> (f16, f32, f64) {
      %0 = arith.remf %arg0, %arg0 : f16
      %1 = arith.remf %arg1, %arg1 : f32
      %2 = arith.remf %arg2, %arg2 : f64
      return %0, %1, %2 : f16, f32, f64
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (f16, f32, f64) -> (f16, f32, f64), sym_name = "gpu_fmod"}> ({
    ^bb0(%arg0: f16, %arg1: f32, %arg2: f64):
      %0 = "arith.remf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
      %1 = "arith.remf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %2 = "arith.remf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (f64, f64) -> f64
      "func.return"(%0, %1, %2) : (f16, f32, f64) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept remf_accept_2 {
            input: r#"func.func @ops_supporting_fastmath(%arg0: f32, %arg1: f32, %arg2: i32) {
  %0 = arith.addf %arg0, %arg1 fastmath<fast> : f32
  %1 = arith.divf %arg0, %arg1 fastmath<fast> : f32
  %2 = arith.maximumf %arg0, %arg1 fastmath<fast> : f32
  %3 = arith.minimumf %arg0, %arg1 fastmath<fast> : f32
  %4 = arith.mulf %arg0, %arg1 fastmath<fast> : f32
  %5 = arith.negf %arg0 fastmath<fast> : f32
  %6 = arith.remf %arg0, %arg1 fastmath<fast> : f32
  %7 = arith.subf %arg0, %arg1 fastmath<fast> : f32
  return
}
"#,
            custom: r#"module {
  func.func @ops_supporting_fastmath(%arg0: f32, %arg1: f32, %arg2: i32) {
    %0 = arith.addf %arg0, %arg1 fastmath<fast> : f32
    %1 = arith.divf %arg0, %arg1 fastmath<fast> : f32
    %2 = arith.maximumf %arg0, %arg1 fastmath<fast> : f32
    %3 = arith.minimumf %arg0, %arg1 fastmath<fast> : f32
    %4 = arith.mulf %arg0, %arg1 fastmath<fast> : f32
    %5 = arith.negf %arg0 fastmath<fast> : f32
    %6 = arith.remf %arg0, %arg1 fastmath<fast> : f32
    %7 = arith.subf %arg0, %arg1 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, i32) -> (), sym_name = "ops_supporting_fastmath"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: i32):
    %0 = "arith.addf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %1 = "arith.divf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %2 = "arith.maximumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %3 = "arith.minimumf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %4 = "arith.mulf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %5 = "arith.negf"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    %6 = "arith.remf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    %7 = "arith.subf"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
