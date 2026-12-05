use super::*;

#[mlir::op(
    "arith.index_cast",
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
pub struct IndexCast<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for IndexCast<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_elementwise(inputs, outputs, crate::cast_index_int)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept index_cast_accept_0 {
            input: r#"func.func private @private2(%arg0: i32) {
  %0 = arith.index_cast %arg0 {tag = "in_private2"} : i32 to index
  return
}
"#,
            custom: r#"module {
  func.func private @private2(%arg0: i32) {
    %0 = arith.index_cast %arg0 {tag = "in_private2"} : i32 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "private2", sym_visibility = "private"}> ({
  ^bb0(%arg0: i32):
    %0 = "arith.index_cast"(%arg0) {tag = "in_private2"} : (i32) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_cast_accept_1 {
            input: r#"func.func @index_cast(%arg0: index, %arg1: i1) {
  %0 = arith.index_cast %arg0: index to i1
  %1 = arith.index_cast %arg1: i1 to index
  return
}
"#,
            custom: r#"module {
  func.func @index_cast(%arg0: index, %arg1: i1) {
    %0 = arith.index_cast %arg0 : index to i1
    %1 = arith.index_cast %arg1 : i1 to index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, i1) -> (), sym_name = "index_cast"}> ({
  ^bb0(%arg0: index, %arg1: i1):
    %0 = "arith.index_cast"(%arg0) : (index) -> i1
    %1 = "arith.index_cast"(%arg1) : (i1) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept index_cast_accept_2 {
            input: r#"func.func @indexCastOfIndexCast_i8_roundtrip(%arg0: i8) -> i8 {
  %0 = arith.index_cast %arg0 : i8 to index
  %1 = arith.index_cast %0 : index to i8
  return %1 : i8
}
"#,
            custom: r#"module {
  func.func @indexCastOfIndexCast_i8_roundtrip(%arg0: i8) -> i8 {
    %0 = arith.index_cast %arg0 : i8 to index
    %1 = arith.index_cast %0 : index to i8
    return %1 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i8) -> i8, sym_name = "indexCastOfIndexCast_i8_roundtrip"}> ({
  ^bb0(%arg0: i8):
    %0 = "arith.index_cast"(%arg0) : (i8) -> index
    %1 = "arith.index_cast"(%0) : (index) -> i8
    "func.return"(%1) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
