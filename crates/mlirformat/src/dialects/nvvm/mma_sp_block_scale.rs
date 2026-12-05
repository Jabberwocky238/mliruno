#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.sp.block_scale`: cooperative sparse matrix-multiply and accumulate with block scaling
///
/// The `nvvm.mma.sp.block_scale` operation collectively performs the operation
/// `D = matmul(A_sparse * SF_A, B * SF_B) + C` using all threads in a warp.
///
/// A is a sparse matrix, and B, C and D are dense matrices.
/// SF_A and SF_B are scaling factors.
/// Dimensions of SF_A and SF_B are based on scale vector sizes (x1, x2, x4),
/// and the data type must be either ue8m0 or ue4m3.
///
/// This operation is similar to `nvvm.mma.block_scale` but with structured sparsity
/// in the A operand. The sparsity follows the 2:4 structured sparse pattern
/// where 2 out of every 4 elements are non-zero.
///
/// All the threads in the warp must execute the same `mma.sp.block_scale` operation.
///
/// The `sparseMetadata` operand provides the sparsity indices that indicate
/// which elements in the A operand are non-zero. The `sparsitySelector`
/// controls how the indices are distributed among threads in the warp and
/// should typically be 0 or 1.
///
/// This operation follows the same design pattern as `nvvm.mma.sp.sync`, with additional
/// scaling operands for both A and B matrices. Note that sparse block scale operations
/// always use ordered metadata (sm_90+).
///
/// Example:
/// ```mlir
/// %d = nvvm.mma.sp.block_scale A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                              sparseMetadata[%meta] selector[%sel]
///                              scaleA[%scaleAData, %byteIdA, %threadIdA]
///                              scaleB[%scaleBData, %byteIdB, %threadIdB]
///                              {shape = #nvvm.shape<m = 16, n = 8, k = 128>,
///                               multiplicandAPtxType = #nvvm.mma_type<e2m1>,
///                               multiplicandBPtxType = #nvvm.mma_type<e2m1>,
///                               scaleVecSize = #nvvm.scale_vec_size<x2>,
///                               blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
///                               kind = #nvvm.block_scale_kind<mxf4>}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "nvvm.mma.sp.block_scale",
    custom,
    verifier,
    results(res),
    traits(AttrSizedOperandSegments),
    ods(
        "multiplicandAPtxType" = C::DialectCases(
            "nvvm.mma_type",
            Pick::OneOf(&[
                "f16",
                "f32",
                "tf32",
                "bf16",
                "s8",
                "u8",
                "s32",
                "s4",
                "u4",
                "b1",
                "f64",
                "e4m3",
                "e5m2",
                "e3m2",
                "e2m3",
                "e2m1"
            ])
        ),
        "multiplicandBPtxType" = C::DialectCases(
            "nvvm.mma_type",
            Pick::OneOf(&[
                "f16",
                "f32",
                "tf32",
                "bf16",
                "s8",
                "u8",
                "s32",
                "s4",
                "u4",
                "b1",
                "f64",
                "e4m3",
                "e5m2",
                "e3m2",
                "e2m3",
                "e2m1"
            ])
        ),
        "scaleVecSize" = C::DialectCases(
            "nvvm.scale_vec_size",
            Pick::OneOf(&[
                "x1",
                "x2",
                "x4"
            ])
        ),
        "blockScaleFormat" = C::DialectCases(
            "nvvm.block_scale_format",
            Pick::OneOf(&[
                "ue8m0",
                "ue4m3"
            ])
        ),
        "kind" = C::DialectCases(
            "nvvm.block_scale_kind",
            Pick::OneOf(&[
                "mxf8f6f4",
                "mxf4",
                "mxf4nvf4"
            ])
        ),
        "orderedMetadata" = C::Unit
    ),
    types(
        "sparseMetadata" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "sparsitySelector" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "scaleAData" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "byteIdA" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "threadIdA" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "scaleBData" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "byteIdB" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "threadIdB" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "res" = Tp::Dialect("llvm.struct")
    )
)]
pub struct MmaSpBlockScaleOp<'a> {
    #[slot(operand_a_ty, name = "operandA")]
    pub operand_a: Vec<ValueId>,
    #[slot(operand_b_ty, name = "operandB")]
    pub operand_b: Vec<ValueId>,
    #[slot(operand_c_ty, name = "operandC")]
    pub operand_c: Vec<ValueId>,
    #[slot(sparse_metadata_ty, name = "sparseMetadata")]
    pub sparse_metadata: ValueId,
    #[slot(sparsity_selector_ty, name = "sparsitySelector")]
    pub sparsity_selector: ValueId,
    #[slot(scale_a_data_ty, name = "scaleAData")]
    pub scale_a_data: ValueId,
    #[slot(byte_id_a_ty, name = "byteIdA")]
    pub byte_id_a: ValueId,
    #[slot(thread_id_a_ty, name = "threadIdA")]
    pub thread_id_a: ValueId,
    #[slot(scale_b_data_ty, name = "scaleBData")]
    pub scale_b_data: ValueId,
    #[slot(byte_id_b_ty, name = "byteIdB")]
    pub byte_id_b: ValueId,
    #[slot(thread_id_b_ty, name = "threadIdB")]
    pub thread_id_b: ValueId,
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "multiplicandAPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "multiplicandBPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "scaleVecSize", dialect = "nvvm.scale_vec_size")]
    pub scale_vec_size: Attribute<'a>,
    #[attr(name = "blockScaleFormat", dialect = "nvvm.block_scale_format")]
    pub block_scale_format: Attribute<'a>,
    #[attr(dialect = "nvvm.block_scale_kind")]
    pub kind: Attribute<'a>,
    #[attr(name = "orderedMetadata")]
    pub ordered_metadata: bool,
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub sparse_metadata_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sparsity_selector_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_a_data_ty: Type<'a>,
    #[dtype(is = i16)]
    pub byte_id_a_ty: Type<'a>,
    #[dtype(is = i16)]
    pub thread_id_a_ty: Type<'a>,
    #[dtype(is = i32)]
    pub scale_b_data_ty: Type<'a>,
    #[dtype(is = i16)]
    pub byte_id_b_ty: Type<'a>,
    #[dtype(is = i16)]
    pub thread_id_b_ty: Type<'a>,
    pub res: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for MmaSpBlockScaleOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if crate::Op::prop(self, "orderedMetadata").is_none() {
                return Err("'orderedMetadata' attribute is mandatory".into());
            }
            Ok(())
        })
    }
}

/// `nvvm.mma.sp.block_scale A[..] B[..] C[..] sparseMetadata[%m] selector[%s] scaleA[%d, %b, %t] scaleB[..] {attrs} : (ta, tb, tc) -> r`:
/// the multiplicands' PTX types left out where their operand types tell them
impl<'a> crate::Parse<'a> for MmaSpBlockScaleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operand_a, operand_b, operand_c) = (fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?);
        let (meta, selector) = (fragment(p, "sparseMetadata")?, fragment(p, "selector")?);
        let (&[sparse_metadata], &[sparsity_selector]) = (&meta[..], &selector[..]) else { return p.err("expected one operand in `sparseMetadata` and `selector`") };
        let (i32_ty, i16_ty) = (crate::Type::int(32), crate::Type::int(16));
        let mut scales = alloc::vec::Vec::new();
        for n in ["scaleA", "scaleB"] {
            let f = fragment(p, n)?;
            let [d, b, t] = f[..] else { return p.err(alloc::format!("{} operands present, but expected 3", f.len())) };
            scales.push((d, b, t));
        }
        let [(scale_a_data, byte_id_a, thread_id_a), (scale_b_data, byte_id_b, thread_id_b)] = scales[..] else { return p.err("two scales") };
        let (mut dict, types, res) = tail(p)?;
        for (i, name) in PTX_TYPES.iter().enumerate() {
            if !dict.iter().any(|a| a.name == *name)
                && let Some(t) = types.get(i).and_then(|t| infer(t, false))
            {
                dict.push(crate::op::named(name, mma_type(t)));
            }
        }
        if !dict.iter().any(|a| a.name == "orderedMetadata") {
            dict.push(crate::NamedAttr { name: crate::Str::Borrowed("orderedMetadata"), value: Some(Attribute::Unit) });
        }
        let ty = |i: usize| types.get(i).cloned().unwrap_or_else(|| crate::Type::int(32));
        let (operand_a_ty, operand_b_ty, operand_c_ty) = (alloc::vec![ty(0); operand_a.len()], alloc::vec![ty(1); operand_b.len()], alloc::vec![ty(2); operand_c.len()]);
        let mut op = MmaSpBlockScaleOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = MmaSpBlockScaleOpParts { operand_a, operand_b, operand_c, sparse_metadata, sparsity_selector, sparse_metadata_ty: i32_ty.clone(), sparsity_selector_ty: i32_ty.clone(), scale_a_data, byte_id_a, thread_id_a, scale_b_data, byte_id_b, thread_id_b, operand_a_ty, operand_b_ty, operand_c_ty, scale_a_data_ty: i32_ty.clone(), byte_id_a_ty: i16_ty.clone(), thread_id_a_ty: i16_ty.clone(), scale_b_data_ty: i32_ty, byte_id_b_ty: i16_ty.clone(), thread_id_b_ty: i16_ty, res };
        Ok((op, MmaSpBlockScaleOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MmaSpBlockScaleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MmaSpBlockScaleOp::parts(p.ssa(), op);
        let (Some(ta), Some(tb), Some(tc)) = (parts.operand_a_ty.first(), parts.operand_b_ty.first(), parts.operand_c_ty.first()) else { return p.generic(op) };
        let mut elide = alloc::vec!["operandSegmentSizes"];
        for (t, name) in [ta, tb].into_iter().zip(PTX_TYPES) {
            if infer(t, false).is_some() {
                elide.push(name);
            }
        }
        let attrs = crate::op::visible(p, op, &elide);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        let meta = [parts.sparse_metadata];
        let selector = [parts.sparsity_selector];
        for (name, regs) in ["A", "B", "C", "sparseMetadata", "selector"].iter().zip([&parts.operand_a[..], &parts.operand_b[..], &parts.operand_c[..], &meta[..], &selector[..]]) {
            write!(p, " {name}[")?;
            p.values(regs, ", ")?;
            p.write_char(']')?;
        }
        p.write_str(" scaleA[")?;
        p.values(&[parts.scale_a_data, parts.byte_id_a, parts.thread_id_a], ", ")?;
        p.write_str("] scaleB[")?;
        p.values(&[parts.scale_b_data, parts.byte_id_b, parts.thread_id_b], ", ")?;
        p.write_char(']')?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({ta}, {tb}, {tc}) -> {}", parts.res)
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_sp_block_scale_doc {
            input: r#"func.func @f(%a0: vector<2xf16>, %a1: vector<2xf16>, %b0: vector<2xf16>, %b1: vector<2xf16>, %c0: vector<2xf32>, %c1: vector<2xf32>, %meta: i32, %sel: i32, %scaleAData: i32, %byteIdA: i16, %threadIdA: i16, %scaleBData: i32, %byteIdB: i16, %threadIdB: i16) {
  %d = nvvm.mma.sp.block_scale A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
                               sparseMetadata[%meta] selector[%sel]
                               scaleA[%scaleAData, %byteIdA, %threadIdA]
                               scaleB[%scaleBData, %byteIdB, %threadIdB]
                               {shape = #nvvm.shape<m = 16, n = 8, k = 128>,
                                multiplicandAPtxType = #nvvm.mma_type<e2m1>,
                                multiplicandBPtxType = #nvvm.mma_type<e2m1>,
                                scaleVecSize = #nvvm.scale_vec_size<x2>,
                                blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
                                kind = #nvvm.block_scale_kind<mxf4>}
      : (vector<2xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i16, %arg10: i16, %arg11: i32, %arg12: i16, %arg13: i16) {
    %0 = nvvm.mma.sp.block_scale A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5] sparseMetadata[%arg6] selector[%arg7] scaleA[%arg8, %arg9, %arg10] scaleB[%arg11, %arg12, %arg13] {blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>} : (vector<2xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i16, %arg10: i16, %arg11: i32, %arg12: i16, %arg13: i16):
    %0 = "nvvm.mma.sp.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mma_sp_block_scale_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i16, %arg10: i16, %arg11: i32, %arg12: i16, %arg13: i16):
    %0 = "nvvm.mma.sp.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.block_scale' op unsupported MMATypes attribute for mma.m16n8k128.(mxf4nvf4|mxf4)"#,
        }
        reject_verify mma_sp_block_scale_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i16, %arg10: i16, %arg11: i32, %arg12: i16, %arg13: i16):
    %0 = "nvvm.mma.sp.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1>, orderedMetadata, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.block_scale' op unsupported MMATypes attribute for mma.m16n8k128.(mxf4nvf4|mxf4)"#,
        }
        reject_verify mma_sp_block_scale_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i32, %arg8: i32, %arg9: i16, %arg10: i16, %arg11: i32, %arg12: i16, %arg13: i16):
    %0 = "nvvm.mma.sp.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 128>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i32, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.block_scale' op 'orderedMetadata' attribute is mandatory"#,
        }
    }
}
