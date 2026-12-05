use super::*;

#[mlir::op(
    "arith.uitofp",
    format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)",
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
    ods("nonNeg" = C::Unit),
    types(
        "in" = Tp::Or(&[
            Tp::And(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Not(&Tp::Int(
                    Some(0),
                    None
                ))
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ]),
            Tp::And(&[
                Tp::Tensor,
                Tp::Elem(&Tp::And(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Not(&Tp::Int(
                        Some(0),
                        None
                    ))
                ]))
            ])
        ]),
        "out" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct UIToFP<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for UIToFP<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_int_width(a).is_some() && crate::cast_float_width(b).is_some())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept uitofp_accept_0 {
            input: r#"func.func @ops_nneg_not_set(%arg0: i32) {
  %0 = arith.extui %arg0 : i32 to i64
  %1 = arith.uitofp %arg0 : i32 to f32
  return
}
"#,
            custom: r#"module {
  func.func @ops_nneg_not_set(%arg0: i32) {
    %0 = arith.extui %arg0 : i32 to i64
    %1 = arith.uitofp %arg0 : i32 to f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "ops_nneg_not_set"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extui"(%arg0) : (i32) -> i64
    %1 = "arith.uitofp"(%arg0) : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept uitofp_accept_1 {
            input: r#"func.func @ops_supporting_nneg(%arg0: i32) {
  %0 = arith.extui %arg0 nneg : i32 to i64
  %1 = arith.uitofp %arg0 nneg : i32 to f32
  return
}
"#,
            custom: r#"module {
  func.func @ops_supporting_nneg(%arg0: i32) {
    %0 = arith.extui %arg0 nneg : i32 to i64
    %1 = arith.uitofp %arg0 nneg : i32 to f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "ops_supporting_nneg"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.extui"(%arg0) <{nonNeg}> : (i32) -> i64
    %1 = "arith.uitofp"(%arg0) <{nonNeg}> : (i32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept uitofp_accept_2 {
            input: r#"func.func @uitofp_i16_ext_f64(%a : i16) -> f64 {
  %ext = arith.extui %a : i16 to i64
  %c = arith.constant 1 : i64
  %or = arith.ori %ext, %c : i64
  %r = arith.uitofp %or : i64 to f64
  return %r : f64
}
"#,
            custom: r#"module {
  func.func @uitofp_i16_ext_f64(%arg0: i16) -> f64 {
    %0 = arith.extui %arg0 : i16 to i64
    %c1_i64 = arith.constant 1 : i64
    %1 = arith.ori %0, %c1_i64 : i64
    %2 = arith.uitofp %1 : i64 to f64
    return %2 : f64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i16) -> f64, sym_name = "uitofp_i16_ext_f64"}> ({
  ^bb0(%arg0: i16):
    %0 = "arith.extui"(%arg0) : (i16) -> i64
    %1 = "arith.constant"() <{value = 1 : i64}> : () -> i64
    %2 = "arith.ori"(%0, %1) : (i64, i64) -> i64
    %3 = "arith.uitofp"(%2) : (i64) -> f64
    "func.return"(%3) : (f64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
