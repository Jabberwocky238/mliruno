#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.slice_shape`: Extract slice of a shape.
///
/// Extract a shape of size from input.
#[mlir::op("tosa.slice_shape", format = "$input `,` $start `,` $size attr-dict `:` functional-type($input $start $size, $output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, TosaOp, TosaResolvableShapeOperands, TosaShapeOperator), effects(), types("input" = Tp::Dialect("tosa.shape"), "start" = Tp::Or(&[Tp::And(&[Tp::UnrankedTensor, Tp::Elem(&Tp::Int(Some(32), Some(Sign::Signless)))]), Tp::And(&[Tp::RankedTensor, Tp::DimsNonZero, Tp::HasRank, Tp::Rank(Cmp::Eq, 1), Tp::DimsOne, Tp::Elem(&Tp::Int(Some(32), Some(Sign::Signless)))])]), "size" = Tp::Or(&[Tp::And(&[Tp::UnrankedTensor, Tp::Elem(&Tp::Int(Some(32), Some(Sign::Signless)))]), Tp::And(&[Tp::RankedTensor, Tp::DimsNonZero, Tp::HasRank, Tp::Rank(Cmp::Eq, 1), Tp::DimsOne, Tp::Elem(&Tp::Int(Some(32), Some(Sign::Signless)))])]), "output" = Tp::Dialect("tosa.shape")))]
pub struct SliceShapeOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(start_ty)]
    pub start: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(strip = "tosa.shape")]
    pub input_ty: Type<'a>,
    pub start_ty: Type<'a>,
    pub size_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept slice_shape_accept_0 {
            input: r#"func.func @test_slice_shape_non_const_start_size(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) {
  %0 = tosa.const_shape {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %3 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
  return
}
"#,
            custom: r#"module {
  func.func @test_slice_shape_non_const_start_size(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) {
    %0 = tosa.const_shape  {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi32>, tensor<1xi32>) -> (), sym_name = "test_slice_shape_non_const_start_size"}> ({
  ^bb0(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>):
    %0 = "tosa.const_shape"() <{values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.slice_shape"(%0, %arg0, %arg1) : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept slice_shape_accept_1 {
            input: r#"func.func @test_slice_shape_dynamic(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) -> !tosa.shape<3> {
  %0 = tosa.const_shape {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %3 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
  return %3 : !tosa.shape<3>
}
"#,
            custom: r#"module {
  func.func @test_slice_shape_dynamic(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>) -> !tosa.shape<3> {
    %0 = tosa.const_shape  {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = tosa.slice_shape %0, %arg0, %arg1 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    return %1 : !tosa.shape<3>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>, sym_name = "test_slice_shape_dynamic"}> ({
  ^bb0(%arg0: tensor<1xi32>, %arg1: tensor<1xi32>):
    %0 = "tosa.const_shape"() <{values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.slice_shape"(%0, %arg0, %arg1) : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
    "func.return"(%1) : (!tosa.shape<3>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept slice_shape_accept_2 {
            input: r#"func.func @test_slice_shape() -> !tosa.shape<4> {
  %a = tosa.const_shape {values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %b = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %c = "tosa.const"() {values = dense<4> : tensor<1xi32>} : () -> tensor<1xi32>
  %d = tosa.slice_shape %a, %b, %c : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<4>
  return %d : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_slice_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>} : () -> !tosa.shape<6>
    %1 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = "tosa.const"() <{values = dense<4> : tensor<1xi32>}> : () -> tensor<1xi32>
    %3 = tosa.slice_shape %0, %1, %2 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<4>
    return %3 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_slice_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[1, 2, 3, 4, 5, 6]> : tensor<6xindex>}> : () -> !tosa.shape<6>
    %1 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %2 = "tosa.const"() <{values = dense<4> : tensor<1xi32>}> : () -> tensor<1xi32>
    %3 = "tosa.slice_shape"(%0, %1, %2) : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<4>
    "func.return"(%3) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify slice_shape_reject_verify_3 {
            input: r#"func.func @test_slice_out_of_range() -> !tosa.shape<3> {
  %0 = tosa.const_shape {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %1 = "tosa.const"() {values = dense<5> : tensor<1xi32>} : () -> tensor<1xi32>
  %2 = "tosa.const"() {values = dense<3> : tensor<1xi32>} : () -> tensor<1xi32>
  %3 = tosa.slice_shape %0, %1, %2 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
  return %3 : !tosa.shape<3>
}
"#,
            error: r#"'tosa.slice_shape' op expected start + size to be less than or equal to input shape rank (6), got 8"#,
        }
        reject_verify slice_shape_reject_verify_4 {
            input: r#"func.func @test_slice_shape_negative_start() -> !tosa.shape<3> {
  %0 = tosa.const_shape {values = dense<[4, 5, 6, 7, 8, 9]> : tensor<6xindex>} : () -> !tosa.shape<6>
  %1 = "tosa.const"() {values = dense<-1> : tensor<1xi32>} : () -> tensor<1xi32>
  %2 = "tosa.const"() {values = dense<3> : tensor<1xi32>} : () -> tensor<1xi32>
  %3 = tosa.slice_shape %0, %1, %2 : (!tosa.shape<6>, tensor<1xi32>, tensor<1xi32>) -> !tosa.shape<3>
  return %3 : !tosa.shape<3>
}
"#,
            error: r#"'tosa.slice_shape' op expected non-negative start index, got -1"#,
        }
    }
}
