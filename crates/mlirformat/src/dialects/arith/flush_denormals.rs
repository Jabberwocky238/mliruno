use super::*;

#[mlir::op(
    "arith.flush_denormals",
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
pub struct FlushDenormals<'a> {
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
        accept flush_denormals_accept_0 {
            input: r#"func.func @flush_denormals_f32(%arg0: f32) -> f32 {
  %0 = arith.flush_denormals %arg0 : f32
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @flush_denormals_f32(%arg0: f32) -> f32 {
    %0 = arith.flush_denormals %arg0 : f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "flush_denormals_f32"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.flush_denormals"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept flush_denormals_accept_1 {
            input: r#"func.func @flush_denormals_f16(%arg0: f16) -> f16 {
  %0 = arith.flush_denormals %arg0 : f16
  return %0 : f16
}
"#,
            custom: r#"module {
  func.func @flush_denormals_f16(%arg0: f16) -> f16 {
    %0 = arith.flush_denormals %arg0 : f16
    return %0 : f16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16) -> f16, sym_name = "flush_denormals_f16"}> ({
  ^bb0(%arg0: f16):
    %0 = "arith.flush_denormals"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f16) -> f16
    "func.return"(%0) : (f16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept flush_denormals_accept_2 {
            input: r#"func.func @flush_denormals_f64(%arg0: f64) -> f64 {
  %0 = arith.flush_denormals %arg0 : f64
  return %0 : f64
}
"#,
            custom: r#"module {
  func.func @flush_denormals_f64(%arg0: f64) -> f64 {
    %0 = arith.flush_denormals %arg0 : f64
    return %0 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f64) -> f64, sym_name = "flush_denormals_f64"}> ({
  ^bb0(%arg0: f64):
    %0 = "arith.flush_denormals"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f64) -> f64
    "func.return"(%0) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
