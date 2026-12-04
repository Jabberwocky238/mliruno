use super::*;

#[mlir::op(
    "arith.convertf",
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
pub struct ConvertF<'a> {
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
        accept convertf_upstream {
            input: r#"func.func @test_convertf(%arg0 : f16) -> bf16 {
  %0 = arith.convertf %arg0 : f16 to bf16
  return %0 : bf16
}
"#,
            custom: r#"module {
  func.func @test_convertf(%arg0: f16) -> bf16 {
    %0 = arith.convertf %arg0 : f16 to bf16
    return %0 : bf16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f16) -> bf16, sym_name = "test_convertf"}> ({
  ^bb0(%arg0: f16):
    %0 = "arith.convertf"(%arg0) : (f16) -> bf16
    "func.return"(%0) : (bf16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
