#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.sp.sync`: cooperative sparse matrix-multiply and accumulate
///
/// The `nvvm.mma.sp.sync` operation collectively performs the sparse operation
/// `D = matmul(A_sparse, B) + C` using all threads in a warp.
///
/// This operation is similar to `nvvm.mma.sync` but with structured sparsity
/// in the A operand. The sparsity follows the 2:4 structured sparse pattern
/// where 2 out of every 4 elements are non-zero.
///
/// All the threads in the warp must execute the same `mma.sp.sync` operation.
///
/// The `sparseMetadata` operand provides the sparsity indices that indicate
/// which elements in the A operand are non-zero. The `sparsitySelector`
/// controls how the indices are distributed among threads in the warp and
/// should typically be 0 or 1.
///
/// The optional `orderedMetadata` attribute specifies the metadata ordering:
/// - Absence (default): Uses standard sparse metadata ordering
/// - Presence: Uses ordered metadata (PTX ISA 8.5+, sm_90+)
///
/// The optional `kind` attribute specifies mixed-precision modes for FP8 operations:
/// - `f8f6f4`: Enables e3m2, e2m3, e2m1 FP8 types and f16 accumulator (PTX ISA 8.7+, sm_90+)
/// - Only valid with ordered metadata and m16n8k64 shape
///
/// The shapes, layouts, and data types follow the same constraints as the
/// regular `nvvm.mma.sync` operation, but the A operand contains only the
/// non-zero elements in compressed format.
///
/// Example:
/// ```mlir
/// %d = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                       sparseMetadata[%meta] selector[%sel]
///                       {shape = {k = 32 : i32, m = 16 : i32, n = 8 : i32}}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
///
/// // With ordered metadata:
/// %d = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                       sparseMetadata[%meta] selector[%sel]
///                       {orderedMetadata, shape = {k = 32 : i32, m = 16 : i32, n = 8 : i32}}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "nvvm.mma.sp.sync",
    custom,
    results(res),
    traits(AttrSizedOperandSegments),
    ods(
        "intOverflowBehavior" = C::DialectCases(
            "nvvm.mma_int_overflow",
            Pick::OneOf(&[
                "satfinite",
                "wrapped"
            ])
        ),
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
        "orderedMetadata" = C::Unit,
        "kind" = C::DialectCases(
            "nvvm.mma_kind",
            Pick::OneOf(&["f8f6f4"])
        )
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
        "res" = Tp::Dialect("llvm.struct")
    )
)]
pub struct MmaSpOp<'a> {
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
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "intOverflowBehavior", dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'a>>,
    #[attr(name = "multiplicandAPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "multiplicandBPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "orderedMetadata")]
    pub ordered_metadata: bool,
    #[attr(dialect = "nvvm.mma_kind")]
    pub kind: Option<Attribute<'a>>,
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
    #[dtype(is = i32)]
    pub sparse_metadata_ty: Type<'a>,
    #[dtype(is = i32)]
    pub sparsity_selector_ty: Type<'a>,
    pub res: Type<'a>,
}

/// `nvvm.mma.sp.sync A[..] B[..] C[..] sparseMetadata[%m] selector[%s] {attrs} : (ta, tb, tc) -> r`
impl<'a> crate::Parse<'a> for MmaSpOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operand_a, operand_b, operand_c) = (fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?);
        let (meta, selector) = (fragment(p, "sparseMetadata")?, fragment(p, "selector")?);
        let (&[sparse_metadata], &[sparsity_selector]) = (&meta[..], &selector[..]) else { return p.err("one sparse metadata and one selector") };
        let (mut dict, types, res) = tail(p)?;
        let inferred = [types.first().and_then(|t| infer(t, false)), types.get(1).and_then(|t| infer(t, false))];
        for (name, ty) in PTX_TYPES.iter().zip(inferred) {
            if dict.iter().any(|a| a.name == *name) {
                continue;
            }
            match ty {
                Some(t) => dict.push(crate::op::named(name, mma_type(t))),
                None => return p.err(alloc::format!("attribute {name} is not provided explicitly and cannot be inferred")),
            }
        }
        let ty = |i: usize| types.get(i).cloned().unwrap_or_else(|| crate::Type::int(32));
        let (operand_a_ty, operand_b_ty, operand_c_ty) = (alloc::vec![ty(0); operand_a.len()], alloc::vec![ty(1); operand_b.len()], alloc::vec![ty(2); operand_c.len()]);
        let mut op = MmaSpOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = MmaSpOpParts { operand_a, operand_b, operand_c, sparse_metadata, sparsity_selector, operand_a_ty, operand_b_ty, operand_c_ty, sparse_metadata_ty: crate::Type::int(32), sparsity_selector_ty: crate::Type::int(32), res };
        Ok((op, MmaSpOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MmaSpOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MmaSpOp::parts(p.ssa(), op);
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
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({ta}, {tb}, {tc}) -> {}", parts.res)
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_sp_sync_upstream {
            input: r#"llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(
    %a0: vector<2xf16>, %a1: vector<2xf16>,
    %b0: vector<2xf16>, %b1: vector<2xf16>,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {shape = #nvvm.shape<m = 16, n = 8, k = 16>}
      : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_0 {
            input: r#"llvm.func @nvvm_mma_sp_ordered_m16n8k16_f16_f32(
    %a0: vector<2xf16>, %a1: vector<2xf16>,
    %b0: vector<2xf16>, %b1: vector<2xf16>,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 16>}
      : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_ordered_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_ordered_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_1 {
            input: r#"llvm.func @nvvm_mma_sp_m16n8k32_s8_s32(
    %a0: i32, %a1: i32,
    %b0: i32, %b1: i32,
    %c0: i32, %c1: i32, %c2: i32, %c3: i32,
    %meta: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>,
       multiplicandAPtxType = #nvvm.mma_type<s8>,
       multiplicandBPtxType = #nvvm.mma_type<s8>,
       shape = #nvvm.shape<m = 16, n = 8, k = 32>}
      : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
  llvm.return %res : !llvm.struct<(i32, i32, i32, i32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k32_s8_s32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32) -> !llvm.struct<(i32, i32, i32, i32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    llvm.return %1 : !llvm.struct<(i32, i32, i32, i32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(i32, i32, i32, i32)> (i32, i32, i32, i32, i32, i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k32_s8_s32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 32>}> : (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> !llvm.struct<(i32, i32, i32, i32)>
    "llvm.return"(%1) : (!llvm.struct<(i32, i32, i32, i32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_2 {
            input: r#"llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(
    %a0: i32, %a1: i32, %a2: i32, %a3: i32,
    %b0: i32, %b1: i32, %b2: i32, %b3: i32,
    %c0: f32, %c1: f32, %c2: f32, %c3: f32,
    %meta: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
  %sel = llvm.mlir.constant(0 : i32) : i32
  %res = nvvm.mma.sp.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1, %b2, %b3] C[%c0, %c1, %c2, %c3]
      sparseMetadata[%meta] selector[%sel]
      {kind = #nvvm.mma_kind<f8f6f4>,
       multiplicandAPtxType = #nvvm.mma_type<e4m3>,
       multiplicandBPtxType = #nvvm.mma_type<e4m3>,
       orderedMetadata,
       shape = #nvvm.shape<m = 16, n = 8, k = 64>}
      : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
  llvm.return %res : !llvm.struct<(f32, f32, f32, f32)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_kind_m16n8k64_e4m3_f32(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1, %arg2, %arg3] B[%arg4, %arg5, %arg6, %arg7] C[%arg8, %arg9, %arg10, %arg11] sparseMetadata[%arg12] selector[%0] {kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (i32, i32, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_kind_m16n8k64_e4m3_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: f32, %arg11: f32, %arg12: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %0) <{kind = #nvvm.mma_kind<f8f6f4>, multiplicandAPtxType = #nvvm.mma_type<e4m3>, multiplicandBPtxType = #nvvm.mma_type<e4m3>, operandSegmentSizes = array<i32: 4, 4, 4, 1, 1>, orderedMetadata, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (i32, i32, i32, i32, i32, i32, i32, i32, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sp_sync_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @nvvm_mma_sp_m16n8k16_f16_f32(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32) -> !llvm.struct<(f32, f32, f32, f32)> {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %1 = nvvm.mma.sp.sync A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5, %arg6, %arg7] sparseMetadata[%arg8] selector[%0] {shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32)>
    llvm.return %1 : !llvm.struct<(f32, f32, f32, f32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mma_sp_sync_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 0, 2, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op Could not match types for the A operands; expected one of 2xvector<2xf16> but got "#,
        }
        reject_verify mma_sp_sync_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg4, %arg5, %arg6, %arg7, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 0, 4, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op Could not match types for the B operands; expected one of 2xvector<2xf16> but got "#,
        }
        reject_verify mma_sp_sync_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f32, f32, f32, f32)> (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, i32)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_sp_m16n8k16_f16_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<2xf16>, %arg1: vector<2xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: f32, %arg5: f32, %arg6: f32, %arg7: f32, %arg8: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "nvvm.mma.sp.sync"(%arg0, %arg1, %arg2, %arg3, %arg8, %0) <{multiplicandAPtxType = #nvvm.mma_type<f16>, multiplicandBPtxType = #nvvm.mma_type<f16>, operandSegmentSizes = array<i32: 2, 2, 0, 1, 1>, shape = #nvvm.shape<m = 16, n = 8, k = 16>}> : (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, i32, i32) -> !llvm.struct<(f32, f32, f32, f32)>
    "llvm.return"(%1) : (!llvm.struct<(f32, f32, f32, f32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sp.sync' op ctype does not match dtype"#,
        }
    }
}
