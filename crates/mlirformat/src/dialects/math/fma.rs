use super::*;

#[mlir::op(
    "math.fma",
    format = "$a `,` $b `,` $c ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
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
        "a" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "b" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "c" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct FmaOp<'a> {
    #[slot(result)]
    pub a: ValueId,
    #[slot(result)]
    pub b: ValueId,
    #[slot(result)]
    pub c: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub roundingmode: Option<crate::arith::RoundingMode>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fma_accept_0 {
            input: r#"func.func @fmaf_func(%a: f64, %b: f64, %c: f64) -> f64 {
  %ret = math.fma %a, %b, %c : f64
  return %ret : f64
}
"#,
            custom: r#"module {
  func.func @fmaf_func(%arg0: f64, %arg1: f64, %arg2: f64) -> f64 {
    %0 = math.fma %arg0, %arg1, %arg2 : f64
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64, f64) -> f64, sym_name = "fmaf_func"}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64):
    %0 = "math.fma"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f64, f64, f64) -> f64
    "func.return"(%0) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fma_accept_1 {
            input: r#"func.func @constrained_fma_with_fastmath(%a : f64, %b : f64, %c : f64) {
  %0 = math.fma %a, %b, %c to_nearest_even fastmath<fast> : f64
  return
}
"#,
            custom: r#"module {
  func.func @constrained_fma_with_fastmath(%arg0: f64, %arg1: f64, %arg2: f64) {
    %0 = math.fma %arg0, %arg1, %arg2 to_nearest_even fastmath<fast> : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64, f64, f64) -> (), sym_name = "constrained_fma_with_fastmath"}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64):
    %0 = "math.fma"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<fast>, roundingmode = 0 : i32}> : (f64, f64, f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fma_accept_2 {
            input: r#"func.func @unsupported_fp_type(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN) {
  %0 = math.absf %arg0 : f4E2M1FN
  %1 = math.cos %arg0 : f4E2M1FN
  %2 = math.fma %arg1, %arg1, %arg2 : f4E2M1FN
  return
}
"#,
            custom: r#"module {
  func.func @unsupported_fp_type(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN) {
    %0 = math.absf %arg0 : f4E2M1FN
    %1 = math.cos %arg0 : f4E2M1FN
    %2 = math.fma %arg1, %arg1, %arg2 : f4E2M1FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f4E2M1FN, f4E2M1FN, f4E2M1FN) -> (), sym_name = "unsupported_fp_type"}> ({
  ^bb0(%arg0: f4E2M1FN, %arg1: f4E2M1FN, %arg2: f4E2M1FN):
    %0 = "math.absf"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN) -> f4E2M1FN
    %1 = "math.cos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN) -> f4E2M1FN
    %2 = "math.fma"(%arg1, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (f4E2M1FN, f4E2M1FN, f4E2M1FN) -> f4E2M1FN
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
