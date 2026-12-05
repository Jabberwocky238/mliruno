use super::*;

#[mlir::op(
    "arith.index_castui",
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
            Tp::Index,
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
                Tp::Index
            ])),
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
                    Tp::Index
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
            Tp::Index,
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
                Tp::Index
            ])),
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
                    Tp::Index
                ]))
            ])
        ])
    )
)]
pub struct IndexCastUI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(name = "nonNeg")]
    pub non_neg: bool,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for IndexCastUI<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, crate::cast_index_int)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept index_castui_accept_0 {
            input: r#"func.func @index_castui_nneg(%arg0: i1) {
  %0 = arith.index_castui %arg0 nneg : i1 to index
  return
}
"#,
            custom: r#"module {
  func.func @index_castui_nneg(%arg0: i1) {
    %0 = arith.index_castui %arg0 nneg : i1 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "index_castui_nneg"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.index_castui"(%arg0) <{nonNeg}> : (i1) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_castui_accept_1 {
            input: r#"func.func @index_castui_nneg_not_set(%arg0: i1) {
  %0 = arith.index_castui %arg0 : i1 to index
  return
}
"#,
            custom: r#"module {
  func.func @index_castui_nneg_not_set(%arg0: i1) {
    %0 = arith.index_castui %arg0 : i1 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "index_castui_nneg_not_set"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.index_castui"(%arg0) : (i1) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_castui_accept_2 {
            input: r#"func.func @index_castui(%arg0: index, %arg1: i1) {
  %0 = arith.index_castui %arg0: index to i1
  %1 = arith.index_castui %arg1: i1 to index
  return
}
"#,
            custom: r#"module {
  func.func @index_castui(%arg0: index, %arg1: i1) {
    %0 = arith.index_castui %arg0 : index to i1
    %1 = arith.index_castui %arg1 : i1 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i1) -> (), sym_name = "index_castui"}> ({
  ^bb0(%arg0: index, %arg1: i1):
    %0 = "arith.index_castui"(%arg0) : (index) -> i1
    %1 = "arith.index_castui"(%arg1) : (i1) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
