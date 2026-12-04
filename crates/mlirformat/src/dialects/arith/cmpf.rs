use super::*;

#[mlir::op(
    "arith.cmpf",
    format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)",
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
    ods(
        "predicate" = C::Int {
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
                9,
                10,
                11,
                12,
                13,
                14,
                15
            ])
        },
        "fastmath" = C::Dialect("arith.fastmath")
    ),
    types(
        "lhs" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "rhs" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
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
pub struct CmpF<'a> {
    pub predicate: CmpFPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cmpf_accept_0 {
            input: r#"func.func @arith_cmpf_oeq(%arg0: f32, %arg1: f32) -> i1 {
  %oeq = arith.cmpf oeq, %arg0, %arg1 : f32
  return %oeq: i1
}
"#,
            custom: r#"module {
  func.func @arith_cmpf_oeq(%arg0: f32, %arg1: f32) -> i1 {
    %0 = arith.cmpf oeq, %arg0, %arg1 : f32
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> i1, sym_name = "arith_cmpf_oeq"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "arith.cmpf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, predicate = 1 : i64}> : (f32, f32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cmpf_accept_1 {
            input: r#"func.func @arith_cmpf_ogt(%arg0: f32, %arg1: f32) -> i1 {
  %ogt = arith.cmpf ogt, %arg0, %arg1 : f32
  return %ogt: i1
}
"#,
            custom: r#"module {
  func.func @arith_cmpf_ogt(%arg0: f32, %arg1: f32) -> i1 {
    %0 = arith.cmpf ogt, %arg0, %arg1 : f32
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> i1, sym_name = "arith_cmpf_ogt"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "arith.cmpf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, predicate = 2 : i64}> : (f32, f32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cmpf_accept_2 {
            input: r#"func.func @arith_cmpf_oge(%arg0: f32, %arg1: f32) -> i1 {
  %oge = arith.cmpf oge, %arg0, %arg1 : f32
  return %oge: i1
}
"#,
            custom: r#"module {
  func.func @arith_cmpf_oge(%arg0: f32, %arg1: f32) -> i1 {
    %0 = arith.cmpf oge, %arg0, %arg1 : f32
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32) -> i1, sym_name = "arith_cmpf_oge"}> ({
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = "arith.cmpf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>, predicate = 3 : i64}> : (f32, f32) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
