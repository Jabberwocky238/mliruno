use super::*;

#[mlir::op(
    "math.expm1",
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
pub struct ExpM1Op<'a> {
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
        accept expm1_accept_0 {
            input: r#"func.func @expm1(%arg0 : f32) {
  %0 = math.expm1 %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @expm1(%arg0: f32) {
    %0 = math.expm1 %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "expm1"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.expm1"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expm1_accept_1 {
            input: r#"func.func @expm1_fmf(%arg0 : f32) {
  %0 = math.expm1 %arg0 fastmath<fast> : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @expm1_fmf(%arg0: f32) {
    %0 = math.expm1 %arg0 fastmath<fast> : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "expm1_fmf"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.expm1"(%arg0) <{fastmath = #arith.fastmath<fast>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expm1_accept_2 {
            input: r#"func.func @expm1_0dvector(%arg0 : vector<f32>) {
  %0 = math.expm1 %arg0 : vector<f32>
  func.return
}
"#,
            custom: r#"module {
  func.func @expm1_0dvector(%arg0: vector<f32>) {
    %0 = math.expm1 %arg0 : vector<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "expm1_0dvector"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "math.expm1"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<f32>) -> vector<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
