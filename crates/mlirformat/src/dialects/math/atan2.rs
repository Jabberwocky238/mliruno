use super::*;

#[mlir::op(
    "math.atan2",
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
pub struct Atan2Op<'a> {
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
        accept atan2_accept_0 {
            input: r#"func.func @atan2(%arg0: f32, %arg1: f32) {
  %0 = math.atan2 %arg0, %arg1 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @atan2(%arg0: f32, %arg1: f32) {
    %0 = math.atan2 %arg0, %arg1 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "atan2"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "math.atan2"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atan2_accept_1 {
            input: r#"func.func @atan2_fmf(%arg0: f32, %arg1: f32) {
  %0 = math.atan2 %arg0, %arg1 fastmath<fast> : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @atan2_fmf(%arg0: f32, %arg1: f32) {
    %0 = math.atan2 %arg0, %arg1 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "atan2_fmf"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "math.atan2"(%arg0, %arg1) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept atan2_accept_2 {
            input: r#"func.func @atan2_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) {
  %0 = math.atan2 %arg0, %arg1 : vector<4xf32>
  func.return
}
"#,
            custom: r#"module {
  func.func @atan2_vector(%arg0: vector<4xf32>, %arg1: vector<4xf32>) {
    %0 = math.atan2 %arg0, %arg1 : vector<4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4xf32>) -> (), sym_name = "atan2_vector"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xf32>):
    %0 = "math.atan2"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
