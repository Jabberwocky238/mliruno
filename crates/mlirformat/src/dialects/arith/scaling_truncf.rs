use super::*;

#[mlir::op(
    "arith.scaling_truncf",
    format = "$in `,` $scale ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out),
    types(
        "in" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "scale" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "out" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct ScalingTruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scaling_truncf_upstream {
            input: r#"func.func @conversion_scalar(%in: f32, %scale: f8E8M0FNU) -> f8E5M2 {
    %ext = arith.scaling_truncf %in, %scale : f32, f8E8M0FNU to f8E5M2
    return %ext : f8E5M2
}
"#,
            custom: r#"module {
  func.func @conversion_scalar(%arg0: f32, %arg1: f8E8M0FNU) -> f8E5M2 {
    %0 = arith.scaling_truncf %arg0, %arg1 : f32, f8E8M0FNU to f8E5M2
    return %0 : f8E5M2
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f8E8M0FNU) -> f8E5M2, sym_name = "conversion_scalar"}> ({
  ^bb0(%arg0: f32, %arg1: f8E8M0FNU):
    %0 = "arith.scaling_truncf"(%arg0, %arg1) : (f32, f8E8M0FNU) -> f8E5M2
    "func.return"(%0) : (f8E5M2) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
