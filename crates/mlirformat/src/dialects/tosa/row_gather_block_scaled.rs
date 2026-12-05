#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Tosa as Rules;
use alloc::string::ToString;
use crate::Type;
use alloc::format;

/// `tosa.row_gather_block_scaled`: Row gather operation for block-scaled and non-block-scaled data.
///
/// Generate a tensor-list which contains a data tensor and an optional scale
/// tensor based on the input indices and row_count. The number of consecutive
/// rows gathered for each index is specified in row_count.
///
/// The variadic `values` operands and results model the flattened
/// `tensor_list_t` form from the TOSA spec:
/// - non-block-scaled: 1 input value tensor and 1 result tensor
/// - block-scaled: data + scale input tensors and data + scale result tensors
///
/// This operation follows the TOSA 1.1 draft specification and may evolve as
/// the specification is updated.
///
/// This operation is not pure. Undefined behaviour may occur if the specified
/// indices are out of range.
///
/// Generic form only (directive `operands`).
#[mlir::op(
    "tosa.row_gather_block_scaled",
    custom,
    results(output),
    traits(
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    ods("block_size" = C::DialectCases(
        "tosa.block_size",
        Pick::OneOf(&[
            "BLOCK_SIZE_1",
            "BLOCK_SIZE_32"
        ])
    )),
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
pub struct RowGatherBlockScaledOp<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    #[slot(indices_ty)]
    pub indices: ValueId,
    #[slot(row_count_ty)]
    pub row_count: ValueId,
    #[attr(dialect = "tosa.block_size")]
    pub block_size: Attribute<'a>,
    pub values_ty: Vec<Type<'a>>,
    pub indices_ty: Type<'a>,
    pub row_count_ty: Type<'a>,
    pub output: Vec<Type<'a>>,
}

/// `tosa.row_gather_block_scaled %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for RowGatherBlockScaledOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() < 2 {
            return p.err("too few operands");
        }
        let nvar = operands.len() - 2;
        let values = operands[0..0 + nvar].to_vec();
        let values_ty = types[0..0 + nvar].to_vec();
        let indices = operands[0 + nvar];
        let indices_ty = types[0 + nvar].clone();
        let row_count = operands[0 + nvar + 1];
        let row_count_ty = types[0 + nvar + 1].clone();
        let output = results;
        let mut op = RowGatherBlockScaledOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, RowGatherBlockScaledOp::state(RowGatherBlockScaledOpParts { values, indices, row_count, values_ty, indices_ty, row_count_ty, output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for RowGatherBlockScaledOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = RowGatherBlockScaledOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = [&parts.values[..], core::slice::from_ref(&parts.indices), core::slice::from_ref(&parts.row_count)].concat();
        let types: Vec<Type<'a>> = [&parts.values_ty[..], core::slice::from_ref(&parts.indices_ty), core::slice::from_ref(&parts.row_count_ty)].concat();
        let results: Vec<Type<'a>> = [&parts.output[..]].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

impl<'a> crate::VerifyOp<'a> for RowGatherBlockScaledOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            if !typed {
                        return Ok(());
                    }
                    fn elem<'t>(t: Option<&'t Type<'t>>) -> Option<&'t Type<'t>> {
                        match t {
                            Some(Type::Shaped(s)) => Some(&*s.elem),
                            _ => None,
                        }
                    }
            if let Some(n) = Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>()).and_then(|g| g.first().copied())
                && !matches!(n, 1 | 2)
            {
                return Err(format!("expects values tensor list length to be 1 or 2, got {n}"));
            }
            Ok(())
        })?;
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
        accept row_gather_block_scaled_accept_0 {
            input: r#"func.func @test_row_gather_block_scaled(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather_block_scaled %arg0, %arg1, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> (tensor<13x52x3xf32>)
  return %0 : tensor<13x52x3xf32>
}
"#,
            custom: r#"module {
  func.func @test_row_gather_block_scaled(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xf32> {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather_block_scaled %arg0, %arg1, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xf32>
    return %1 : tensor<13x52x3xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x52x3xf32>, sym_name = "test_row_gather_block_scaled"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather_block_scaled"(%arg0, %arg1, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xf32>
    "func.return"(%1) : (tensor<13x52x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept row_gather_block_scaled_accept_1 {
            input: r#"func.func @test_row_gather_block_scaled_i8_i32_indices(%arg0: tensor<13x21x3xi8>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xi8> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather_block_scaled %arg0, %arg1, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> (tensor<13x52x3xi8>)
  return %0 : tensor<13x52x3xi8>
}
"#,
            custom: r#"module {
  func.func @test_row_gather_block_scaled_i8_i32_indices(%arg0: tensor<13x21x3xi8>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xi8> {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather_block_scaled %arg0, %arg1, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xi8>
    return %1 : tensor<13x52x3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xi8>, tensor<13x26xi32>) -> tensor<13x52x3xi8>, sym_name = "test_row_gather_block_scaled_i8_i32_indices"}> ({
  ^bb0(%arg0: tensor<13x21x3xi8>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather_block_scaled"(%arg0, %arg1, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x21x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xi8>
    "func.return"(%1) : (tensor<13x52x3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept row_gather_block_scaled_accept_2 {
            input: r#"func.func @test_row_gather_block_scaled_i8_i32(%input: tensor<13x27x3xi8>, %indices: tensor<13x26xi32>) -> tensor<13x52x3xi8> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %gather = tosa.row_gather_block_scaled %input, %indices, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x27x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> (tensor<13x52x3xi8>)
  return %gather : tensor<13x52x3xi8>
}
"#,
            custom: r#"module {
  func.func @test_row_gather_block_scaled_i8_i32(%arg0: tensor<13x27x3xi8>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xi8> {
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = tosa.row_gather_block_scaled %arg0, %arg1, %0 {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x27x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xi8>
    return %1 : tensor<13x52x3xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x27x3xi8>, tensor<13x26xi32>) -> tensor<13x52x3xi8>, sym_name = "test_row_gather_block_scaled_i8_i32"}> ({
  ^bb0(%arg0: tensor<13x27x3xi8>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather_block_scaled"(%arg0, %arg1, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x27x3xi8>, tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xi8>
    "func.return"(%1) : (tensor<13x52x3xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify row_gather_block_scaled_reject_verify_3 {
            input: r#"func.func @test_row_gather_block_scaled_output_rows_mismatch(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x53x3xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather_block_scaled %arg0, %arg1, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_1>} : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> (tensor<13x53x3xf32>)
  return %0 : tensor<13x53x3xf32>
}
"#,
            error: r#"'tosa.row_gather_block_scaled' op requires output[0] dimension 1 to have size 52, got 53"#,
        }
        reject_verify row_gather_block_scaled_reject_verify_4 {
            input: r#"func.func @test_row_gather_block_scaled_block_size_one_required(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>) -> tensor<13x52x3xf32> {
  %row_count = "tosa.const"() {values = dense<2> : tensor<1xi32>} : () -> tensor<1xi32>
  %0 = tosa.row_gather_block_scaled %arg0, %arg1, %row_count {block_size = #tosa.block_size<BLOCK_SIZE_32>} : (tensor<13x21x3xf32>, tensor<13x26xi32>, tensor<1xi32>) -> (tensor<13x52x3xf32>)
  return %0 : tensor<13x52x3xf32>
}
"#,
            error: r#"'tosa.row_gather_block_scaled' op requires block_size to be BLOCK_SIZE_1 when values tensor list length is 1"#,
        }
        reject_verify row_gather_block_scaled_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<13x21x3xf32>, tensor<13x26xi32>) -> tensor<13x52x3xf32>, sym_name = "test_row_gather_block_scaled"}> ({
  ^bb0(%arg0: tensor<13x21x3xf32>, %arg1: tensor<13x26xi32>):
    %0 = "tosa.const"() <{values = dense<2> : tensor<1xi32>}> : () -> tensor<1xi32>
    %1 = "tosa.row_gather_block_scaled"(%arg1, %0) <{block_size = #tosa.block_size<BLOCK_SIZE_1>}> : (tensor<13x26xi32>, tensor<1xi32>) -> tensor<13x52x3xf32>
    "func.return"(%1) : (tensor<13x52x3xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'tosa.row_gather_block_scaled' op expects values tensor list length to be 1 or 2, got 0"#,
        }
    }
}

