use super::*;

#[mlir::op(
    "math.clampf",
    format = "$operand `to` ` ` `[` $min `,` $max `]` (`fastmath` `` $fastmath^)? attr-dict `:` type($result)",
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
        "value" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "min" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "max" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "result" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct ClampFOp<'a> {
    #[slot(result)]
    pub operand: ValueId,
    #[slot(result)]
    pub min: ValueId,
    #[slot(result)]
    pub max: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept clampf_accept_0 {
            input: r#"func.func @clampf_bf16(%x: bf16, %lo: bf16, %hi: bf16) -> bf16 {
  %r = math.clampf %x to [%lo, %hi] : bf16
  return %r : bf16
}
"#,
            custom: r#"module {
  func.func @clampf_bf16(%arg0: bf16, %arg1: bf16, %arg2: bf16) -> bf16 {
    %0 = math.clampf %arg0 to [%arg1, %arg2] : bf16
    return %0 : bf16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (bf16, bf16, bf16) -> bf16, sym_name = "clampf_bf16"}> ({
  ^bb0(%arg0: bf16, %arg1: bf16, %arg2: bf16):
    %0 = "math.clampf"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (bf16, bf16, bf16) -> bf16
    "func.return"(%0) : (bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clampf_accept_1 {
            input: r#"func.func @clampf_vector_f16(%x: vector<2xf16>, %lo: vector<2xf16>, %hi: vector<2xf16>) -> vector<2xf16> {
  %r = math.clampf %x to [%lo, %hi] : vector<2xf16>
  return %r : vector<2xf16>
}
"#,
            custom: r#"module {
  func.func @clampf_vector_f16(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>) -> vector<2xf16> {
    %0 = math.clampf %arg0 to [%arg1, %arg2] : vector<2xf16>
    return %0 : vector<2xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> vector<2xf16>, sym_name = "clampf_vector_f16"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>):
    %0 = "math.clampf"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> vector<2xf16>
    "func.return"(%0) : (vector<2xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept clampf_accept_2 {
            input: r#"func.func @clampf_vector_f32(%x: vector<2xf32>, %lo: vector<2xf32>, %hi: vector<2xf32>) -> vector<2xf32> {
  %r = math.clampf %x to [%lo, %hi] : vector<2xf32>
  return %r : vector<2xf32>
}
"#,
            custom: r#"module {
  func.func @clampf_vector_f32(%arg0: vector<2xf32>, %arg1: vector<2xf32>, %arg2: vector<2xf32>) -> vector<2xf32> {
    %0 = math.clampf %arg0 to [%arg1, %arg2] : vector<2xf32>
    return %0 : vector<2xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>, vector<2xf32>, vector<2xf32>) -> vector<2xf32>, sym_name = "clampf_vector_f32"}> ({
  ^bb0(%arg0: vector<2xf32>, %arg1: vector<2xf32>, %arg2: vector<2xf32>):
    %0 = "math.clampf"(%arg0, %arg1, %arg2) <{fastmath = #arith.fastmath<none>}> : (vector<2xf32>, vector<2xf32>, vector<2xf32>) -> vector<2xf32>
    "func.return"(%0) : (vector<2xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
