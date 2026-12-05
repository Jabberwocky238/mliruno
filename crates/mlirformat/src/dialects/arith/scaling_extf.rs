use super::*;

#[mlir::op(
    "arith.scaling_extf",
    format = "$in `,` $scale (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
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
pub struct ScalingExtF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for ScalingExtF<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        inputs.first().zip(outputs.first()).is_some_and(|(a, b)| crate::cast_same_container(a, b) && crate::cast_float_width(a.element_type()).zip(crate::cast_float_width(b.element_type())).is_some_and(|(a, b)| b > a))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scaling_extf_upstream {
            input: r#"func.func @conversion_scalar(%in: f8E5M2, %scale: f8E8M0FNU) -> f32 {
    %ext = arith.scaling_extf %in, %scale : f8E5M2, f8E8M0FNU to f32
    return %ext : f32
}
"#,
            custom: r#"module {
  func.func @conversion_scalar(%arg0: f8E5M2, %arg1: f8E8M0FNU) -> f32 {
    %0 = arith.scaling_extf %arg0, %arg1 : f8E5M2, f8E8M0FNU to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2, f8E8M0FNU) -> f32, sym_name = "conversion_scalar"}> ({
  ^bb0(%arg0: f8E5M2, %arg1: f8E8M0FNU):
    %0 = "arith.scaling_extf"(%arg0, %arg1) : (f8E5M2, f8E8M0FNU) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
