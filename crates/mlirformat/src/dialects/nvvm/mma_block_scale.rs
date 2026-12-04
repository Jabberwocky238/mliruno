#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mma.block_scale`: cooperative matrix-multiply and accumulate with block scaling
///
/// The `nvvm.mma.block_scale` operation collectively performs the operation
/// `D = matmul(A * SF_A, B * SF_B) + C` using all threads in a warp.
///
/// A, B, C and D are dense matrices and SF_A and SF_B are scaling factors.
/// Dimensions of SF_A and SF_B are based on scale vector sizes (x1, x2, x4),
/// and the data type must be either ue8m0 or ue4m3.
///
/// All the threads in the warp must execute the same `mma.block_scale` operation.
///
/// This operation follows the same design pattern as `nvvm.mma.sync`, with additional
/// scaling operands for both A and B matrices.
///
/// Example:
/// ```mlir
/// %d = nvvm.mma.block_scale A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
///                           scaleA[%scaleAData, %byteIdA, %threadIdA]
///                           scaleB[%scaleBData, %byteIdB, %threadIdB]
///                           {shape = #nvvm.shape<m = 16, n = 8, k = 64>,
///                            multiplicandAPtxType = #nvvm.mma_type<e2m1>,
///                            multiplicandBPtxType = #nvvm.mma_type<e2m1>,
///                            scaleVecSize = #nvvm.scale_vec_size<x2>,
///                            blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
///                            kind = #nvvm.block_scale_kind<mxf4nvf4>}
///     : (vector<4xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("nvvm.mma.block_scale", results(res), traits(AttrSizedOperandSegments), ods("multiplicandAPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "multiplicandBPtxType" = C::DialectCases("nvvm.mma_type", Pick::OneOf(&["f16", "f32", "tf32", "bf16", "s8", "u8", "s32", "s4", "u4", "b1", "f64", "e4m3", "e5m2", "e3m2", "e2m3", "e2m1"])), "scaleVecSize" = C::DialectCases("nvvm.scale_vec_size", Pick::OneOf(&["x1", "x2", "x4"])), "blockScaleFormat" = C::DialectCases("nvvm.block_scale_format", Pick::OneOf(&["ue8m0", "ue4m3"])), "kind" = C::DialectCases("nvvm.block_scale_kind", Pick::OneOf(&["mxf8f6f4", "mxf4", "mxf4nvf4"]))), types("scaleAData" = Tp::Int(Some(32), Some(Sign::Signless)), "byteIdA" = Tp::Int(Some(16), Some(Sign::Signless)), "threadIdA" = Tp::Int(Some(16), Some(Sign::Signless)), "scaleBData" = Tp::Int(Some(32), Some(Sign::Signless)), "byteIdB" = Tp::Int(Some(16), Some(Sign::Signless)), "threadIdB" = Tp::Int(Some(16), Some(Sign::Signless)), "res" = Tp::Dialect("llvm.struct")))]
pub struct MmaBlockScaleOp<'a> {
    #[slot(operand_a_ty, name = "operandA")]
    pub operand_a: Vec<ValueId>,
    #[slot(operand_b_ty, name = "operandB")]
    pub operand_b: Vec<ValueId>,
    #[slot(operand_c_ty, name = "operandC")]
    pub operand_c: Vec<ValueId>,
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
    pub operand_a_ty: Vec<Type<'a>>,
    pub operand_b_ty: Vec<Type<'a>>,
    pub operand_c_ty: Vec<Type<'a>>,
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

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_block_scale_doc {
            input: r#"func.func @f(%a0: vector<4xf16>, %a1: vector<4xf16>, %b0: vector<2xf16>, %b1: vector<2xf16>, %c0: vector<2xf32>, %c1: vector<2xf32>, %scaleAData: i32, %byteIdA: i16, %threadIdA: i16, %scaleBData: i32, %byteIdB: i16, %threadIdB: i16) {
  %d = nvvm.mma.block_scale A[%a0, %a1] B[%b0, %b1] C[%c0, %c1]
                            scaleA[%scaleAData, %byteIdA, %threadIdA]
                            scaleB[%scaleBData, %byteIdB, %threadIdB]
                            {shape = #nvvm.shape<m = 16, n = 8, k = 64>,
                             multiplicandAPtxType = #nvvm.mma_type<e2m1>,
                             multiplicandBPtxType = #nvvm.mma_type<e2m1>,
                             scaleVecSize = #nvvm.scale_vec_size<x2>,
                             blockScaleFormat = #nvvm.block_scale_format<ue8m0>,
                             kind = #nvvm.block_scale_kind<mxf4nvf4>}
      : (vector<4xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16) {
    %0 = nvvm.mma.block_scale A[%arg0, %arg1] B[%arg2, %arg3] C[%arg4, %arg5] scaleA[%arg6, %arg7, %arg8] scaleB[%arg9, %arg10, %arg11] {blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>} : (vector<4xf16>, vector<2xf16>, vector<2xf32>) -> !llvm.struct<(f32, f32)>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify mma_block_scale_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.block_scale' op unsupported MMATypes attribute for mma.m16n8k64.(mxf4nvf4|mxf4)"#,
        }
        reject_verify mma_block_scale_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 2, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'nvvm.mma.block_scale' op unsupported MMATypes attribute for mma.m16n8k64.(mxf4nvf4|mxf4)"#,
        }
        reject_verify mma_block_scale_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 0, 2, 2, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x000000010061dd74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x000000010061b3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x000000010061e850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x0000000103440e9c mlir::NVVM::MmaOp::inferOperandMMAType(mlir::Type, bool) + 36
5  mlir-opt                 0x000000010344f0f4 mlir::NVVM::MmaBlockScaleOp::print(mlir::OpAsmPrinter&) + 840
6  mlir-opt                 0x000000010374da84 mlir::RegisteredOperationName::Model<mlir::NVVM::MmaBlockScaleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
7  mlir-opt                 0x00000001050b7224 (anonymous namespace)::DummyAliasOperationPrinter::print(mlir::Block*, bool, bool) + 236
8  mlir-opt                 0x00000001050b51dc (anonymous namespace)::DummyAliasOperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 64
9  mlir-opt                 0x0000000105052590 mlir::function_interface_impl::printFunctionOp(mlir::OpAsmPrinter&, mlir::FunctionOpInterface, bool, llvm::StringRef, mlir::StringAttr, mlir::StringAttr) + 884
10 mlir-opt                 0x0000000104905458 mlir::RegisteredOperationName::Model<mlir::func::FuncOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 128
11 mlir-opt                 0x00000001050b7224 (anonymous namespace)::DummyAliasOperationPrinter::print(mlir::Block*, bool, bool) + 236
12 mlir-opt                 0x00000001050b51dc (anonymous namespace)::DummyAliasOperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 64
13 mlir-opt                 0x00000001051022f0 mlir::ModuleOp::print(mlir::OpAsmPrinter&) + 412
14 mlir-opt                 0x00000001051034a0 mlir::RegisteredOperationName::Model<mlir::ModuleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
15 mlir-opt                 0x00000001050b1020 mlir::detail::AsmStateImpl::initializeAliases(mlir::Operation*) + 308
16 mlir-opt                 0x00000001050aff8c mlir::Operation::print(llvm::raw_ostream&, mlir::AsmState&) + 168
17 mlir-opt                 0x000000010067c174 performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 2984
18 mlir-opt                 0x000000010067b538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
19 mlir-opt                 0x0000000105180d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
20 mlir-opt                 0x0000000100674ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
21 mlir-opt                 0x0000000100674fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
22 mlir-opt                 0x0000000100675234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
23 mlir-opt                 0x0000000100329970 main + 160
24 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify mma_block_scale_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg0, %arg1, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 0, 2, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<4xf16>, vector<4xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x0000000102f9dd74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x0000000102f9b3f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x0000000102f9e850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x0000000105dcf0f4 mlir::NVVM::MmaBlockScaleOp::print(mlir::OpAsmPrinter&) + 840
5  mlir-opt                 0x00000001060cda84 mlir::RegisteredOperationName::Model<mlir::NVVM::MmaBlockScaleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
6  mlir-opt                 0x0000000107a37224 (anonymous namespace)::DummyAliasOperationPrinter::print(mlir::Block*, bool, bool) + 236
7  mlir-opt                 0x0000000107a351dc (anonymous namespace)::DummyAliasOperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 64
8  mlir-opt                 0x00000001079d2590 mlir::function_interface_impl::printFunctionOp(mlir::OpAsmPrinter&, mlir::FunctionOpInterface, bool, llvm::StringRef, mlir::StringAttr, mlir::StringAttr) + 884
9  mlir-opt                 0x0000000107285458 mlir::RegisteredOperationName::Model<mlir::func::FuncOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 128
10 mlir-opt                 0x0000000107a37224 (anonymous namespace)::DummyAliasOperationPrinter::print(mlir::Block*, bool, bool) + 236
11 mlir-opt                 0x0000000107a351dc (anonymous namespace)::DummyAliasOperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 64
12 mlir-opt                 0x0000000107a822f0 mlir::ModuleOp::print(mlir::OpAsmPrinter&) + 412
13 mlir-opt                 0x0000000107a834a0 mlir::RegisteredOperationName::Model<mlir::ModuleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
14 mlir-opt                 0x0000000107a31020 mlir::detail::AsmStateImpl::initializeAliases(mlir::Operation*) + 308
15 mlir-opt                 0x0000000107a2ff8c mlir::Operation::print(llvm::raw_ostream&, mlir::AsmState&) + 168
16 mlir-opt                 0x0000000102ffc174 performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 2984
17 mlir-opt                 0x0000000102ffb538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
18 mlir-opt                 0x0000000107b00d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
19 mlir-opt                 0x0000000102ff4ae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
20 mlir-opt                 0x0000000102ff4fc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
21 mlir-opt                 0x0000000102ff5234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
22 mlir-opt                 0x0000000102ca9970 main + 160
23 dyld                     0x00000001893944e4 start + 6992"#,
        }
        reject_verify mma_block_scale_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, vector<2xf32>, vector<2xf32>, i32, i16, i16, i32, i16, i16) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: vector<4xf16>, %arg1: vector<4xf16>, %arg2: vector<2xf16>, %arg3: vector<2xf16>, %arg4: vector<2xf32>, %arg5: vector<2xf32>, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i32, %arg10: i16, %arg11: i16):
    %0 = "nvvm.mma.block_scale"(%arg0, %arg1, %arg2, %arg3, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11) <{blockScaleFormat = #nvvm.block_scale_format<ue8m0>, kind = #nvvm.block_scale_kind<mxf4nvf4>, multiplicandAPtxType = #nvvm.mma_type<e2m1>, multiplicandBPtxType = #nvvm.mma_type<e2m1>, operandSegmentSizes = array<i32: 2, 2, 0, 1, 1, 1, 1, 1, 1>, scaleVecSize = #nvvm.scale_vec_size<x2>, shape = #nvvm.shape<m = 16, n = 8, k = 64>}> : (vector<4xf16>, vector<4xf16>, vector<2xf16>, vector<2xf16>, i32, i16, i16, i32, i16, i16) -> !llvm.struct<(f32, f32)>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"PLEASE submit a bug report to https://github.com/llvm/llvm-project/issues/ and include the crash backtrace and instructions to reproduce the bug.
Stack dump:
0.	Program arguments: /Users/jw238/llvm-project/build-mlir/bin/mlir-opt -
Stack dump without symbol names (ensure you have llvm-symbolizer in your PATH or set the environment var `LLVM_SYMBOLIZER_PATH` to point to it):
0  mlir-opt                 0x00000001048c5d74 llvm::sys::PrintStackTrace(llvm::raw_ostream&, int) + 56
1  mlir-opt                 0x00000001048c33f4 llvm::sys::RunSignalHandlers() + 172
2  mlir-opt                 0x00000001048c6850 SignalHandler(int, __siginfo*, void*) + 328
3  libsystem_platform.dylib 0x0000000189769744 _sigtramp + 56
4  mlir-opt                 0x00000001076f72b8 mlir::NVVM::MmaBlockScaleOp::print(mlir::OpAsmPrinter&) + 1292
5  mlir-opt                 0x00000001079f5a84 mlir::RegisteredOperationName::Model<mlir::NVVM::MmaBlockScaleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
6  mlir-opt                 0x000000010a13326c (anonymous namespace)::OperationPrinter::printFullOpWithIndentAndLoc(mlir::Operation*) + 300
7  mlir-opt                 0x000000010a1341bc (anonymous namespace)::OperationPrinter::print(mlir::Block*, bool, bool) (.cold.2) + 60
8  mlir-opt                 0x000000010935a8d0 (anonymous namespace)::OperationPrinter::print(mlir::Block*, bool, bool) + 1984
9  mlir-opt                 0x000000010935c5c8 (anonymous namespace)::OperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 576
10 mlir-opt                 0x00000001092fa590 mlir::function_interface_impl::printFunctionOp(mlir::OpAsmPrinter&, mlir::FunctionOpInterface, bool, llvm::StringRef, mlir::StringAttr, mlir::StringAttr) + 884
11 mlir-opt                 0x0000000108bad458 mlir::RegisteredOperationName::Model<mlir::func::FuncOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 128
12 mlir-opt                 0x000000010a13326c (anonymous namespace)::OperationPrinter::printFullOpWithIndentAndLoc(mlir::Operation*) + 300
13 mlir-opt                 0x000000010a1341bc (anonymous namespace)::OperationPrinter::print(mlir::Block*, bool, bool) (.cold.2) + 60
14 mlir-opt                 0x000000010935a8d0 (anonymous namespace)::OperationPrinter::print(mlir::Block*, bool, bool) + 1984
15 mlir-opt                 0x000000010935c5c8 (anonymous namespace)::OperationPrinter::printRegion(mlir::Region&, bool, bool, bool) + 576
16 mlir-opt                 0x00000001093aa2f0 mlir::ModuleOp::print(mlir::OpAsmPrinter&) + 412
17 mlir-opt                 0x00000001093ab4a0 mlir::RegisteredOperationName::Model<mlir::ModuleOp>::printAssembly(mlir::Operation*, mlir::OpAsmPrinter&, llvm::StringRef) + 60
18 mlir-opt                 0x000000010a13326c (anonymous namespace)::OperationPrinter::printFullOpWithIndentAndLoc(mlir::Operation*) + 300
19 mlir-opt                 0x0000000109357fb4 mlir::Operation::print(llvm::raw_ostream&, mlir::AsmState&) + 208
20 mlir-opt                 0x0000000104924174 performActions(llvm::raw_ostream&, std::__1::shared_ptr<llvm::SourceMgr> const&, mlir::MLIRContext*, mlir::MlirOptMainConfig const&) + 2984
21 mlir-opt                 0x0000000104923538 llvm::LogicalResult llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>::callback_fn<mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&)::$_0>(long, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&) + 712
22 mlir-opt                 0x0000000109428d44 mlir::splitAndProcessBuffer(std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::function_ref<llvm::LogicalResult (std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, llvm::MemoryBufferRef const&, llvm::raw_ostream&)>, llvm::raw_ostream&, llvm::StringRef, llvm::StringRef) + 268
23 mlir-opt                 0x000000010491cae4 mlir::MlirOptMain(llvm::raw_ostream&, std::__1::unique_ptr<llvm::MemoryBuffer, std::__1::default_delete<llvm::MemoryBuffer>>, mlir::DialectRegistry&, mlir::MlirOptMainConfig const&) + 456
24 mlir-opt                 0x000000010491cfc4 mlir::MlirOptMain(int, char**, llvm::StringRef, llvm::StringRef, mlir::DialectRegistry&) + 388
25 mlir-opt                 0x000000010491d234 mlir::MlirOptMain(int, char**, llvm::StringRef, mlir::DialectRegistry&) + 212
26 mlir-opt                 0x00000001045d1970 main + 160
27 dyld                     0x00000001893944e4 start + 6992"#,
        }
    }
}
