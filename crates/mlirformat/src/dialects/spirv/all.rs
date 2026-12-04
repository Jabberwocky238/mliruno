#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.All`: Result is true if all components of Vector are true.
///
/// Result Type must be a Boolean type scalar.
///
/// Vector must be a vector of Boolean type.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %result = spirv.All %vector : vector<4xi1>
/// ```
#[mlir::op(
    "spirv.All",
    format = "$vector attr-dict `:` type($vector)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Vector],
        results = [K::Bool]
    ),
    types(
        "vector" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Rank(
                Cmp::Eq,
                1
            ),
            Tp::FixedVector,
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            )),
            Tp::Or(&[
                Tp::NumElements(
                    Cmp::Eq,
                    2
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    3
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    4
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    8
                ),
                Tp::NumElements(
                    Cmp::Eq,
                    16
                )
            ])
        ]),
        "result" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct AllOp<'a> {
    #[slot(vector_ty)]
    pub vector: ValueId,
    pub vector_ty: Type<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept all_accept_0 {
            input: r#"func.func @all_vector2(%arg0: vector<2xi1>) -> i1 {
  %0 = spirv.All %arg0 : vector<2xi1>
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @all_vector2(%arg0: vector<2xi1>) -> i1 {
    %0 = spirv.All %arg0 : vector<2xi1>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xi1>) -> i1, sym_name = "all_vector2"}> ({
  ^bb0(%arg0: vector<2xi1>):
    %0 = "spirv.All"(%arg0) : (vector<2xi1>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_accept_1 {
            input: r#"func.func @all_vector3(%arg0: vector<3xi1>) -> i1 {
  %0 = spirv.All %arg0 : vector<3xi1>
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @all_vector3(%arg0: vector<3xi1>) -> i1 {
    %0 = spirv.All %arg0 : vector<3xi1>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<3xi1>) -> i1, sym_name = "all_vector3"}> ({
  ^bb0(%arg0: vector<3xi1>):
    %0 = "spirv.All"(%arg0) : (vector<3xi1>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept all_accept_2 {
            input: r#"func.func @all_vector4(%arg0: vector<4xi1>) -> i1 {
  %0 = spirv.All %arg0 : vector<4xi1>
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @all_vector4(%arg0: vector<4xi1>) -> i1 {
    %0 = spirv.All %arg0 : vector<4xi1>
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi1>) -> i1, sym_name = "all_vector4"}> ({
  ^bb0(%arg0: vector<4xi1>):
    %0 = "spirv.All"(%arg0) : (vector<4xi1>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify all_reject_verify_3 {
            input: r#"func.func @all_wrong_result_type(%arg0: vector<2xi1>) -> vector<2xi1> {
  %0 = "spirv.All"(%arg0) : (vector<2xi1>) -> vector<2xi1>
  return %0 : vector<2xi1>
}
"#,
            error: r#"'spirv.All' op result #0 must be bool, but got 'vector<2xi1>'"#,
        }
    }
}
