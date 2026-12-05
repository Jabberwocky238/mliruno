#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.sync`: cooperative matrix-multiply and accumulate
///
/// The `nvvm.mma.sync` operation collectively performs the operation
/// `D = matmul(A, B) + C` using all threads in a warp.
///
/// All the threads in the warp must execute the same `mma.sync` operation.
///
/// For each possible multiplicand PTX data type, there are one or more possible
/// instruction shapes given as "mMnNkK". The below table describes the posssibilities
/// as well as the types required for the operands. Note that the data type for
/// C (the accumulator) and D (the result) can vary independently when there are
/// multiple possibilities in the "C/D Type" column.
///
/// When an optional attribute cannot be immediately inferred from the types of
/// the operands and the result during parsing or validation, an error will be
/// raised.
///
/// `b1Op` is only relevant when the binary (b1) type is given to
/// `multiplicandDataType`. It specifies how the multiply-and-acumulate is
/// performed and is either `xor_popc` or `and_poc`. The default is `xor_popc`.
///
/// `intOverflowBehavior` is only relevant when the `multiplicandType` attribute
/// is one of `u8, s8, u4, s4`, this attribute describes how overflow is handled
/// in the accumulator. When the attribute is `satfinite`, the accumulator values
/// are clamped in the int32 range on overflow. Alternatively, accumulator
/// behavior `wrapped` can be specified (this is the default), in which case
/// overflow wraps from one end of the range to the other.
///
/// `layoutA` and `layoutB` are required and should generally be set to
/// `#nvvm.mma_layout<row>` and `#nvvm.mma_layout<col>` respectively, but other
/// combinations are possible for certain layouts according to the table below.
///
/// ```text
/// | A/B Type | Shape     | ALayout | BLayout | A Type   | B Type   | C/D Type          |
/// |----------|-----------|---------|---------|----------|----------|-------------------|
/// | f64      | .m8n8k4   | row     | col     | 1x f64   | 1x f64   | 2x f64            |
/// | f16      | .m8n8k4   | row/col | row/col | 2x f16x2 | 2x f16x2 | 4x f16x2 or 8xf32 |
/// |          | .m16n8k8  | row     | col     | 2x f16x2 | 1x f16x2 | 2x f16x2 or 4 f32 |
/// |          | .m16n8k16 | row     | col     | 4x f16x2 | 2x f16x2 | 2x f16x2 or 4 f32 |
/// | bf16     | .m16n8k8  | row     | col     | 2x i32   | 1x i32   | 4x f32            |
/// |          | .m16n8k16 | row     | col     | 4x i32   | 2x i32   | 4x f32            |
/// | tf32     | .m16n8k4  | row     | col     | 2x i32   | 1x i32   | 4x f32            |
/// |          | .m16n8k8  | row     | col     | 4x i32   | 2x i32   | 2x f16x2 or 4 f32 |
/// | u8/s8    | .m8n8k16  | row     | col     | 1x i32   | 1x i32   | 2x i32            |
/// |          | .m16n8k16 | row     | col     | 2x i32   | 1x i32   | 4x i32            |
/// |          | .m16n8k32 | row     | col     | 4x i32   | 2x i32   | 4x i32            |
/// | u4/s4    | .m8n8k32  | row     | col     | 1x i32   | 1x i32   | 2x i32            |
/// |          | m16n8k32  | row     | col     | 2x i32   | 1x i32   | 4x i32            |
/// |          | m16n8k64  | row     | col     | 4x i32   | 2x i32   | 4x i32            |
/// | b1       | m8n8k128  | row     | col     | 1x i32   | 1x i32   | 2x i32            |
/// |          | m16n8k128 | row     | col     | 2x i32   | 1x i32   | 4x i32            |
/// ```
///
///
/// Example:
/// ```mlir
///
/// %128 = nvvm.mma.sync A[%120, %121, %122, %123]
///                      B[%124, %125]
///                      C[%126, %127]
///                      {layoutA = #nvvm.mma_layout<row>,
///                       layoutB = #nvvm.mma_layout<col>,
///                       shape = {k = 16 : i32, m = 16 : i32, n = 8 : i32}}
///     : (vector<2xf16>, vector<2xf16>, vector<2xf16>)
///        -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "nvvm.mma.sync",
    custom,
    results(res),
    traits(AttrSizedOperandSegments),
    ods(
        "b1Op" = C::DialectCases(
            "nvvm.mma_b1op",
            Pick::OneOf(&[
                "none",
                "xor_popc",
                "and_popc"
            ])
        ),
        "intOverflowBehavior" = C::DialectCases(
            "nvvm.mma_int_overflow",
            Pick::OneOf(&[
                "satfinite",
                "wrapped"
            ])
        ),
        "layoutA" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
            ])
        ),
        "layoutB" = C::DialectCases(
            "nvvm.mma_layout",
            Pick::OneOf(&[
                "row",
                "col"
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
        )
    ),
    types("res" = Tp::Dialect("llvm.struct"))
)]
pub struct MmaOp<'a> {
    #[slot(operand_a_ty, name = "operandA")]
    pub operand_a: Vec<ValueId>,
    #[slot(operand_b_ty, name = "operandB")]
    pub operand_b: Vec<ValueId>,
    #[slot(operand_c_ty, name = "operandC")]
    pub operand_c: Vec<ValueId>,
    #[attr(dialect = "nvvm.shape")]
    pub shape: Attribute<'a>,
    #[attr(name = "b1Op", dialect = "nvvm.mma_b1op")]
    pub b1_op: Option<Attribute<'a>>,
    #[attr(name = "intOverflowBehavior", dialect = "nvvm.mma_int_overflow")]
    pub int_overflow_behavior: Option<Attribute<'a>>,
    #[attr(name = "layoutA", dialect = "nvvm.mma_layout")]
    pub layout_a: Attribute<'a>,
    #[attr(name = "layoutB", dialect = "nvvm.mma_layout")]
    pub layout_b: Attribute<'a>,
    #[attr(name = "multiplicandAPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_a_ptx_type: Option<Attribute<'a>>,
    #[attr(name = "multiplicandBPtxType", dialect = "nvvm.mma_type")]
    pub multiplicand_b_ptx_type: Option<Attribute<'a>>,
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

/// `nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0] {attrs} : (ta, tb, tc) -> r`: the multiplicands' PTX
/// types inferred where they are left out
impl<'a> crate::Parse<'a> for MmaOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operand_a, operand_b, operand_c) = (fragment(p, "A")?, fragment(p, "B")?, fragment(p, "C")?);
        let (mut dict, types, res) = tail(p)?;
        // (MLIR's parser infers the multiplicands' types as an accumulator's)
        let inferred = [types.first().and_then(|t| infer(t, true)), types.get(1).and_then(|t| infer(t, true))];
        for (name, ty) in PTX_TYPES.iter().zip(inferred) {
            if dict.iter().any(|a| a.name == *name) {
                continue;
            }
            match ty {
                Some(t) => dict.push(crate::op::named(name, mma_type(t))),
                None => return p.err(alloc::format!("attribute {name} is not provided explicitly and cannot be inferred")),
            }
        }
        let ty = |i: usize, n: usize| alloc::vec![types.get(i).cloned().unwrap_or_else(|| crate::Type::int(32)); n];
        let (operand_a_ty, operand_b_ty, operand_c_ty) = (ty(0, operand_a.len()), ty(1, operand_b.len()), ty(2, operand_c.len()));
        let mut op = MmaOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = MmaOpParts { operand_a, operand_b, operand_c, operand_a_ty, operand_b_ty, operand_c_ty, res };
        Ok((op, MmaOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MmaOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MmaOp::parts(p.ssa(), op);
        let (Some(ta), Some(tb), Some(tc)) = (parts.operand_a_ty.first(), parts.operand_b_ty.first(), parts.operand_c_ty.first()) else { return p.generic(op) };
        let mut elide = alloc::vec!["operandSegmentSizes"];
        for name in PTX_TYPES {
            if infer(ta, false).is_some() {
                elide.push(name);
            }
        }
        let attrs = crate::op::visible(p, op, &elide);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        for (name, regs) in ["A", "B", "C"].iter().zip([&parts.operand_a, &parts.operand_b, &parts.operand_c]) {
            write!(p, " {name}[")?;
            p.values(regs, ", ")?;
            p.write_str("] ")?;
        }
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : ({ta}, {tb}, {tc}) -> {}", parts.res)
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_sync_upstream {
            input: r#"llvm.func @nvvm_mma_m8n8k4_f64_f64(%a0 : f64,
                                   %b0 : f64,
                                   %c0 : f64, %c1 : f64) -> !llvm.struct<(f64, f64)> {
  %0 = nvvm.mma.sync A[%a0] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (f64, f64, f64) -> !llvm.struct<(f64, f64)>
  llvm.return %0 : !llvm.struct<(f64, f64)>
}
"#,
            custom: r#"module {
  llvm.func @nvvm_mma_m8n8k4_f64_f64(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64) -> !llvm.struct<(f64, f64)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (f64, f64, f64) -> !llvm.struct<(f64, f64)>
    llvm.return %0 : !llvm.struct<(f64, f64)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, multiplicandBPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sync_cover_0 {
            input: r#"func.func @nvvm_mma_m8n8k16_s8_s8(%a0 : i32, %b0 : i32,
                             %c0 : i32, %c1 : i32) -> !llvm.struct<(i32, i32)> {
  %0 = nvvm.mma.sync A[%a0] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>,
     intOverflowBehavior=#nvvm.mma_int_overflow<wrapped>,
     shape = #nvvm.shape<m = 8, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
  llvm.return %0 : !llvm.struct<(i32, i32)>
}
"#,
            custom: r#"module {
  func.func @nvvm_mma_m8n8k16_s8_s8(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> !llvm.struct<(i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, shape = #nvvm.shape<m = 8, n = 8, k = 16>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>, sym_name = "nvvm_mma_m8n8k16_s8_s8"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{intOverflowBehavior = #nvvm.mma_int_overflow<wrapped>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<s8>, multiplicandBPtxType = #nvvm.mma_type<s8>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 16>}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%0) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sync_cover_1 {
            input: r#"func.func @nvvm_mma_m8n8k128_b1_b1(%a0 : i32,
                              %b0 : i32,
                              %c0 : i32, %c1 : i32) -> !llvm.struct<(i32, i32)> {
  %0 = nvvm.mma.sync A[%a0] B[%b0] C[%c0, %c1]
    {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
     multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>,
     b1Op = #nvvm.mma_b1op<xor_popc>, shape = #nvvm.shape<m = 8, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32,i32)>
  llvm.return %0 : !llvm.struct<(i32,i32)>
}
"#,
            custom: r#"module {
  func.func @nvvm_mma_m8n8k128_b1_b1(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) -> !llvm.struct<(i32, i32)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, shape = #nvvm.shape<m = 8, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.struct<(i32, i32)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>, sym_name = "nvvm_mma_m8n8k128_b1_b1"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{b1Op = #nvvm.mma_b1op<xor_popc>, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 128>}> : (i32, i32, i32, i32) -> !llvm.struct<(i32, i32)>
    "llvm.return"(%0) : (!llvm.struct<(i32, i32)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_sync_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @nvvm_mma_m8n8k4_f64_f64(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64) -> !llvm.struct<(f64, f64)> {
    %0 = nvvm.mma.sync A[%arg0]  B[%arg1]  C[%arg2, %arg3]  {layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (f64, f64, f64) -> !llvm.struct<(f64, f64)>
    llvm.return %0 : !llvm.struct<(f64, f64)>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mma_sync_cover_4 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg1, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, multiplicandBPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 0, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sync' op Could not match types for the A operands; expected one of 1xf64 but got "#,
        }
        reject_verify mma_sync_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, multiplicandBPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 0, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sync' op Could not match types for the B operands; expected one of 1xf64 but got "#,
        }
        reject_verify mma_sync_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg1) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandAPtxType = #nvvm.mma_type<f64>, multiplicandBPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 1, 0>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.sync' op Could not match types for the C operands; expected one of 2xf64 but got "#,
        }
    }
}
