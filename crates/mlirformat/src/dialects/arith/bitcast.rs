use super::*;

#[mlir::op(
    "arith.bitcast",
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
            ]),
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat),
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Or(&[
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
                    Tp::AnyFloat
                ]))
            ])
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
            ]),
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat),
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Or(&[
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
                    Tp::AnyFloat
                ]))
            ])
        ])
    )
)]
pub struct Bitcast<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for Bitcast<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, |a, b| !matches!(a, Type::Index) && !matches!(b, Type::Index) && a.bit_width().is_some() && a.bit_width() == b.bit_width())
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcast_accept_0 {
            input: r#"func.func @bitcastSameType(%arg : f32) -> f32 {
  %res = arith.bitcast %arg : f32 to f32
  return %res : f32
}
"#,
            custom: r#"module {
  func.func @bitcastSameType(%arg0: f32) -> f32 {
    %0 = arith.bitcast %arg0 : f32 to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> f32, sym_name = "bitcastSameType"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.bitcast"(%arg0) : (f32) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_1 {
            input: r#"func.func @bitcast_1d(%arg0: vector<2xf32>) {
  arith.bitcast %arg0 : vector<2xf32> to vector<2xi32>
  return
}
"#,
            custom: r#"module {
  func.func @bitcast_1d(%arg0: vector<2xf32>) {
    %0 = arith.bitcast %arg0 : vector<2xf32> to vector<2xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf32>) -> (), sym_name = "bitcast_1d"}> ({
  ^bb0(%arg0: vector<2xf32>):
    %0 = "arith.bitcast"(%arg0) : (vector<2xf32>) -> vector<2xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_2 {
            input: r#"func.func @bitcast_2d(%arg0: vector<2x4xf32>) {
  arith.bitcast %arg0 : vector<2x4xf32> to vector<2x4xi32>
  return
}
"#,
            custom: r#"module {
  func.func @bitcast_2d(%arg0: vector<2x4xf32>) {
    %0 = arith.bitcast %arg0 : vector<2x4xf32> to vector<2x4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x4xf32>) -> (), sym_name = "bitcast_2d"}> ({
  ^bb0(%arg0: vector<2x4xf32>):
    %0 = "arith.bitcast"(%arg0) : (vector<2x4xf32>) -> vector<2x4xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
