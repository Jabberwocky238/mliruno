//! xevm 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例与报错文字取自上游 invalid.mlir
//!（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, llvm, memref, vector, xevm};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(llvm::LlvmDialect::all());
    d.add(xevm::XevmDialect::all());
    d
}

/// 读入 `src`，对第一个 `T` 跑校验
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let id = ssa.op(top).preorder().find(|o| ssa.op(*o).is::<T>()).expect("找到 op");
    ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn case_00() {
    err::<xevm::PrefetchOp>(r#"llvm.func @invalid_xevm_prefetch(%arg0: !llvm.ptr) {
  xevm.prefetch %arg0 <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr)
  llvm.return
}"#, r#"op operand #0 must be LLVM pointer in address space 1 or LLVM pointer in address space 4"#);
}

#[test]
fn case_01() {
    err::<xevm::BlockLoadOp>(r#"llvm.func @invalid_xevm_blockload(%arg0: !llvm.ptr<1>) {
  %0 = xevm.blockload %arg0 : (!llvm.ptr<1>) -> vector<3xi16>
  llvm.return
}"#, r#"op vector size must be 2, 4 or 8 for element type > 8 bits"#);
}

#[test]
fn case_02() {
    err::<xevm::BlockStoreOp>(r#"llvm.func @invalid_xevm_blockstore(%arg0: !llvm.ptr<1>, %arg1: vector<5xi8>) {
  xevm.blockstore %arg0, %arg1 : (!llvm.ptr<1>, vector<5xi8>)
  llvm.return
}"#, r#"op vector size must be 2, 4, 8 or 16 for 8-bit element type"#);
}

#[test]
fn case_03() {
    err::<xevm::MMAOp>(r#"llvm.func @invalid_xevm_mma(%loaded_c_casted: vector<4xf32>, %loaded_a: vector<8xi16>, %loaded_b_casted: vector<8xi32>) -> vector<8xf32> {
  %c_result = xevm.mma %loaded_a, %loaded_b_casted, %loaded_c_casted {shape = <m = 8, n = 16, k = 16>, types = <d = f32, a = f16, b = f16, c = f32>} : (vector<8xi16>, vector<8xi32>, vector<4xf32>) -> vector<8xf32>
  llvm.return %c_result : vector<8xf32>
}"#, r#"op type of C operand must match result type"#);
}

#[test]
fn case_04() {
    err::<xevm::BlockStore2dOp>(r#"llvm.func @invalid_xevm_matrix_1(%c: !llvm.ptr<1>, %base_width_c: i32, %base_height_c: i32, %base_pitch_c: i32, %x: i32, %y: i32, %c_result_casted: vector<8xi32>) {
  xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted <{elem_size_in_bits=64 : i32, tile_width=16 : i32, tile_height=8 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
  llvm.return
}"#, r#"op expecting tile_width to be between 1 and 8"#);
}

#[test]
fn case_05() {
    err::<xevm::BlockStore2dOp>(r#"llvm.func @invalid_xevm_matrix_2(%c: !llvm.ptr<1>, %base_width_c: i32, %base_height_c: i32, %base_pitch_c: i32, %x: i32, %y: i32, %c_result_casted: vector<8xi32>) {
  xevm.blockstore2d %c, %base_width_c, %base_height_c, %base_pitch_c, %x, %y, %c_result_casted <{elem_size_in_bits=18 : i32, tile_width=16 : i32, tile_height=8 : i32}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32, vector<8xi32>)
  llvm.return
}"#, r#"op expecting elem_size_in_bits to be 8, 16, 32, or 64"#);
}

#[test]
fn case_06() {
    err::<xevm::BlockLoad2dOp>(r#"llvm.func @invalid_xevm_matrix_3(%a: !llvm.ptr<1>, %base_width_a: i32, %base_height_a: i32, %base_pitch_a: i32, %x: i32, %y: i32) -> vector<8xi16> {
  %loaded_a = xevm.blockload2d %a, %base_width_a, %base_height_a, %base_pitch_a, %x, %y <{elem_size_in_bits=16 : i32, tile_width=26 : i32, tile_height=8 : i32, v_blocks=1 : i32, transpose=false, pack_register=false, cache_control=#xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<1>, i32, i32, i32, i32, i32) -> vector<8xi16>
  llvm.return %loaded_a : vector<8xi16>
}"#, r#"op result size of 128 bits does not match the expected size of 208 bits"#);
}

#[test]
fn case_07() {
    err::<xevm::TruncfOp>(r#"llvm.func @invalid_xevm_truncf_1(%arg0: vector<8xf16>) {
  %0 = xevm.truncf %arg0 { src_etype = f16, dst_etype = bf8 } : (vector<8xf16>) -> i8
  llvm.return
}"#, r#"op both src and dst should be vector types or both"#);
}

#[test]
fn case_08() {
    err::<xevm::TruncfOp>(r#"llvm.func @invalid_xevm_truncf_2(%arg0: f16) {
  %0 = xevm.truncf %arg0 { src_etype = f16, dst_etype = bf8 } : (f16) -> vector<8xi8>
  llvm.return
}"#, r#"op both src and dst should be vector types or both"#);
}

#[test]
fn case_09() {
    err::<xevm::ExtfOp>(r#"llvm.func @invalid_xevm_extf_1(%arg0: vector<8xi8>) {
  %0 = xevm.extf %arg0 { src_etype = bf8, dst_etype = f16 } : (vector<8xi8>) -> f16
  llvm.return
}"#, r#"op both src and dst should be vector types or both"#);
}

#[test]
fn case_10() {
    err::<xevm::ExtfOp>(r#"llvm.func @invalid_xevm_extf_2(%arg0: i8) {
  %0 = xevm.extf %arg0 { src_etype = bf8, dst_etype = f16 } : (i8) -> vector<8xf16>
  llvm.return
}"#, r#"op both src and dst should be vector types or both"#);
}

#[test]
fn case_11() {
    err::<xevm::MMAMxOp>(r#"llvm.func @invalid_xevm_mma_mx(%loaded_c_casted: vector<4xf32>, %loaded_a: vector<8xi16>, %loaded_b_casted: vector<8xi32>, %scale_a: vector<2xi8>, %scale_b: vector<2xi8>) -> vector<8xf32> {
  %c_result = xevm.mma_mx %loaded_a, %loaded_b_casted, %scale_a, %scale_b, %loaded_c_casted { shape=<m=8, n=16, k=64>,
    types=<d=f32, a=e2m1, b=e2m1, c=f32> } : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<4xf32>) -> vector<8xf32>
  llvm.return %c_result : vector<8xf32>
}"#, r#"op type of C operand must match result type"#);
}

/// 上游 `AnyTypeOf<[LLVM_PointerInAddressSpace<1>, LLVM_PointerInAddressSpace<4>]>`：地址空间 3 的指针不行
#[test]
fn prefetch_address_space() {
    err::<xevm::PrefetchOp>(r#"llvm.func @f(%ptr: !llvm.ptr<3>) {
  xevm.prefetch %ptr <{cache_control = #xevm.load_cache_control<L1uc_L2uc_L3uc>}> : (!llvm.ptr<3>)
  llvm.return
}"#, "operand #0 must be LLVM pointer in address space 1 or LLVM pointer in address space 4, but got '!llvm.ptr<3>'");
}
