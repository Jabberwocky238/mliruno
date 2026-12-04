#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.cond_if`: Conditional if operator.
///
/// Evaluates a Boolean condition and then takes one of two distinct execution
/// paths. This implements the semantic If-then-else structure.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "tosa.cond_if",
    results(output_list),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    types(
        "condition" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ]),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "input_list" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ]),
        "output_list" = Tp::And(&[
            Tp::Tensor,
            Tp::Or(&[
                Tp::And(&[
                    Tp::RankedTensor,
                    Tp::DimsNonZero
                ]),
                Tp::UnrankedTensor
            ])
        ])
    )
)]
pub struct IfOp<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(input_list_ty)]
    pub input_list: Vec<ValueId>,
    pub then_graph: RegionId,
    pub else_graph: RegionId,
    pub condition_ty: Type<'a>,
    pub input_list_ty: Vec<Type<'a>>,
    pub output_list: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cond_if_accept_0 {
            input: r#"func.func @if_test(%arg0 : tensor<f32>, %arg1 : tensor<f32>, %arg2 : tensor<i1>) -> (tensor<f32>) {
  %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<f32> {

    tosa.yield %arg0 : tensor<f32>

  } else {

    tosa.yield %arg1 : tensor<f32>

  }

  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @if_test(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
    %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<f32> {
      tosa.yield %arg0 : tensor<f32>
    } else {
      tosa.yield %arg1 : tensor<f32>
    }
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>, tensor<f32>, tensor<i1>) -> tensor<f32>, sym_name = "if_test"}> ({
  ^bb0(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2) ({
      "tosa.yield"(%arg0) : (tensor<f32>) -> ()
    }, {
      "tosa.yield"(%arg1) : (tensor<f32>) -> ()
    }) : (tensor<i1>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_if_accept_1 {
            input: r#"func.func @test_cond_if(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
  %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<f32> {
    %1 = tosa.add %arg0, %arg1 : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.yield %1 : tensor<f32>
  } else {
    %1 = tosa.sub %arg0, %arg1 : (tensor<f32>, tensor<f32>) -> tensor<f32>
    tosa.yield %1 : tensor<f32>
  }
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @test_cond_if(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
    %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<f32> {
      %1 = tosa.add %arg0, %arg1 : (tensor<f32>, tensor<f32>) -> tensor<f32>
      tosa.yield %1 : tensor<f32>
    } else {
      %1 = tosa.sub %arg0, %arg1 : (tensor<f32>, tensor<f32>) -> tensor<f32>
      tosa.yield %1 : tensor<f32>
    }
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>, tensor<f32>, tensor<i1>) -> tensor<f32>, sym_name = "test_cond_if"}> ({
  ^bb0(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2) ({
      %2 = "tosa.add"(%arg0, %arg1) : (tensor<f32>, tensor<f32>) -> tensor<f32>
      "tosa.yield"(%2) : (tensor<f32>) -> ()
    }, {
      %1 = "tosa.sub"(%arg0, %arg1) : (tensor<f32>, tensor<f32>) -> tensor<f32>
      "tosa.yield"(%1) : (tensor<f32>) -> ()
    }) : (tensor<i1>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_if_accept_2 {
            input: r#"func.func @test_regions(%arg0: tensor<i64>, %arg1: tensor<i64>, %arg2: tensor<i1>) -> tensor<i64> {
  %0 = tosa.cond_if %arg2 : tensor<i1> -> (tensor<i64>) {
    %1 = tosa.add %arg0, %arg1 : (tensor<i64>, tensor<i64>) -> tensor<i64>
    tosa.yield %1 : tensor<i64>
  } else {
    %1 = tosa.sub %arg0, %arg1 : (tensor<i64>, tensor<i64>) -> tensor<i64>
    tosa.yield %1 : tensor<i64>
  }
  return %0 : tensor<i64>
}
"#,
            custom: r#"module {
  func.func @test_regions(%arg0: tensor<i64>, %arg1: tensor<i64>, %arg2: tensor<i1>) -> tensor<i64> {
    %0 = tosa.cond_if %arg2 : tensor<i1> -> tensor<i64> {
      %1 = tosa.add %arg0, %arg1 : (tensor<i64>, tensor<i64>) -> tensor<i64>
      tosa.yield %1 : tensor<i64>
    } else {
      %1 = tosa.sub %arg0, %arg1 : (tensor<i64>, tensor<i64>) -> tensor<i64>
      tosa.yield %1 : tensor<i64>
    }
    return %0 : tensor<i64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<i64>, tensor<i64>, tensor<i1>) -> tensor<i64>, sym_name = "test_regions"}> ({
  ^bb0(%arg0: tensor<i64>, %arg1: tensor<i64>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2) ({
      %2 = "tosa.add"(%arg0, %arg1) : (tensor<i64>, tensor<i64>) -> tensor<i64>
      "tosa.yield"(%2) : (tensor<i64>) -> ()
    }, {
      %1 = "tosa.sub"(%arg0, %arg1) : (tensor<i64>, tensor<i64>) -> tensor<i64>
      "tosa.yield"(%1) : (tensor<i64>) -> ()
    }) : (tensor<i1>) -> tensor<i64>
    "func.return"(%0) : (tensor<i64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cond_if_reject_verify_3 {
            input: r#"func.func @test_cond_if_input_list_mismatch_then_block(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
  %0 = "tosa.cond_if"(%arg2, %arg0, %arg1) ({
  ^bb0(%arg3: tensor<f32>):
    tosa.yield %arg3 : tensor<f32>
  },  {
  ^bb0(%arg4: tensor<f32>):
    tosa.yield %arg4 : tensor<f32>
  }) : (tensor<i1>, tensor<f32>, tensor<f32>) -> tensor<f32>
  return %0 : tensor<f32>

}
"#,
            error: r#"'tosa.cond_if' op require same number of values in 'then_graph' arguments (1) and 'input_list' (2)"#,
        }
        reject_verify cond_if_reject_verify_4 {
            input: r#"func.func @test_cond_if_input_list_mismatch_then_block_2(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
  %0 = "tosa.cond_if"(%arg2, %arg0) ({
  ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
    tosa.yield %arg3 : tensor<f32>
  },  {
  ^bb0(%arg4: tensor<f32>):
    tosa.yield %arg4 : tensor<f32>
  }) : (tensor<i1>, tensor<f32>) -> tensor<f32>
  return %0 : tensor<f32>

}
"#,
            error: r#"'tosa.cond_if' op require same number of values in 'then_graph' arguments (2) and 'input_list' (1)"#,
        }
        accept cond_if_cover_0 {
            input: r#"func.func @test_cond_if_isolated_from_above(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
  %0 = "tosa.cond_if"(%arg2, %arg0, %arg1) ({
    ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
      tosa.yield %arg3 : tensor<f32>
    },  {
    ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
      tosa.yield %arg4 : tensor<f32>
    }) : (tensor<i1>, tensor<f32>, tensor<f32>) -> tensor<f32>
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @test_cond_if_isolated_from_above(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>) -> tensor<f32> {
    %0 = tosa.cond_if %arg2 (%arg3 = %arg0, %arg4 = %arg1) : tensor<i1> (tensor<f32>, tensor<f32>) -> tensor<f32> {
    ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
      tosa.yield %arg3 : tensor<f32>
    } else {
    ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
      tosa.yield %arg4 : tensor<f32>
    }
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<f32>, tensor<f32>, tensor<i1>) -> tensor<f32>, sym_name = "test_cond_if_isolated_from_above"}> ({
  ^bb0(%arg0: tensor<f32>, %arg1: tensor<f32>, %arg2: tensor<i1>):
    %0 = "tosa.cond_if"(%arg2, %arg0, %arg1) ({
    ^bb0(%arg5: tensor<f32>, %arg6: tensor<f32>):
      "tosa.yield"(%arg5) : (tensor<f32>) -> ()
    }, {
    ^bb0(%arg3: tensor<f32>, %arg4: tensor<f32>):
      "tosa.yield"(%arg4) : (tensor<f32>) -> ()
    }) : (tensor<i1>, tensor<f32>, tensor<f32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cond_if_variant3_hand_cover_0 {
            input: r#"func.func @f(%c: tensor<i1>) {
  "tosa.cond_if"(%c) ({
    "tosa.yield"() : () -> ()
  }, {
    "tosa.yield"() : () -> ()
  }) : (tensor<i1>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: tensor<i1>) {
    tosa.cond_if %arg0 : tensor<i1> -> () {
      tosa.yield  : 
    } else {
      tosa.yield  : 
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<i1>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: tensor<i1>):
    "tosa.cond_if"(%arg0) ({
      "tosa.yield"() : () -> ()
    }, {
      "tosa.yield"() : () -> ()
    }) : (tensor<i1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
