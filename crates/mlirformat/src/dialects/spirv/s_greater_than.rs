#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.SGreaterThan`: Signed-integer comparison if Operand 1 is greater than  Operand 2.
///
/// Result Type must be a scalar or vector of Boolean type.
///
/// The type of Operand 1 and Operand 2  must be a scalar or vector of
/// integer type.  They must have the same component width, and they must
/// have the same number of components as Result Type.
///
/// Results are computed per component.
///
/// #### Example:
///
/// ```mlir
/// %4 = spirv.SGreaterThan %0, %1 : i32
/// %5 = spirv.SGreaterThan %2, %3 : vector<4xi32>
///
/// ```
#[mlir::op(
    "spirv.SGreaterThan",
    format = "$operand1 `,` $operand2 `:` type($operand1) attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape,
        SameTypeOperands,
        SignedOp,
        UsableInSpecConstantOp
    ),
    effects(),
    kinds(results = [K::BoolLike]),
    types(
        "operand1" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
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
            ])
        ]),
        "operand2" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::And(&[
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
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    )
                ])),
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
            ])
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::And(&[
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
            ])
        ])
    ),
    matches("type of result to correspond to the `i1` equivalent of the operand" = With(
        "operand1",
        "result",
        Xf::I1Shape
    ))
)]
pub struct SGreaterThanOp<'a> {
    #[slot(operand1_ty)]
    pub operand1: ValueId,
    #[slot(operand1_ty)]
    pub operand2: ValueId,
    pub operand1_ty: Type<'a>,
    #[dtype(i1 = operand1_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sgreaterthan_accept_0 {
            input: r#"func.func @sgt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
  %0 = spirv.SGreaterThan %arg0, %arg1 : vector<4xi32>
  return %0 : vector<4xi1>
}
"#,
            custom: r#"module {
  func.func @sgt_vector(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi1> {
    %0 = spirv.SGreaterThan %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi1>, sym_name = "sgt_vector"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "spirv.SGreaterThan"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi1>
    "func.return"(%0) : (vector<4xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sgreaterthan_accept_1 {
            input: r#"func.func @sgt_same(%arg0 : i32, %arg1 : vector<3xi32>) -> (i1, vector<3xi1>) {
  %0 = spirv.SGreaterThan %arg0, %arg0 : i32
  %1 = spirv.SGreaterThan %arg1, %arg1 : vector<3xi32>

  return %0, %1 : i1, vector<3xi1>
}

func.func @const_fold_scalar_sgt() -> (i1, i1) {
  %c4 = spirv.Constant 4 : i32
  %c5 = spirv.Constant 5 : i32
  %c6 = spirv.Constant 6 : i32

  %0 = spirv.SGreaterThan %c5, %c6 : i32
  %1 = spirv.SGreaterThan %c5, %c4 : i32

  return %0, %1 : i1, i1
}

func.func @const_fold_vector_sgt() -> vector<3xi1> {
  %cv0 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
  %cv1 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>

  %0 = spirv.SGreaterThan %cv0, %cv1 : vector<3xi32>

  return %0 : vector<3xi1>
}
"#,
            custom: r#"module {
  func.func @sgt_same(%arg0: i32, %arg1: vector<3xi32>) -> (i1, vector<3xi1>) {
    %0 = spirv.SGreaterThan %arg0, %arg0 : i32
    %1 = spirv.SGreaterThan %arg1, %arg1 : vector<3xi32>
    return %0, %1 : i1, vector<3xi1>
  }
  func.func @const_fold_scalar_sgt() -> (i1, i1) {
    %cst4_i32 = spirv.Constant 4 : i32
    %cst5_i32 = spirv.Constant 5 : i32
    %cst6_i32 = spirv.Constant 6 : i32
    %0 = spirv.SGreaterThan %cst5_i32, %cst6_i32 : i32
    %1 = spirv.SGreaterThan %cst5_i32, %cst4_i32 : i32
    return %0, %1 : i1, i1
  }
  func.func @const_fold_vector_sgt() -> vector<3xi1> {
    %cst_vec_3xi32 = spirv.Constant dense<[-1, -4, 3]> : vector<3xi32>
    %cst_vec_3xi32_0 = spirv.Constant dense<[-1, -3, 2]> : vector<3xi32>
    %0 = spirv.SGreaterThan %cst_vec_3xi32, %cst_vec_3xi32_0 : vector<3xi32>
    return %0 : vector<3xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, vector<3xi32>) -> (i1, vector<3xi1>), sym_name = "sgt_same"}> ({
  ^bb0(%arg0: i32, %arg1: vector<3xi32>):
    %8 = "spirv.SGreaterThan"(%arg0, %arg0) : (i32, i32) -> i1
    %9 = "spirv.SGreaterThan"(%arg1, %arg1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%8, %9) : (i1, vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (i1, i1), sym_name = "const_fold_scalar_sgt"}> ({
    %3 = "spirv.Constant"() <{value = 4 : i32}> : () -> i32
    %4 = "spirv.Constant"() <{value = 5 : i32}> : () -> i32
    %5 = "spirv.Constant"() <{value = 6 : i32}> : () -> i32
    %6 = "spirv.SGreaterThan"(%4, %5) : (i32, i32) -> i1
    %7 = "spirv.SGreaterThan"(%4, %3) : (i32, i32) -> i1
    "func.return"(%6, %7) : (i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi1>, sym_name = "const_fold_vector_sgt"}> ({
    %0 = "spirv.Constant"() <{value = dense<[-1, -4, 3]> : vector<3xi32>}> : () -> vector<3xi32>
    %1 = "spirv.Constant"() <{value = dense<[-1, -3, 2]> : vector<3xi32>}> : () -> vector<3xi32>
    %2 = "spirv.SGreaterThan"(%0, %1) : (vector<3xi32>, vector<3xi32>) -> vector<3xi1>
    "func.return"(%2) : (vector<3xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sgreaterthan_accept_2 {
            input: r#"spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []> {
  spirv.func @kernel(%input: i64) "None" {
    %cst0_i64 = spirv.Constant 0 : i64
    %true = spirv.Constant true
    %false = spirv.Constant false
    spirv.mlir.loop {
      spirv.Branch ^loop_header(%input : i64)
    ^loop_header(%arg1: i64):
      %gt = spirv.SGreaterThan %arg1, %cst0_i64 : i64
      %var = spirv.Variable : !spirv.ptr<i1, Function>
      spirv.mlir.selection {
        spirv.BranchConditional %gt, ^then, ^else
      ^then:
        spirv.Store "Function" %var, %true : i1
        spirv.Branch ^selection_merge
      ^else:
        spirv.Store "Function" %var, %false : i1
        spirv.Branch ^selection_merge
      ^selection_merge:
        spirv.mlir.merge
      }
      %load = spirv.Load "Function" %var : i1
      spirv.BranchConditional %load, ^continue(%arg1 : i64), ^loop_merge
    ^continue(%arg2: i64):
      %lt = spirv.SLessThan %arg2, %cst0_i64 : i64
      spirv.Store "Function" %var, %lt : i1
      spirv.Branch ^loop_header(%arg2 : i64)
    ^loop_merge:
      spirv.mlir.merge
    }
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Physical64 OpenCL requires #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []> {
    spirv.func @kernel(%arg0: i64) "None" {
      %cst0_i64 = spirv.Constant 0 : i64
      %true = spirv.Constant true
      %false = spirv.Constant false
      spirv.mlir.loop {
        spirv.Branch ^bb1(%arg0 : i64)
      ^bb1(%0: i64):  // 2 preds: ^bb0, ^bb2
        %1 = spirv.SGreaterThan %0, %cst0_i64 : i64
        %2 = spirv.Variable : !spirv.ptr<i1, Function>
        spirv.mlir.selection {
          spirv.BranchConditional %1, ^bb1, ^bb2
        ^bb1:  // pred: ^bb0
          spirv.Store "Function" %2, %true : i1
          spirv.Branch ^bb3
        ^bb2:  // pred: ^bb0
          spirv.Store "Function" %2, %false : i1
          spirv.Branch ^bb3
        ^bb3:  // 2 preds: ^bb1, ^bb2
          spirv.mlir.merge
        }
        %3 = spirv.Load "Function" %2 : i1
        spirv.BranchConditional %3, ^bb2(%0 : i64), ^bb3
      ^bb2(%4: i64):  // pred: ^bb1
        %5 = spirv.SLessThan %4, %cst0_i64 : i64
        spirv.Store "Function" %2, %5 : i1
        spirv.Branch ^bb1(%4 : i64)
      ^bb3:  // pred: ^bb1
        spirv.mlir.merge
      }
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Physical64>, memory_model = #spirv.memory_model<OpenCL>, vce_triple = #spirv.vce<v1.0, [Kernel, Linkage, Addresses, Int64], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i64) -> (), sym_name = "kernel"}> ({
    ^bb0(%arg0: i64):
      %0 = "spirv.Constant"() <{value = 0 : i64}> : () -> i64
      %1 = "spirv.Constant"() <{value = true}> : () -> i1
      %2 = "spirv.Constant"() <{value = false}> : () -> i1
      "spirv.mlir.loop"() <{loop_control = #spirv.loop_control<None>}> ({
        "spirv.Branch"(%arg0)[^bb1] : (i64) -> ()
      ^bb1(%3: i64):  // 2 preds: ^bb0, ^bb2
        %4 = "spirv.SGreaterThan"(%3, %0) : (i64, i64) -> i1
        %5 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<i1, Function>
        "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
          "spirv.BranchConditional"(%4)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
        ^bb1:  // pred: ^bb0
          "spirv.Store"(%5, %1) : (!spirv.ptr<i1, Function>, i1) -> ()
          "spirv.Branch"()[^bb3] : () -> ()
        ^bb2:  // pred: ^bb0
          "spirv.Store"(%5, %2) : (!spirv.ptr<i1, Function>, i1) -> ()
          "spirv.Branch"()[^bb3] : () -> ()
        ^bb3:  // 2 preds: ^bb1, ^bb2
          "spirv.mlir.merge"() : () -> ()
        }) : () -> ()
        %6 = "spirv.Load"(%5) : (!spirv.ptr<i1, Function>) -> i1
        "spirv.BranchConditional"(%6, %3)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (i1, i64) -> ()
      ^bb2(%7: i64):  // pred: ^bb1
        %8 = "spirv.SLessThan"(%7, %0) : (i64, i64) -> i1
        "spirv.Store"(%5, %8) : (!spirv.ptr<i1, Function>, i1) -> ()
        "spirv.Branch"(%7)[^bb1] : (i64) -> ()
      ^bb3:  // pred: ^bb1
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
