//! nvvm 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例由上游 `Dialect/LLVMIR/invalid.mlir`、
//! `Target/LLVMIR/nvvmir-invalid.mlir`、`Target/LLVMIR/nvvm/*invalid*.mlir` 逐段改写
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, gpu, llvm, nvvm, vector};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(gpu::GpuDialect::all());
    d.add(llvm::LlvmDialect::all());
    d.add(nvvm::NvvmDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let id = ssa.block(ssa.cfg().top()).ops().flat_map(|top| ssa.op(top).preorder().collect::<Vec<_>>()).find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn upstream_invalid() {
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_pred_1(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> i32
}"#, "expected return type to be a two-element struct");
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_pred_2(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32)>
}"#, "expected return type to be a two-element struct");
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_pred_3(%arg0 : i32, %arg1 : i32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg3, %arg1, %arg2 {return_value_and_is_valid} : i32 -> !llvm.struct<(i32, i32)>
}"#, "expected second element in the returned struct to be of type 'i1' but got 'i32' instead");
    err::<nvvm::MmaOp>(r#"func.func @nvvm_invalid_mma_0(%a0 : f16, %a1 : f16,
%b0 : vector<2xf16>, %b1 : vector<2xf16>,
%c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32,
%c4 : f32, %c5 : f32, %c6 : f32, %c7 : f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> {
%0 = nvvm.mma.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3, %c4, %c5, %c6, %c7]
{layoutA=#nvvm.mma_layout<row>, layoutB=#nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (f16, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
llvm.return %0 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
}"#, "Could not match types for the A operands; expected one of 2xvector<2xf16> but got f16, f16");
    err::<nvvm::MmaOp>(r#"func.func @nvvm_invalid_mma_1(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
%b0 : vector<2xf16>, %b1 : vector<2xf16>,
%c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32,
%c4 : f32, %c5 : f32, %c6 : f32, %c7 : f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f16)> {
%0 = nvvm.mma.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1, %c2, %c3, %c4, %c5, %c6, %c7]
{layoutA=#nvvm.mma_layout<row>, layoutB=#nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 4>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f16)>
llvm.return %0 : !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f16)>
}"#, "Could not match allowed types for the result; expected one of !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>, !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)> but got !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f16)>");
    err::<nvvm::MmaOp>(r#"func.func @nvvm_invalid_mma_3(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
%b0 : vector<2xf16>, %b1 : vector<2xf16>,
%c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
%0 = nvvm.mma.sync A[%a0, %a1] B[%b0, %b1] C[%c0, %c1] {layoutA=#nvvm.mma_layout<row>, layoutB=#nvvm.mma_layout<col>, shape = #nvvm.shape<m = 8, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}"#, "unimplemented variant for MMA shape <8, 8, 16>");
    err::<nvvm::MmaOp>(r#"func.func @nvvm_invalid_mma_8(%a0 : i32, %a1 : i32,
%b0 : i32,
%c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32, i32, i32, i32)> {
%0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
multiplicandAPtxType = #nvvm.mma_type<b1>, multiplicandBPtxType = #nvvm.mma_type<b1>,
shape = #nvvm.shape<m = 16, n = 8, k = 128>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}"#, "op requires b1Op attribute");
    err::<nvvm::MmaOp>(r#"llvm.func @nvvm_mma_m16n8k16_f32_f16(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
%a2 : vector<2xf16>, %a3 : vector<2xf16>,
%b0 : vector<2xf16>, %b1 : vector<2xf16>,
%c0 : vector<2xf16>, %c1 : vector<2xf16>) -> !llvm.struct<(f32, f32, f32, f32)> {
%0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1]
{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, vector<2xf16>) -> !llvm.struct<(f32, f32, f32, f32)>
llvm.return %0 : !llvm.struct<(f32, f32, f32, f32)>
}"#, "ctype does not match dtype");
    err::<nvvm::MmaOp>(r#"llvm.func @nvvm_mma_m16n8k16_f16_f32(%a0 : vector<2xf16>, %a1 : vector<2xf16>,
%a2 : vector<2xf16>, %a3 : vector<2xf16>,
%b0 : vector<2xf16>, %b1 : vector<2xf16>,
%c0 : f32, %c1 : f32, %c2 : f32, %c3 : f32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)> {
%0 = nvvm.mma.sync A[%a0, %a1, %a2, %a3] B[%b0, %b1] C[%c0, %c1, %c2, %c3]
{layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<col>,
shape = #nvvm.shape<m = 16, n = 8, k = 16>} : (vector<2xf16>, vector<2xf16>, f32) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
llvm.return %0 : !llvm.struct<(vector<2xf16>, vector<2xf16>)>
}"#, "ctype does not match dtype");
    err::<nvvm::WMMALoadOp>(r#"llvm.func @wmmaLoadOp_invalid_mem_space(%arg0: !llvm.ptr<5>, %arg1: i32) {
%0 = nvvm.wmma.load %arg0, %arg1
{eltype = #nvvm.mma_type<f16>, frag = #nvvm.mma_frag<a>, k = 16 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (!llvm.ptr<5>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
llvm.return
}"#, "expected source pointer in memory space 0, 1, 3");
    err::<nvvm::WMMALoadOp>(r#"llvm.func @wmmaLoadOp_invalid_AOp(%arg0: !llvm.ptr<3>, %arg1: i32) {
%0 = nvvm.wmma.load %arg0, %arg1
{eltype = #nvvm.mma_type<f16>, frag = #nvvm.mma_frag<a>, k = 16 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (!llvm.ptr<3>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
llvm.return
}"#, "expected destination type is a structure of 8 elements of type 'vector<2xf16>'");
    err::<nvvm::WMMALoadOp>(r#"llvm.func @wmmaLoadOp_invalid_BOp(%arg0: !llvm.ptr<3>, %arg1: i32) {
%0 = nvvm.wmma.load %arg0, %arg1
{eltype = #nvvm.mma_type<f16>, frag = #nvvm.mma_frag<b>, k = 16 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (!llvm.ptr<3>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>)>
llvm.return
}"#, "expected destination type is a structure of 8 elements of type 'vector<2xf16>'");
    err::<nvvm::WMMALoadOp>(r#"llvm.func @wmmaLoadOp_invalid_COp(%arg0: !llvm.ptr<3>, %arg1: i32) {
%0 = nvvm.wmma.load %arg0, %arg1
{eltype = #nvvm.mma_type<f16>, frag = #nvvm.mma_frag<c>, k = 16 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (!llvm.ptr<3>) -> !llvm.struct<(vector<2xf16>, vector<2xf16>)>
llvm.return
}"#, "expected destination type is a structure of 4 elements of type 'vector<2xf16>'");
    err::<nvvm::WMMAStoreOp>(r#"llvm.func @wmmaStoreOp_invalid_mem_space(%arg0: !llvm.ptr<5>, %arg1: i32,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 xf16>) {
nvvm.wmma.store %arg0, %arg1, %arg2, %arg3, %arg4, %arg5
{eltype = #nvvm.mma_type<f16>, k = 16 : i32, layout = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: !llvm.ptr<5>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>
llvm.return
}"#, "expected operands to be a source pointer in memory space 0, 1, 3");
    err::<nvvm::WMMAMmaOp>(r#"llvm.func @gpu_wmma_mma_op_invalid_operands(%arg0: vector<2 x f16>, %arg1: vector<2 x f16>,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 x f16>,
%arg6: vector<2 x f16>, %arg7: vector<2 x f16>,
%arg8: vector<2 x f16>, %arg9: vector<2 x f16>,
%arg10: vector<2 x f16>, %arg11: vector<2 x f16>,
%arg12: vector<2 x f16>, %arg13: vector<2 x f16>,
%arg14: vector<2 x f16>, %arg15: vector<2 x f16>,
%arg16: vector<2 x f16>, %arg17: vector<2 x f16>,
%arg18: vector<2 x f16>) {
%0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18
{eltypeA = #nvvm.mma_type<f16>, eltypeB = #nvvm.mma_type<f16>, k = 16 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>,
vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>)
-> !llvm.struct<(vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>)>
llvm.return
}"#, "expected 20 arguments");
    err::<nvvm::WMMAMmaOp>(r#"llvm.func @gpu_wmma_mma_op_results(%arg0: vector<2 x f16>, %arg1: vector<2 x f16>,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 x f16>,
%arg6: vector<2 x f16>, %arg7: vector<2 x f16>,
%arg8: vector<2 x f16>, %arg9: vector<2 x f16>,
%arg10: vector<2 x f16>, %arg11: vector<2 x f16>,
%arg12: vector<2 x f16>, %arg13: vector<2 x f16>,
%arg14: vector<2 x f16>, %arg15: vector<2 x f16>,
%arg16: vector<2 x f16>, %arg17: vector<2 x f16>,
%arg18: vector<2 x f16>, %arg19: vector<2 x f16>) {
%0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19
{eltypeA = #nvvm.mma_type<f16>, eltypeB = #nvvm.mma_type<f16>, k = 16 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>,
vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>, vector<2 x f16>)
-> !llvm.struct<(vector<2 x f16>, vector<2 x f16>, vector<2 x f16>)>  llvm.return
}"#, "expected destination type is a structure of 4 elements of type 'vector<2xf16>'");
    err::<nvvm::WMMAMmaOp>(r#"llvm.func @gpu_wmma_mma_op_invalid_ab_operands(%arg0: vector<2 x f16>, %arg1: vector<2 x f16>,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 x f16>,
%arg6: vector<2 x f16>, %arg7: vector<2 x f16>,
%arg8: vector<2 x f16>, %arg9: vector<2 x f16>,
%arg10: vector<2 x f16>, %arg11: vector<2 x f16>,
%arg12: vector<2 x f16>, %arg13: vector<2 x f16>,
%arg14: vector<2 x f16>, %arg15: f32,
%arg16: f32, %arg17: f32, %arg18: f32, %arg19: f32,
%arg20: f32, %arg21: f32, %arg22: f32, %arg23: f32) {
%0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23
{eltypeA = #nvvm.mma_type<f16>, eltypeB = #nvvm.mma_type<f32>, k = 16 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
llvm.return
}"#, "expected argument 15 to be of type 'vector<2xf16>'");
    err::<nvvm::WMMAMmaOp>(r#"llvm.func @gpu_wmma_mma_op_invalid_c_operand(%arg0: vector<2 x f16>, %arg1: vector<2 x f16>,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 x f16>,
%arg6: vector<2 x f16>, %arg7: vector<2 x f16>,
%arg8: vector<2 x f16>, %arg9: vector<2 x f16>,
%arg10: vector<2 x f16>, %arg11: vector<2 x f16>,
%arg12: vector<2 x f16>, %arg13: vector<2 x f16>,
%arg14: vector<2 x f16>, %arg15: vector<2xf16>,
%arg16: f32, %arg17: f32, %arg18: f32, %arg19: f32,
%arg20: f32, %arg21: f32, %arg22: f32, %arg23: vector<2xf16>) {
%0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23
{eltypeA = #nvvm.mma_type<f16>, eltypeB = #nvvm.mma_type<f32>, k = 16 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, f32, f32, f32, vector<2xf16>) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, f32)>
llvm.return
}"#, "expected argument 23 to be of type 'f32'");
    err::<nvvm::WMMAMmaOp>(r#"llvm.func @gpu_wmma_mma_op_invalid_result(%arg0: vector<2 x f16>, %arg1: vector<2 x f16>,
%arg2: vector<2 x f16>, %arg3: vector<2 x f16>,
%arg4: vector<2 x f16>, %arg5: vector<2 x f16>,
%arg6: vector<2 x f16>, %arg7: vector<2 x f16>,
%arg8: vector<2 x f16>, %arg9: vector<2 x f16>,
%arg10: vector<2 x f16>, %arg11: vector<2 x f16>,
%arg12: vector<2 x f16>, %arg13: vector<2 x f16>,
%arg14: vector<2 x f16>, %arg15: vector<2xf16>,
%arg16: f32, %arg17: f32, %arg18: f32, %arg19: f32,
%arg20: f32, %arg21: f32, %arg22: f32, %arg23: f32) {
%0 = nvvm.wmma.mma %arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6, %arg7, %arg8, %arg9, %arg10, %arg11, %arg12, %arg13, %arg14, %arg15, %arg16, %arg17, %arg18, %arg19, %arg20, %arg21, %arg22, %arg23
{eltypeA = #nvvm.mma_type<f16>, eltypeB = #nvvm.mma_type<f32>, k = 16 : i32, layoutA = #nvvm.mma_layout<row>, layoutB = #nvvm.mma_layout<row>, m = 16 : i32, n = 16 : i32}
: (vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, vector<2xf16>, f32, f32, f32, f32, f32, f32, f32, f32) -> !llvm.struct<(f32, f32, f32, f32, f32, f32, f32, vector<2xf16>)>
llvm.return
}"#, "expected destination type is a structure of 8 elements of type 'f32'");
    err::<nvvm::MapaOp>(r#"func.func @mapa(%a: !llvm.ptr, %b : i32) {
%0 = nvvm.mapa %a, %b: !llvm.ptr -> !llvm.ptr<7>
return
}"#, "failed to verify that Valid address-space check(or mapping) for mapa Op");
    err::<nvvm::ThreadIdXOp>(r#"func.func @nvvm_read_sreg_tid_x_wrong_type() {
%0 = nvvm.read.ptx.sreg.tid.x : i64
return
}"#, "result #0 must be 32-bit signless integer, but got 'i64'");
    err::<nvvm::Clock64Op>(r#"func.func @nvvm_read_sreg_clock64_wrong_type() {
%0 = nvvm.read.ptx.sreg.clock64 : i32
return
}"#, "result #0 must be 64-bit signless integer, but got 'i32'");
    err::<nvvm::ConvertF32x4ToF8x4Op>(r#"llvm.func @invalid_dst_type_f8x4_e3m4(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
%res = nvvm.convert.f32x4.to.f8x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f8E3M4)
llvm.return %res : vector<4xi8>
}"#, "Only 'f8E4M3FN' and 'f8E5M2' types are supported for conversions from f32x4 to f8x4.");
    err::<nvvm::ConvertF32x4ToF8x4Op>(r#"llvm.func @invalid_dst_type_f8x4_e8m0(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
%res = nvvm.convert.f32x4.to.f8x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f8E8M0FNU)
llvm.return %res : vector<4xi8>
}"#, "Only 'f8E4M3FN' and 'f8E5M2' types are supported for conversions from f32x4 to f8x4.");
    err::<nvvm::ConvertF32x4ToF6x4Op>(r#"llvm.func @invalid_dst_type_f6x4_f8(%src : vector<4xf32>, %rbits : i32) -> vector<4xi8> {
%res = nvvm.convert.f32x4.to.f6x4 %src, %rbits : vector<4xf32> -> vector<4xi8> (f8E4M3FN)
llvm.return %res : vector<4xi8>
}"#, "Only 'f6E2M3FN' and 'f6E3M2FN' types are supported for conversions from f32x4 to f6x4.");
    err::<nvvm::ConvertF32x4ToF4x4Op>(r#"llvm.func @invalid_dst_type_f4x4_f6(%src : vector<4xf32>, %rbits : i32) -> i16 {
%res = nvvm.convert.f32x4.to.f4x4 %src, %rbits : vector<4xf32> -> i16 (f6E2M3FN)
llvm.return %res : i16
}"#, "Only 'f4E2M1FN' type is supported for conversions from f32x4 to f4x4.");
    err::<nvvm::FenceProxyAcquireOp>(r#"llvm.func @nvvm_fence_proxy_acquire(%addr : !llvm.ptr, %size : i32) {
nvvm.fence.proxy.acquire #nvvm.mem_scope<cta> %addr, %size from_proxy=#nvvm.proxy_kind<tensormap> to_proxy=#nvvm.proxy_kind<generic>
llvm.return
}"#, "uni-directional proxies only support generic for from_proxy attribute");
    err::<nvvm::FenceProxyReleaseOp>(r#"llvm.func @nvvm_fence_proxy_release() {
nvvm.fence.proxy.release #nvvm.mem_scope<cta> from_proxy=#nvvm.proxy_kind<tensormap> to_proxy=#nvvm.proxy_kind<generic>
llvm.return
}"#, "uni-directional proxies only support generic for from_proxy attribute");
    err::<nvvm::FenceProxyAcquireOp>(r#"llvm.func @nvvm_fence_proxy_acquire(%addr : !llvm.ptr, %size : i32) {
nvvm.fence.proxy.acquire #nvvm.mem_scope<cta> %addr, %size  from_proxy=#nvvm.proxy_kind<generic> to_proxy=#nvvm.proxy_kind<generic>
llvm.return
}"#, "uni-directional proxies only support tensormap for to_proxy attribute");
    err::<nvvm::FenceProxyReleaseOp>(r#"llvm.func @nvvm_fence_proxy_release() {
nvvm.fence.proxy.release #nvvm.mem_scope<cta> from_proxy=#nvvm.proxy_kind<generic> to_proxy=#nvvm.proxy_kind<generic>
llvm.return
}"#, "uni-directional proxies only support tensormap for to_proxy attribute");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1, %r2, %r3 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32, i32
llvm.return
}"#, "expected num attribute to be 1, 2 or 4");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected shape to be 8x8 or 16x8");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected element type to be B16 for 8x8 matrix");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected element type to be B8 for 16x8 matrix");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected layout to be col for 16x8 matrix");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1, %r2, %r3 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32, i32, i32
llvm.return
}"#, "expected num attribute to be 1, 2 or 4");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected shape to be 8x8 or 16x8");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected element type to be B16 for 8x8 matrix");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b16>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected element type to be B8 for 16x8 matrix");
    err::<nvvm::StMatrixOp>(r#"llvm.func @st_matrix(%arg0: !llvm.ptr<3>, %r1: i32, %r2: i32, %r3: i32, %r4: i32) {
nvvm.stmatrix %arg0, %r1 {layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 8>, eltType = #nvvm.ld_st_matrix_elt_type<b8>} : !llvm.ptr<3>, i32
llvm.return
}"#, "expected layout to be col for 16x8 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 3 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType  = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> i32
llvm.return
}"#, "expected num attribute to be 1, 2 or 4 for 8x8 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType  = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32)>
llvm.return
}"#, "expected destination type is i32");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 4 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType  = #nvvm.ld_st_matrix_elt_type<b16>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32)>
llvm.return
}"#, "expected destination type is a structure of 4 elements of type i32");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>, eltType  = #nvvm.ld_st_matrix_elt_type<b8>} : (!llvm.ptr<3>) -> i32
llvm.return
}"#, "expected element type to be b16 for 8x8 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 3 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType  = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32)>
llvm.return
}"#, "expected num attribute to be 1, 2 or 4 for 8x16 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<col>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType  = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> i32
llvm.return
}"#, "expected layout to be row for 8x16 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>, eltType  = #nvvm.ld_st_matrix_elt_type<b8>} : (!llvm.ptr<3>) -> i32
llvm.return
}"#, "expected element type to be b8x16.b4x16_p64 or b8x16.b6x16_p32 for 8x16 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 4 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType  = #nvvm.ld_st_matrix_elt_type<b8x16.b4x16_p64>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
llvm.return
}"#, "expected num attribute to be 1 or 2 for 16x16 matrix");
    err::<nvvm::LdMatrixOp>(r#"llvm.func @ld_matrix(%arg0: !llvm.ptr<3>) {
%l = nvvm.ldmatrix %arg0 {num = 1 : i32, layout = #nvvm.mma_layout<row>, shape = #nvvm.ld_st_matrix_shape<m = 16, n = 16>, eltType  = #nvvm.ld_st_matrix_elt_type<b8x16.b6x16_p32>} : (!llvm.ptr<3>) -> !llvm.struct<(i32, i32, i32, i32)>
llvm.return
}"#, "expected layout to be col for 16x16 matrix");
    err::<nvvm::MovMatrixOp>(r#"llvm.func @mov_matrix(%src : i32) -> i32 {
%dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 16>,
eltType = #nvvm.ld_st_matrix_elt_type<b16>} : i32
llvm.return %dst : i32
}"#, "expected shape to be 8x8");
    err::<nvvm::MovMatrixOp>(r#"llvm.func @mov_matrix(%src : i32) -> i32 {
%dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>,
layout = #nvvm.mma_layout<row>,
eltType = #nvvm.ld_st_matrix_elt_type<b16>} : i32
llvm.return %dst : i32
}"#, "expected layout to be col");
    err::<nvvm::MovMatrixOp>(r#"llvm.func @mov_matrix(%src : i32) -> i32 {
%dst = nvvm.movmatrix %src {shape = #nvvm.ld_st_matrix_shape<m = 8, n = 8>,
eltType = #nvvm.ld_st_matrix_elt_type<b8>} : i32
llvm.return %dst : i32
}"#, "expected element type to be b16");
    err::<nvvm::ClusterLaunchControlQueryCancelOp>(r#"llvm.func @clusterlaunchcontrol_query_cancel_is_canceled_invalid_return_type(%try_cancel_response: i128) {
%res = nvvm.clusterlaunchcontrol.query.cancel query = is_canceled, %try_cancel_response : i32
llvm.return
}"#, "is_canceled query type returns an i1");
    err::<nvvm::ClusterLaunchControlQueryCancelOp>(r#"llvm.func @clusterlaunchcontrol_query_cancel_get_first_cta_id_invalid_return_type(%try_cancel_response: i128) {
%res = nvvm.clusterlaunchcontrol.query.cancel query = get_first_cta_id_x, %try_cancel_response : i1
llvm.return
}"#, "get_first_cta_id_x, get_first_cta_id_y, get_first_cta_id_z query types return an i32");
    err::<nvvm::MmaOp>(r#"llvm.func @nvvm_mma_m16n8k32_s4_s4(%a0 : i32, %a1 : i32, %b0 : i32, %c0 : i32, %c1 : i32, %c2 : i32, %c3 : i32) -> !llvm.struct<(i32,i32,i32,i32)> {
%0 = nvvm.mma.sync A[%a0, %a1] B[%b0] C[%c0, %c1, %c2, %c3]
{layoutA = #nvvm.mma_layout<col>, layoutB = #nvvm.mma_layout<col>,
multiplicandAPtxType = #nvvm.mma_type<s4>, multiplicandBPtxType = #nvvm.mma_type<s4>,
intOverflowBehavior=#nvvm.mma_int_overflow<satfinite>,
shape = #nvvm.shape<m = 16, n = 8, k = 32>} : (i32, i32, i32) -> !llvm.struct<(i32,i32,i32,i32)>
llvm.return %0 : !llvm.struct<(i32,i32,i32,i32)>
}"#, "Only m8n8k4 with f16 supports other layouts.");
    err::<nvvm::WMMALoadOp>(r#"llvm.func @nvvm_wmma_load_a_f64(%arg0: !llvm.ptr, %arg1 : i32) {
%0 = nvvm.wmma.load %arg0, %arg1
{eltype = #nvvm.mma_type<f64>, frag = #nvvm.mma_frag<a>, k = 4 : i32, layout = #nvvm.mma_layout<row>, m = 8 : i32, n = 8 : i32}
: (!llvm.ptr) -> !llvm.struct<(f64)>
llvm.return
}"#, "expected destination type to be f64");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_f64_sat_ftz(%a : f64, %b : f64) -> f64 {
%f1 = nvvm.addf %a, %b {sat = #nvvm.sat_mode<sat>, ftz=true} : f64
llvm.return %f1 : f64
}"#, "FTZ and saturation are not supported for additions/subtractions involving f64 type");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_f16_rnd_mode(%a : f16, %b : f16) -> f16 {
%f1 = nvvm.addf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : f16
llvm.return %f1 : f16
}"#, "only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_v2f16_rnd_mode(%a : vector<2xf16>, %b : vector<2xf16>) -> vector<2xf16> {
%f1 = nvvm.addf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xf16>
llvm.return %f1 : vector<2xf16>
}"#, "only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_bf16_rnd_mode(%a : bf16, %b : bf16) -> bf16 {
%f1 = nvvm.addf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : bf16
llvm.return %f1 : bf16
}"#, "only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_v2bf16_rnd_mode(%a : vector<2xbf16>, %b : vector<2xbf16>) -> vector<2xbf16> {
%f1 = nvvm.addf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xbf16>
llvm.return %f1 : vector<2xbf16>
}"#, "only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_bf16_sat_ftz(%a : bf16, %b : bf16) -> bf16 {
%f1 = nvvm.addf %a, %b {sat = #nvvm.sat_mode<sat>, ftz=true} : bf16
llvm.return %f1 : bf16
}"#, "FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::AddFOp>(r#"llvm.func @addf_invalid_f16_ftz_no_sat(%a : f16, %b : f16) -> f16 {
%f1 = nvvm.addf %a, %b {ftz=true} : f16
llvm.return %f1 : f16
}"#, "FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions");



    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_no_rnd(%a : f32, %b : f32) -> f32 {
%0 = nvvm.divf %a, %b {rnd = #nvvm.fp_rnd_mode<none>} : f32
llvm.return %0 : f32
}"#, "rounding mode cannot be None for the rounded divide");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_f64_ftz(%a : f64, %b : f64) -> f64 {
%0 = nvvm.divf %a, %b {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f64
llvm.return %0 : f64
}"#, "FTZ is not supported for f64");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_approx_and_full(%a : f32, %b : f32) -> f32 {
%0 = nvvm.divf %a, %b {approx = true, full = true} : f32
llvm.return %0 : f32
}"#, "'approx' and 'full' are mutually exclusive");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_approx_f64(%a : f64, %b : f64) -> f64 {
%0 = nvvm.divf %a, %b {approx = true} : f64
llvm.return %0 : f64
}"#, "'approx' and 'full' forms are f32-only");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_full_f64(%a : f64, %b : f64) -> f64 {
%0 = nvvm.divf %a, %b {full = true} : f64
llvm.return %0 : f64
}"#, "'approx' and 'full' forms are f32-only");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_approx_with_rnd(%a : f32, %b : f32) -> f32 {
%0 = nvvm.divf %a, %b {approx = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
llvm.return %0 : f32
}"#, "'approx' and 'full' forms do not accept a rounding mode");
    err::<nvvm::DivFOp>(r#"llvm.func @divf_invalid_full_with_rnd(%a : f32, %b : f32) -> f32 {
%0 = nvvm.divf %a, %b {full = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
llvm.return %0 : f32
}"#, "'approx' and 'full' forms do not accept a rounding mode");

    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_rnd_mode(%a : f16, %b : f16, %c : f16) -> f16 {
%f1 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<none>} : f16
llvm.return %f1 : f16
}"#, "rounding mode must be specified");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_relu_sat(%a : f16, %b : f16, %c : f16) -> f16 {
%f1 = nvvm.fma %a, %b, %c {relu = true, sat = #nvvm.sat_mode<sat>, rnd = #nvvm.fp_rnd_mode<rn>} : f16
llvm.return %f1 : f16
}"#, "relu and saturation are not supported together");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_oob_sat(%a : f16, %b : f16, %c : f16) -> f16 {
%f1 = nvvm.fma %a, %b, %c {oob = true, sat = #nvvm.sat_mode<sat>, rnd = #nvvm.fp_rnd_mode<rn>} : f16
llvm.return %f1 : f16
}"#, "oob is not supported with saturation or FTZ");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_oob_f64(%a : f64, %b : f64, %c : f64) -> f64 {
%f1 = nvvm.fma %a, %b, %c {oob = true, rnd = #nvvm.fp_rnd_mode<rn>} : f64
llvm.return %f1 : f64
}"#, "relu and oob are only supported for f16 and bf16");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_relu_oob(%a : f32, %b : f32, %c : f32) -> f32 {
%f1 = nvvm.fma %a, %b, %c {relu = true, rnd = #nvvm.fp_rnd_mode<rn>} : f32
llvm.return %f1 : f32
}"#, "relu and oob are only supported for f16 and bf16");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_ftz_sat_f64(%a : f64, %b : f64, %c : f64) -> f64 {
%f1 = nvvm.fma %a, %b, %c {ftz = true, sat = #nvvm.sat_mode<sat>, rnd = #nvvm.fp_rnd_mode<rn>} : f64
llvm.return %f1 : f64
}"#, "FTZ and saturation are not supported for f64 type");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_v2f16_rnd_mode(%a : vector<2xf16>, %b : vector<2xf16>, %c : vector<2xf16>) -> vector<2xf16> {
%f1 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xf16>
llvm.return %f1 : vector<2xf16>
}"#, "only RN rounding mode is supported for f16 and vector<2xf16>");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_v2bf16_rnd_mode(%a : vector<2xbf16>, %b : vector<2xbf16>, %c : vector<2xbf16>) -> vector<2xbf16> {
%f1 = nvvm.fma %a, %b, %c {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xbf16>
llvm.return %f1 : vector<2xbf16>
}"#, "only RN rounding mode is supported for bf16 and vector<2xbf16>");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_ftz_v2bf16(%a : vector<2xbf16>, %b : vector<2xbf16>, %c : vector<2xbf16>) -> vector<2xbf16> {
%f1 = nvvm.fma %a, %b, %c {ftz = true, rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
llvm.return %f1 : vector<2xbf16>
}"#, "FTZ and saturation are not supported for bf16 and vector<2xbf16>");
    err::<nvvm::FmaOp>(r#"llvm.func @fma_invalid_sat_v2bf16(%a : vector<2xbf16>, %b : vector<2xbf16>, %c : vector<2xbf16>) -> vector<2xbf16> {
%f1 = nvvm.fma %a, %b, %c {sat = #nvvm.sat_mode<sat>, rnd = #nvvm.fp_rnd_mode<rn>} : vector<2xbf16>
llvm.return %f1 : vector<2xbf16>
}"#, "FTZ and saturation are not supported for bf16 and vector<2xbf16>");




    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_i32_with_abs(%value: i32, %offset: i32) {
%res = nvvm.redux.sync add %value, %offset {abs = true}: i32 -> i32
llvm.return
}"#, "abs attribute is supported only for f32 type");
    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_i32_with_nan(%value: i32, %offset: i32) {
%res = nvvm.redux.sync add %value, %offset {nan = true}: i32 -> i32
llvm.return
}"#, "nan attribute is supported only for f32 type");
    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_f32_with_invalid_kind_add(%value: f32, %offset: i32) {
%res = nvvm.redux.sync add %value, %offset: f32 -> f32
llvm.return
}"#, "'add' reduction kind unsupported with 'f32' type. Only supported type is 'i32'.");
    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_f32_with_invalid_kind_and(%value: f32, %offset: i32) {
%res = nvvm.redux.sync and %value, %offset: f32 -> f32
llvm.return
}"#, "'and' reduction kind unsupported with 'f32' type. Only supported type is 'i32'.");
    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_i32_with_invalid_kind_fmin(%value: i32, %offset: i32) {
%res = nvvm.redux.sync fmin %value, %offset: i32 -> i32
llvm.return
}"#, "'fmin' reduction kind unsupported with 'i32' type. Only supported type is 'f32'.");
    err::<nvvm::ReduxOp>(r#"llvm.func @redux_sync_non_matching_types(%value: i32, %offset: i32) {
%res = nvvm.redux.sync add %value, %offset: i32 -> f32
llvm.return
}"#, "failed to verify that all of {res, val} have same type");
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_pred(%arg0 : i32, %arg1 : f32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg1, %arg2, %arg3 : f32 -> !llvm.struct<(f32, i1)>
}"#, "\"return_value_and_is_valid\" attribute must be specified when the return type is a struct type");
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_invalid_return_type_1(%arg0 : i32, %arg1 : f32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg1, %arg2, %arg3 : f32 -> i32
}"#, "expected return type to be of type 'f32' but got 'i32' instead");
    err::<nvvm::ShflOp>(r#"func.func @nvvm_invalid_shfl_invalid_return_type_2(%arg0 : i32, %arg1 : f32, %arg2 : i32, %arg3 : i32) {
%0 = nvvm.shfl.sync bfly %arg0, %arg1, %arg2, %arg3 {return_value_and_is_valid} : f32 -> !llvm.struct<(i32, i1)>
}"#, "expected first element in the returned struct to be of type 'f32' but got 'i32' instead");
    err::<nvvm::SqrtOp>(r#"llvm.func @sqrt_invalid_no_rnd(%a : f32) -> f32 {
%0 = nvvm.sqrt %a {rnd = #nvvm.fp_rnd_mode<none>} : f32
llvm.return %0 : f32
}"#, "rounding mode cannot be None");
    err::<nvvm::SqrtOp>(r#"llvm.func @sqrt_invalid_f64_ftz(%a : f64) -> f64 {
%0 = nvvm.sqrt %a {rnd = #nvvm.fp_rnd_mode<rn>, ftz = true} : f64
llvm.return %0 : f64
}"#, "FTZ is not supported for f64");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_f64_sat_ftz(%a : f64, %b : f64) -> f64 {
%f1 = nvvm.subf %a, %b {sat = #nvvm.sat_mode<sat>, ftz=true} : f64
llvm.return %f1 : f64
}"#, "FTZ and saturation are not supported for additions/subtractions involving f64 type");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_f16_rnd_mode(%a : f16, %b : f16) -> f16 {
%f1 = nvvm.subf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : f16
llvm.return %f1 : f16
}"#, "only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_v2f16_rnd_mode(%a : vector<2xf16>, %b : vector<2xf16>) -> vector<2xf16> {
%f1 = nvvm.subf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xf16>
llvm.return %f1 : vector<2xf16>
}"#, "only RN rounding mode is supported for f16 and vector<2xf16> additions/subtractions");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_bf16_rnd_mode(%a : bf16, %b : bf16) -> bf16 {
%f1 = nvvm.subf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : bf16
llvm.return %f1 : bf16
}"#, "only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_v2bf16_rnd_mode(%a : vector<2xbf16>, %b : vector<2xbf16>) -> vector<2xbf16> {
%f1 = nvvm.subf %a, %b {rnd = #nvvm.fp_rnd_mode<rm>} : vector<2xbf16>
llvm.return %f1 : vector<2xbf16>
}"#, "only RN rounding mode is supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_bf16_sat_ftz(%a : bf16, %b : bf16) -> bf16 {
%f1 = nvvm.subf %a, %b {sat = #nvvm.sat_mode<sat>, ftz=true} : bf16
llvm.return %f1 : bf16
}"#, "FTZ and saturation are not supported for bf16 and vector<2xbf16> additions/subtractions");
    err::<nvvm::SubFOp>(r#"llvm.func @subf_invalid_f16_ftz_no_sat(%a : f16, %b : f16) -> f16 {
%f1 = nvvm.subf %a, %b {ftz=true} : f16
llvm.return %f1 : f16
}"#, "FTZ with no saturation is not supported for f16 and vector<2xf16> additions/subtractions");
    err::<nvvm::Tcgen05LdOp>(r#"llvm.func @nvvm_tcgen05_ld_32x32b_offset(%tmemAddr : !llvm.ptr<6>, %offset : i64) -> () {
%ldv2 = nvvm.tcgen05.ld %tmemAddr, %offset { pack, shape = #nvvm.tcgen05_ldst_shape<shape_32x32b>} : vector<2 x i32>
llvm.return
}"#, "offset argument is only supported for shape 16x32bx2");


    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_missing_ordinal_1(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = global_stride, new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "ordinal is required for global_stride field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_missing_ordinal_2(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = box_dim, new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "ordinal is required for box_dim field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_ordinal(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = rank[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "ordinal is not supported for rank field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_ordinal_out_of_range(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = box_dim[6], new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "attribute 'ord' failed to satisfy constraint: 32-bit signless integer attribute whose minimum value is 0 whose maximum value is 4");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_missing_new_val(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = rank, new_value = in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value must be specified and must be an i32 for rank field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_new_val_1(%addr : !llvm.ptr<1>, %new_val : i64) {
nvvm.tensormap.replace field = rank, new_value = %new_val in %addr : !llvm.ptr<1>, i64
llvm.return
}"#, "new_value must be specified and must be an i32 for rank field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_new_val_2(%addr : !llvm.ptr<1>, %new_val : i64) {
nvvm.tensormap.replace field = box_dim[1], new_value = %new_val in %addr : !llvm.ptr<1>, i64
llvm.return
}"#, "new_value must be specified and must be an i32 for box_dim field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_missing_new_val_attr(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = elemtype, new_value = in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid elemtype attribute for elemtype field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_new_val_attr(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = elemtype, new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "new_value_attr must be specified and must be a valid elemtype attribute for elemtype field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_global_address(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = global_address, new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "new_value must be specified and must be an i64 for global_address field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_global_stride(%addr : !llvm.ptr<1>, %new_val : i32) {
nvvm.tensormap.replace field = global_stride[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32
llvm.return
}"#, "new_value must be specified and must be an i64 for global_stride field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_elemtype(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = elemtype, new_value = #nvvm.tensormap_interleave_layout<b16> in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid elemtype attribute for elemtype field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_interleave_layout(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = interleave_layout, new_value = #nvvm.tensormap_swizzle_mode<b32> in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid interleave_layout attribute for interleave_layout field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_swizzle_mode(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = swizzle_mode, new_value = #nvvm.tensormap_swizzle_atomicity<b32> in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid swizzle_mode attribute for swizzle_mode field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_swizzle_atomicity(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = swizzle_atomicity, new_value = #nvvm.tensormap_fill_mode<zero> in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid swizzle_atomicity attribute for swizzle_atomicity field");
    err::<nvvm::TensormapReplaceOp>(r#"llvm.func @tensormap_replace_invalid_fill_mode(%addr : !llvm.ptr<1>) {
nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_elemtype<s32> in %addr : !llvm.ptr<1>
llvm.return
}"#, "new_value_attr must be specified and must be a valid fill_mode attribute for fill_mode field");
}
