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
#[mlir::op("nvvm.mma.sync", results(res), traits(AttrSizedOperandSegments), ods("b1Op" = C::DialectCases("nvvm.mma_b1op", Pick::OneOf(&["none", "xor_popc", "and_popc"])), "intOverflowBehavior" = C::DialectCases("nvvm.mma_int_overflow", Pick::OneOf(&["satfinite", "wrapped"])), "layoutA" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "layoutB" = C::DialectCases("nvvm.mma_layout", Pick::OneOf(&["row", "col"])), "multiplicandAPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "multiplicandBPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"]))), types("res" = Tp::Dialect("llvm.struct")))]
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
        reject_verify mma_sync_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<struct<(f64, f64)> (f64, f64, f64, f64)>, linkage = #llvm.linkage<external>, sym_name = "nvvm_mma_m8n8k4_f64_f64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: f64, %arg1: f64, %arg2: f64, %arg3: f64):
    %0 = "nvvm.mma.sync"(%arg0, %arg1, %arg2, %arg3) <{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>, multiplicandBPtxType = #nvvm.mma_type<f64>, operandSegmentSizes = array<i32: 1, 1, 2>, shape = #nvvm.shape<m = 8, n = 8, k = 4>}> : (f64, f64, f64, f64) -> !llvm.struct<(f64, f64)>
    "llvm.return"(%0) : (!llvm.struct<(f64, f64)>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"bad_optional_access was thrown in -fno-exceptions modePLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000102c29d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x0000000102c273f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000102c2a850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  libsystem_pthread.dylib  0x000000018975f8d8 pthread_kill + 296
5  libsystem_c.dylib        0x0000000189665978 abort + 148
6  libc++.1.dylib           0x00000001896955dc std::__1::__libcpp_verbose_abort(char const*, ...) + 92
7  mlir-opt                 0x0000000102c74ecc bool std::__1::__lexicographical_compare[abi:nqn210106]<unsigned long long const, std::__1::__identity, std::__1::__identity, std::__1::__less<void, void>, 0>(unsigned long long const*, unsigned long long const*, unsigned long long const*, unsigned long long const*, std::__1::__less<void, void>&, std::__1::__identity&, std::__1::__identity&) + 0
8  mlir-opt                 0x0000000105a514a0 mlir::NVVM::MmaOp::verify() + 9380
9  mlir-opt                 0x0000000105d5a380 mlir::RegisteredOperationName::Model<mlir::NVVM::MmaOp>::verifyInvariants(mlir::Operation*) + 108
10 mlir-opt                 0x000000010777f9c4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 2864
11 mlir-opt                 0x000000010777fbb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
12 mlir-opt                 0x000000010777fbb4 (anonymous namespace)::OperationVerifier::verifyOpAndDominance(mlir::Operation&) + 3360
13 mlir-opt                 0x000000010777ee80 mlir::verify(mlir::Operation*, bool) + 68
14 mlir-opt                 0x0000000107692518 mlir::parseAsmSourceFile(llvm::SourceMgr const&, mlir::Block*, mlir::ParserConfig const&, mlir::AsmParserState*, mlir::AsmParserCodeCompleteContext*) + 3116
15 mlir-opt                 0x0000000107666ef0 mlir::parseSourceFile(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::Block*, mlir::ParserConfig const&, mlir::LocationAttr*) + 272
16 mlir-opt                 0x0000000102c882e8 mlir::parseSourceFileForTool(std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::ParserConfig const&, bool) + 100
17 mlir-opt                 0x0000000102c8775c performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 400
18 mlir-opt                 0x0000000102c87538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
19 mlir-opt                 0x000000010778cd44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
20 mlir-opt                 0x0000000102c80ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
21 mlir-opt                 0x0000000102c80fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
22 mlir-opt                 0x0000000102c81234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
23 mlir-opt                 0x0000000102935970 main + 160
24 dyld                     0x00000001893944e4 start + 6992"#,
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
