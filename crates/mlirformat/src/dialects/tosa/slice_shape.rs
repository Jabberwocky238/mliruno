#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use crate::Type;
use alloc::format;

/// `tosa.slice_shape`: Extract slice of a shape.
///
/// Extract a shape of size from input.
#[mlir::op(
    "tosa.slice_shape",
    format = "$input `,` $start `,` $size attr-dict `:` functional-type($input $start $size, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator
    ),
    effects(),
    types(
        "input" = Tp::Dialect("tosa.shape"),
        "start" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "size" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedTensor,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ))
            ]),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::DimsOne,
                Tp::Elem(&Tp::Int(
                    Some(32),
                    Some(Sign::Signless)
                ))
            ])
        ]),
        "output" = Tp::Dialect("tosa.shape")
    ),
    verifier
)]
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

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for SliceShapeOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, out) = (&__inputs, __outputs.first());
            let start = v.ssa().operands(op).get(1).and_then(|x| Rules::const_ints(v, *x)).and_then(|x| x.first().copied());
            let size = v.ssa().operands(op).get(2).and_then(|x| Rules::const_ints(v, *x)).and_then(|x| x.first().copied());
            if let Some(st) = start
                && st < 0
            {
                return Err(format!("expected non-negative start index, got {st}"));
            }
            let Some(sz) = size else { return Ok(()) };
            if sz <= 0 {
                return Err(format!("expected positive size, got {sz}"));
            }
            let rank_of = |t: Option<&Type<'_>>| t.and_then(Rules::shape_rank);
            if let Some(r) = rank_of(out)
                && r as i64 != sz
            {
                return Err(format!("expected output type size to be equal to size attribute, got {r} vs {sz}"));
            }
            if let (Some(st), Some(r)) = (start, rank_of(ins.first()))
                && st + sz > r as i64
            {
                return Err(format!("expected start + size to be less than or equal to input shape rank ({r}), got {}", st + sz));
            }
            Ok(())
        })
    }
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

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for SliceShapeOp<'a> {}
