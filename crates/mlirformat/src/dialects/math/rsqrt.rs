use super::*;

#[mlir::op(
    "math.rsqrt",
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
pub struct RsqrtOp<'a> {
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
        accept rsqrt_accept_0 {
            input: r#"func.func @rsqrt(%arg0 : f32) {
  %0 = math.rsqrt %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @rsqrt(%arg0: f32) {
    %0 = math.rsqrt %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "rsqrt"}> ({
  ^bb0(%arg0: f32):
    %0 = "math.rsqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rsqrt_accept_1 {
            input: r#"func.func @rsqrt_double(%arg0 : f64) {
  %0 = math.rsqrt %arg0 : f64
  func.return
}
"#,
            custom: r#"module {
  func.func @rsqrt_double(%arg0: f64) {
    %0 = math.rsqrt %arg0 : f64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> (), sym_name = "rsqrt_double"}> ({
  ^bb0(%arg0: f64):
    %0 = "math.rsqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rsqrt_accept_2 {
            input: r#"func.func @rsqrt_0dvector(%arg0 : vector<f32>) {
  %0 = math.rsqrt %arg0 : vector<f32>
  func.return
}
"#,
            custom: r#"module {
  func.func @rsqrt_0dvector(%arg0: vector<f32>) {
    %0 = math.rsqrt %arg0 : vector<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f32>) -> (), sym_name = "rsqrt_0dvector"}> ({
  ^bb0(%arg0: vector<f32>):
    %0 = "math.rsqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<f32>) -> vector<f32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
