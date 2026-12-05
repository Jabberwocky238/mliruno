use super::*;

#[mlir::op(
    "arith.extf",
    format = "$in (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultShape,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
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
pub struct ExtF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for ExtF<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_float_width(a).zip(crate::cast_float_width(b)).is_some_and(|(a, b)| b > a))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extf_accept_0 {
            input: r#"  
func.func @scalar_ext(%v: f8E5M2) -> f16 {
  %w = arith.extf %v : f8E5M2 to f16
  return %w : f16
}
"#,
            custom: r#"module {
  func.func @scalar_ext(%arg0: f8E5M2) -> f16 {
    %0 = arith.extf %arg0 : f8E5M2 to f16
    return %0 : f16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2) -> f16, sym_name = "scalar_ext"}> ({
  ^bb0(%arg0: f8E5M2):
    %0 = "arith.extf"(%arg0) : (f8E5M2) -> f16
    "func.return"(%0) : (f16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_1 {
            input: r#"func.func @scalar_ext(%v: f8E5M2FNUZ) -> f16 {
  %w = arith.extf %v : f8E5M2FNUZ to f16
  return %w : f16
}
"#,
            custom: r#"module {
  func.func @scalar_ext(%arg0: f8E5M2FNUZ) -> f16 {
    %0 = arith.extf %arg0 : f8E5M2FNUZ to f16
    return %0 : f16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E5M2FNUZ) -> f16, sym_name = "scalar_ext"}> ({
  ^bb0(%arg0: f8E5M2FNUZ):
    %0 = "arith.extf"(%arg0) : (f8E5M2FNUZ) -> f16
    "func.return"(%0) : (f16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_2 {
            input: r#"func.func @vector_zero_d(%v: vector<f8E5M2FNUZ>) -> vector<f32> {
  %w = arith.extf %v : vector<f8E5M2FNUZ> to vector<f32>
  return %w : vector<f32>
}
"#,
            custom: r#"module {
  func.func @vector_zero_d(%arg0: vector<f8E5M2FNUZ>) -> vector<f32> {
    %0 = arith.extf %arg0 : vector<f8E5M2FNUZ> to vector<f32>
    return %0 : vector<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<f8E5M2FNUZ>) -> vector<f32>, sym_name = "vector_zero_d"}> ({
  ^bb0(%arg0: vector<f8E5M2FNUZ>):
    %0 = "arith.extf"(%arg0) : (vector<f8E5M2FNUZ>) -> vector<f32>
    "func.return"(%0) : (vector<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_cover_0 {
            input: r#"func.func @extf_f8E8M0FNU_to_f32_no_nan(%arg0 : f8E8M0FNU) -> f32 {
    %0 = arith.extf %arg0 fastmath<nnan> : f8E8M0FNU to f32
    return %0 : f32
}
"#,
            custom: r#"module {
  func.func @extf_f8E8M0FNU_to_f32_no_nan(%arg0: f8E8M0FNU) -> f32 {
    %0 = arith.extf %arg0 fastmath<nnan> : f8E8M0FNU to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f8E8M0FNU) -> f32, sym_name = "extf_f8E8M0FNU_to_f32_no_nan"}> ({
  ^bb0(%arg0: f8E8M0FNU):
    %0 = "arith.extf"(%arg0) <{fastmath = #arith.fastmath<nnan>}> : (f8E8M0FNU) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
