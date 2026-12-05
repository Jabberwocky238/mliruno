use super::*;

#[mlir::op(
    "arith.fptoui",
    format = "$in attr-dict `:` type($in) `to` type($out)",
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
    types(
        "in" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "out" = Tp::Or(&[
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
        ])
    )
)]
pub struct FPToUI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for FPToUI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| crate::cast_float_width(a).is_some() && crate::cast_int_width(b).is_some())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fptoui_accept_0 {
            input: r#"func.func @invalid_constant_FPtoUI() -> i32 {
  %c0 = arith.constant -2.0 : f32
  %res = arith.fptoui %c0 : f32 to i32
  return %res : i32
}
"#,
            custom: r#"module {
  func.func @invalid_constant_FPtoUI() -> i32 {
    %cst = arith.constant -2.000000e+00 : f32
    %0 = arith.fptoui %cst : f32 to i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "invalid_constant_FPtoUI"}> ({
    %0 = "arith.constant"() <{value = -2.000000e+00 : f32}> : () -> f32
    %1 = "arith.fptoui"(%0) : (f32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fptoui_accept_1 {
            input: r#"func.func @fptoui(%arg0 : f32, %arg1 : f64) {
  %0 = arith.fptoui %arg0: f32 to i32
  %1 = arith.fptoui %arg0: f32 to i64
  %2 = arith.fptoui %arg1: f64 to i32
  %3 = arith.fptoui %arg1: f64 to i64
  return
}
"#,
            custom: r#"module {
  func.func @fptoui(%arg0: f32, %arg1: f64) {
    %0 = arith.fptoui %arg0 : f32 to i32
    %1 = arith.fptoui %arg0 : f32 to i64
    %2 = arith.fptoui %arg1 : f64 to i32
    %3 = arith.fptoui %arg1 : f64 to i64
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f64) -> (), sym_name = "fptoui"}> ({
  ^bb0(%arg0: f32, %arg1: f64):
    %0 = "arith.fptoui"(%arg0) : (f32) -> i32
    %1 = "arith.fptoui"(%arg0) : (f32) -> i64
    %2 = "arith.fptoui"(%arg1) : (f64) -> i32
    %3 = "arith.fptoui"(%arg1) : (f64) -> i64
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fptoui_accept_2 {
            input: r#"func.func @fptoui_vector(%arg0 : vector<2xf16>, %arg1 : vector<2xf32>, %arg2 : vector<2xf64>) {
  %0 = arith.fptoui %arg0: vector<2xf16> to vector<2xi32>
  %1 = arith.fptoui %arg0: vector<2xf16> to vector<2xi64>
  %2 = arith.fptoui %arg1: vector<2xf32> to vector<2xi32>
  %3 = arith.fptoui %arg1: vector<2xf32> to vector<2xi64>
  %4 = arith.fptoui %arg2: vector<2xf64> to vector<2xi32>
  %5 = arith.fptoui %arg2: vector<2xf64> to vector<2xi64>
  return
}
"#,
            custom: r#"module {
  func.func @fptoui_vector(%arg0: vector<2xf16>, %arg1: vector<2xf32>, %arg2: vector<2xf64>) {
    %0 = arith.fptoui %arg0 : vector<2xf16> to vector<2xi32>
    %1 = arith.fptoui %arg0 : vector<2xf16> to vector<2xi64>
    %2 = arith.fptoui %arg1 : vector<2xf32> to vector<2xi32>
    %3 = arith.fptoui %arg1 : vector<2xf32> to vector<2xi64>
    %4 = arith.fptoui %arg2 : vector<2xf64> to vector<2xi32>
    %5 = arith.fptoui %arg2 : vector<2xf64> to vector<2xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf32>, vector<2xf64>) -> (), sym_name = "fptoui_vector"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf32>, %arg2: vector<2xf64>):
    %0 = "arith.fptoui"(%arg0) : (vector<2xf16>) -> vector<2xi32>
    %1 = "arith.fptoui"(%arg0) : (vector<2xf16>) -> vector<2xi64>
    %2 = "arith.fptoui"(%arg1) : (vector<2xf32>) -> vector<2xi32>
    %3 = "arith.fptoui"(%arg1) : (vector<2xf32>) -> vector<2xi64>
    %4 = "arith.fptoui"(%arg2) : (vector<2xf64>) -> vector<2xi32>
    %5 = "arith.fptoui"(%arg2) : (vector<2xf64>) -> vector<2xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
