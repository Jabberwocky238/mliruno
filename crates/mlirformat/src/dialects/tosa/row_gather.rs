#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use alloc::string::ToString;
use alloc::format;

/// `tosa.row_gather`: Row gather operation.
///
/// Generate a tensor based on the input indices and row_count. The number of
/// consecutive rows gathered for each index is specified in row_count. N is
/// the number of batches, W is the number of indices in each batch, K is
/// the range of each index, and C is the number of data channels for each
/// index. The values tensor has shape [N, K, C] and the output tensor has shape
/// [N, W * row_count, C].
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
#[mlir::op(
    "tosa.row_gather",
    format = "$values `,` $indices `,` $row_count attr-dict `:` functional-type($values $indices $row_count, $output)",
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "values" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ]),
        "indices" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    2
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(32),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(64),
                        Some(Sign::Signless)
                    )
                ]))
            ])
        ]),
        "row_count" = Tp::Or(&[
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
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    3
                )
            ])
        ])
    ),
    verifier
)]
pub struct RowGatherOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    pub values_ty: Type<'a>,
    pub indices_ty: Type<'a>,
    pub row_count_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for RowGatherOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, out) = (&__inputs, __outputs.first());
            let dims = |i: usize| ins.get(i).and_then(Rules::dims);
            // values (one or two for the block-scaled), indices, row_count
            let k = if v.ssa().name(op) == "tosa.row_gather" { 1 } else { v.ssa().spec(op).operands.iter().position(|g| g.name == "values").map(|k| v.ssa().operand_group(op, k).len()).unwrap_or(1) };
            let bs = crate::Op::prop(self, "block_size").as_ref().map(|a| a.to_string()).and_then(|t| t.rsplit("BLOCK_SIZE_").next().and_then(|n| n.trim_end_matches('>').trim().parse::<i64>().ok())).unwrap_or(1);
            if v.ssa().name(op) == "tosa.row_gather_block_scaled" {
                if k == 1 && bs != 1 {
                    return Err("requires block_size to be BLOCK_SIZE_1 when values tensor list length is 1".into());
                }
                if k == 2 && bs == 1 {
                    return Err("requires block_size to not be BLOCK_SIZE_1 when values tensor list length is 2".into());
                }
            }
            let rows = v.ssa().operands(op).get(k + 1).and_then(|x| Rules::const_ints(v, *x)).and_then(|x| x.first().copied());
            if let Some(r) = rows
                && r <= 0
            {
                return Err(format!("requires row_count to be > 0, got {r}"));
            }
            let (mut n, mut c, mut w) = (None, None, None);
            if let Some(d) = dims(0).filter(|d| d.len() == 3) {
                (n, c) = (d[0], d[2]);
            }
            let out = if v.ssa().name(op) == "tosa.row_gather" { "output" } else { "output[0]" };
            if let Some(d) = dims(k).filter(|d| d.len() >= 2) {
                Rules::unify(&mut n, d[0]).map_err(|got| format!("expected batch of indices to match size {}, got {got}", n.unwrap_or(0)))?;
                w = d[1];
            }
            if let Some(o) = __outputs.first().and_then(Rules::dims).filter(|d| d.len() == 3) {
                Rules::unify(&mut n, o[0]).map_err(|got| format!("expected batch of {out} to match size {}, got {got}", n.unwrap_or(0)))?;
                Rules::unify(&mut c, o[2]).map_err(|got| format!("expected channels of {out} to match size {}, got {got}", c.unwrap_or(0)))?;
                if let (Some(r), Some(w), Some(got)) = (rows, w, o[1])
                    && r > 0
                    && got != w * r
                {
                    return Err(if v.ssa().name(op) == "tosa.row_gather" {
                        format!("requires output dimension to be equal to indices[1]*row_count ({}), got {got}", w * r)
                    } else {
                        format!("requires output[0] dimension 1 to have size {}, got {got}", w * r)
                    });
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept row_gather_accept_0 {
            input: r#"func.func @test_row_gather_non_const_row_count(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %row_count: tensor<1xi32>) -> tensor<13x?x3xf32> {
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
  return %0 : tensor<13x?x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_row_gather_non_const_row_count(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %arg2: tensor<1xi32>) -> tensor<13x?x3xf32> {
    %0 = tosa.row_gather %arg0, %arg1, %arg2 : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
    return %0 : tensor<13x?x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>, sym_name = "test_row_gather_non_const_row_count"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %arg2: tensor<1xi32>):
    %0 = "tosa.row_gather"(%arg0, %arg1, %arg2) : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
    "func.return"(%0) : (tensor<13x?x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept row_gather_accept_1 {
            input: r#"func.func @row_gather_non_const_row_count_no_fold(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %row_count: tensor<1xi32>) -> tensor<13x?x3xf32> {
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
  return %0 : tensor<13x?x3xf32>
}
"#,
            custom: r#"module {
  func.func @row_gather_non_const_row_count_no_fold(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %arg2: tensor<1xi32>) -> tensor<13x?x3xf32> {
    %0 = tosa.row_gather %arg0, %arg1, %arg2 : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
    return %0 : tensor<13x?x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>, sym_name = "row_gather_non_const_row_count_no_fold"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>, %arg2: tensor<1xi32>):
    %0 = "tosa.row_gather"(%arg0, %arg1, %arg2) : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x?x3xf32>
    "func.return"(%0) : (tensor<13x?x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept row_gather_accept_2 {
            input: r#"func.func @test_row_gather_fully_unranked(%arg0: tensor<*xf32>, %arg1: tensor<*xi32>) -> tensor<*xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<*xf32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xf32>
  return %0 : tensor<*xf32>
}
"#,
            custom: r#"module {
  func.func @test_row_gather_fully_unranked(%arg0: tensor<*xf32>, %arg1: tensor<*xi32>) -> tensor<*xf32> {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather %arg0, %arg1, %0 : (tensor<*xf32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xf32>
    return %1 : tensor<*xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<*xf32>, tensor<*xi32>) -> tensor<*xf32>, sym_name = "test_row_gather_fully_unranked"}> ({
  ^bb0(%arg0: tensor<*xf32>, %arg1: tensor<*xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather"(%arg0, %arg1, %0) : (tensor<*xf32>, tensor<*xi32>, tensor<1xi32>) -> tensor<*xf32>
    "func.return"(%1) : (tensor<*xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify row_gather_reject_verify_3 {
            input: r#"func.func @test_row_gather_invalid_out_N(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<12x52x3xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<12x52x3xf32>
  return %0 : tensor<12x52x3xf32>
}
"#,
            error: r#"'tosa.row_gather' op expected batch of output to match size 13, got 12"#,
        }
        reject_verify row_gather_reject_verify_4 {
            input: r#"func.func @test_row_gather_invalid_out_W(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x53x3xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather %arg0, %arg1, %row_count : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x53x3xf32>
  return %0 : tensor<13x53x3xf32>
}
"#,
            error: r#"'tosa.row_gather' op requires output dimension to be equal to indices[1]*row_count (52), got 53"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for RowGatherOp<'a> {}
