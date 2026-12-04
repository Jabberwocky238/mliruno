use super::*;

#[mlir::op(
    "arith.truncf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out),
    types(
        "in" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "out" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct TruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept truncf_upstream {
            input: r#"func.func @truncf(%arg0: bf16) {
  %0 = arith.truncf %arg0 : bf16 to f4E2M1FN
  return
}
"#,
            custom: r#"module {
  func.func @truncf(%arg0: bf16) {
    %0 = arith.truncf %arg0 : bf16 to f4E2M1FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (bf16) -> (), sym_name = "truncf"}> ({
  ^bb0(%arg0: bf16):
    %0 = "arith.truncf"(%arg0) : (bf16) -> f4E2M1FN
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
