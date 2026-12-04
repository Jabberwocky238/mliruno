use super::*;

#[mlir::op(
    "arith.mulf",
    format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        IsCommutative,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods(
        "fastmath" = C::Dialect("arith.fastmath"),
        "roundingmode" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2,
                3,
                4
            ])
        }
    ),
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
pub struct MulF<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mulf_accept_0 {
            input: r#"func.func @simple_mulf() -> f32 {
  %0 = arith.constant 4.5 : f32
  %1 = arith.constant 1.5 : f32

  %2 = arith.mulf %0, %1 : f32

  return %2 : f32
}
"#,
            custom: r#"module {
  func.func @simple_mulf() -> f32 {
    %cst = arith.constant 4.500000e+00 : f32
    %cst_0 = arith.constant 1.500000e+00 : f32
    %0 = arith.mulf %cst, %cst_0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "simple_mulf"}> ({
    %0 = "arith.constant"() <{value = 4.500000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 1.500000e+00 : f32}> : () -> f32
    %2 = "arith.mulf"(%0, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mulf_accept_1 {
            input: r#"func.func @test(%arg1: f32, %arg2: f32, %arg3: f32) -> f32 {
  %1 = arith.mulf %arg1, %arg2 : f32
  %2 = arith.addf %1, %arg3 : f32
  return %2 : f32
}
"#,
            custom: r#"module {
  func.func @test(%arg0: f32, %arg1: f32, %arg2: f32) -> f32 {
    %0 = arith.mulf %arg0, %arg1 : f32
    %1 = arith.addf %0, %arg2 : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, f32) -> f32, sym_name = "test"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: f32):
    %0 = "arith.mulf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %1 = "arith.addf"(%0, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mulf_accept_2 {
            input: r#"func.func @experimental_constrained_mulf(%arg0 : f64, %arg1 : f64) {
  %0 = arith.mulf %arg0, %arg1 upward : f64
  %1 = arith.mulf %arg0, %arg1 toward_zero : f64
  return
}
"#,
            custom: r#"module {
  func.func @experimental_constrained_mulf(%arg0: f64, %arg1: f64) {
    %0 = arith.mulf %arg0, %arg1 upward : f64
    %1 = arith.mulf %arg0, %arg1 toward_zero : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64) -> (), sym_name = "experimental_constrained_mulf"}> ({
  ^bb0(%arg0: f64, %arg1: f64):
    %0 = "arith.mulf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, roundingmode = 2 : i32}> : (f64, f64) -> f64
    %1 = "arith.mulf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, roundingmode = 3 : i32}> : (f64, f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
