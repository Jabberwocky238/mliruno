use super::*;

#[mlir::op(
    "arith.cmpi",
    format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameTypeOperands,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("predicate" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: Some(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            8,
            9
        ])
    }),
    types(
        "lhs" = Tp::Or(&[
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
            ]))
        ]),
        "rhs" = Tp::Or(&[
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
            ]))
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ])
    ),
    matches("result type has i1 element type and same shape as operands" = With(
        "lhs",
        "result",
        Xf::I1Shape
    ))
)]
pub struct CmpI<'a> {
    pub predicate: CmpIPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cmpi_accept_0 {
            input: r#"func.func @cmpi_0dvector(%arg0 : vector<i32>, %arg1 : vector<i32>) {
  %0 = arith.cmpi ult, %arg0, %arg1 : vector<i32>
  func.return
}
"#,
            custom: r#"module {
  func.func @cmpi_0dvector(%arg0: vector<i32>, %arg1: vector<i32>) {
    %0 = arith.cmpi ult, %arg0, %arg1 : vector<i32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<i32>, vector<i32>) -> (), sym_name = "cmpi_0dvector"}> ({
  ^bb0(%arg0: vector<i32>, %arg1: vector<i32>):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 6 : i64}> : (vector<i32>, vector<i32>) -> vector<i1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cmpi_accept_1 {
            input: r#"func.func @cmpi_2dvector(%arg0 : vector<4x3xi32>, %arg1 : vector<4x3xi32>) {
  %0 = arith.cmpi ult, %arg0, %arg1 : vector<4x3xi32>
  func.return
}
"#,
            custom: r#"module {
  func.func @cmpi_2dvector(%arg0: vector<4x3xi32>, %arg1: vector<4x3xi32>) {
    %0 = arith.cmpi ult, %arg0, %arg1 : vector<4x3xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4x3xi32>, vector<4x3xi32>) -> (), sym_name = "cmpi_2dvector"}> ({
  ^bb0(%arg0: vector<4x3xi32>, %arg1: vector<4x3xi32>):
    %0 = "arith.cmpi"(%arg0, %arg1) <{predicate = 6 : i64}> : (vector<4x3xi32>, vector<4x3xi32>) -> vector<4x3xi1>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cmpi_accept_2 {
            input: r#"func.func @cmpi_dynamic_shape_no_fold(%arg0: tensor<?xi32>) -> tensor<?xi1> {
  %0 = arith.cmpi eq, %arg0, %arg0 : tensor<?xi32>
  return %0 : tensor<?xi1>
}
"#,
            custom: r#"module {
  func.func @cmpi_dynamic_shape_no_fold(%arg0: tensor<?xi32>) -> tensor<?xi1> {
    %0 = arith.cmpi eq, %arg0, %arg0 : tensor<?xi32>
    return %0 : tensor<?xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xi32>) -> tensor<?xi1>, sym_name = "cmpi_dynamic_shape_no_fold"}> ({
  ^bb0(%arg0: tensor<?xi32>):
    %0 = "arith.cmpi"(%arg0, %arg0) <{predicate = 0 : i64}> : (tensor<?xi32>, tensor<?xi32>) -> tensor<?xi1>
    "func.return"(%0) : (tensor<?xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
