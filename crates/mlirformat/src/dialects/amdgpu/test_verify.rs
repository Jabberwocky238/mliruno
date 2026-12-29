//! amdgpu 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例由上游 `Dialect/AMDGPU/invalid.mlir` 逐段改写
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{amdgpu, arith, builtin, func, gpu, memref, vector};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(gpu::GpuDialect::all());
    d.add(amdgpu::AmdgpuDialect::all());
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
    err::<amdgpu::PackedTrunc2xFp8Op>(r#"func.func @mixing_packed_trunc_types(%arg0: f32, %arg1: vector<4xf8E5M2FNUZ>) -> vector<4xf8E4M3FNUZ> {
%ret = amdgpu.packed_trunc_2xfp8 %arg0, undef into %arg1[word 0] : f32 to vector<4xf8E4M3FNUZ> into vector<4xf8E5M2FNUZ>
func.return %ret : vector<4xf8E4M3FNUZ>
}"#, "existing values must have same type as result");
    err::<amdgpu::PackedStochRoundFp8Op>(r#"func.func @mixing_packed_stoch_round_types(%arg0: f32, %arg1: i32, %arg2: vector<4xf8E5M2FNUZ>) -> vector<4xf8E4M3FNUZ> {
%ret = amdgpu.packed_stoch_round_fp8 %arg0 + %arg1 into %arg2[0] : f32 to vector<4xf8E4M3FNUZ> into vector<4xf8E5M2FNUZ>
func.return %ret : vector<4xf8E4M3FNUZ>
}"#, "existing values must have same type as result");
    err::<amdgpu::MFMAOp>(r#"func.func @bad_source_types(%a: vector<2xf32>, %b: vector<4xf16>,
%c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32} blgp = none : vector<2xf32>, vector<4xf16>, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "expected both non-small-float source operand types to match exactly");
    err::<amdgpu::MFMAOp>(r#"func.func @bad_source_types_f8(%a: vector<8xf8E5M2FNUZ>, %b: vector<8xi8>,
%c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32} blgp = none : vector<8xf8E5M2FNUZ>, vector<8xi8>, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "expected both source operands to have small-float elements if one does");
    err::<amdgpu::MFMAOp>(r#"func.func @bad_source_arguments(%a: vector<2xf32>, %b: vector<2xf32>,
%c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32} blgp = none : vector<2xf32>, vector<2xf32>, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "expected 1 source values for this operation but got 2");
    err::<amdgpu::MFMAOp>(r#"func.func @bad_source_arguments_i8(%a: vector<8xi8>, %b: vector<8xi8>,
%c: vector<4xi32>) -> vector<4xi32> {
%d = amdgpu.mfma 32x32x4 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32} blgp = none : vector<8xi8>, vector<8xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "expected 4 source values for this operation but got 8");
    err::<amdgpu::MFMAOp>(r#"func.func @bad_dest_type(%a: f32, %b: f32, %c: vector<16xf32>) -> vector<16xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32} blgp = none : f32, f32, vector<16xf32>
return %d : vector<16xf32>
}"#, "expected 32 result values for this operation but got 16");
    err::<amdgpu::MFMAOp>(r#"func.func @f64_permuting_b(%a: f64, %b: f64, %c: vector<4xf64>) -> vector<4xf64> {
%d = amdgpu.mfma 16x16x4 %a * %b + %c { abid = 0 : i32, cbsz = 0 : i32} blgp = bcast_first_32 : f64, f64, vector<4xf64>
return %d : vector<4xf64>
}"#, "double-precision ops do not support permuting lanes of B");
    err::<amdgpu::MFMAOp>(r#"func.func @f64_permuting_a(%a: f64, %b: f64, %c: vector<4xf64>) -> vector<4xf64> {
%d = amdgpu.mfma 16x16x4 %a * %b + %c { abid = 0 : i32, cbsz = 1 : i32} blgp = none : f64, f64, vector<4xf64>
return %d : vector<4xf64>
}"#, "double-precision ops do not support permuting lanes of A");
    err::<amdgpu::MFMAOp>(r#"func.func @abid_without_bradcast(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 1 : i32, cbsz = 0 : i32} blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "block ID for permuting A (abid) must be below 2 ** cbsz");
    err::<amdgpu::MFMAOp>(r#"func.func @abid_too_large(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 2 : i32, cbsz = 1 : i32} blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "block ID for permuting A (abid) must be below 2 ** cbsz");
    err::<amdgpu::MFMAOp>(r#"func.func @no_negation(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 2 : i32, abid = 0 : i32, cbsz = 0 : i32, negateA} blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "negation flags only available for double-precision operations");
    err::<amdgpu::MFMAOp>(r#"func.func @mfma_invalid_m(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 7x32x1 %a * %b + %c { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "attribute 'm' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {4, 16, 32}");
    err::<amdgpu::MFMAOp>(r#"func.func @mfma_invalid_n(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x7x1 %a * %b + %c { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "attribute 'n' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {4, 16, 32}");
    err::<amdgpu::MFMAOp>(r#"func.func @mfma_invalid_k(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x3 %a * %b + %c { abid = 0 : i32, cbsz = 0 : i32 } blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "attribute 'k' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {1, 2, 4, 8, 16, 32, 64, 128}");
    err::<amdgpu::MFMAOp>(r#"func.func @mfma_invalid_blocks(%a: f32, %b: f32, %c: vector<32xf32>) -> vector<32xf32> {
%d = amdgpu.mfma 32x32x1 %a * %b + %c { blocks = 7 : i32, abid = 0 : i32, cbsz = 0 : i32 } blgp = none : f32, f32, vector<32xf32>
func.return %d : vector<32xf32>
}"#, "attribute 'blocks' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {1, 2, 4, 16}");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_f16_i32(%arg0 : vector<16xf16>, %arg1 : vector<8xi32>) -> vector<8xi32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 : vector<16xf16>, vector<16xf16>, vector<8xi32>
func.return %0 : vector<8xi32>
}"#, "expected int sources with int destination");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_i16_f32(%arg0 : vector<16xi8>, %arg1 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 : vector<16xi8>, vector<16xi8>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "expected float sources with float destination");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_wrong_n_dim(%arg0 : vector<16xi8>, %arg1 : vector<8xi32>) -> vector<8xi32> {
%0 = amdgpu.wmma 16x32x16 %arg0 * %arg0 + %arg1 : vector<16xi8>, vector<16xi8>, vector<8xi32>
func.return %0 : vector<8xi32>
}"#, "attribute 'n' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {16}");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_wrong_k_dim(%arg0 : vector<16xi8>, %arg1 : vector<8xi32>) -> vector<8xi32> {
%0 = amdgpu.wmma 16x16x24 %arg0 * %arg0 + %arg1 : vector<16xi8>, vector<16xi8>, vector<8xi32>
func.return %0 : vector<8xi32>
}"#, "attribute 'k' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {4, 16, 32, 64, 128}");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_source_length_mismatch(%arg0 : vector<8xf16>, %arg1 : vector<16xf16>, %arg2 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg1 + %arg2 : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "source vectors have different lengths");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_mismatched_float_types(%arg0 : vector<8xf16>, %arg1 : vector<8xbf16>, %arg2 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg1 + %arg2 : vector<8xf16>, vector<8xbf16>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "source element types must match (except for fp8/bf8)");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_mismatched_int_types(%arg0 : vector<8xi8>, %arg1 : vector<8xi4>, %arg2 : vector<8xi32>) -> vector<8xi32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg1 + %arg2 : vector<8xi8>, vector<8xi4>, vector<8xi32>
func.return %0 : vector<8xi32>
}"#, "source element types must match (except for fp8/bf8)");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_clamp_float(%arg0 : vector<8xf16>, %arg1 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 {clamp} : vector<8xf16>, vector<8xf16>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "clamp flag is not supported for float types");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_unsignedA_float(%arg0 : vector<8xf16>, %arg1 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 {unsignedA} : vector<8xf16>, vector<8xf16>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "unsigned flags are not supported for float types");
    err::<amdgpu::WMMAOp>(r#"func.func @wmma_unsignedB_float(%arg0 : vector<8xf16>, %arg1 : vector<8xf32>) -> vector<8xf32> {
%0 = amdgpu.wmma 16x16x16 %arg0 * %arg0 + %arg1 {unsignedB} : vector<8xf16>, vector<8xf16>, vector<8xf32>
func.return %0 : vector<8xf32>
}"#, "unsigned flags are not supported for float types");
    err::<amdgpu::FatRawBufferCastOp>(r#"func.func @fat_raw_buffer_cast_stripped_offset(%m: memref<8xi32, strided<[1], offset: ?>, #gpu.address_space<global>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
%ret = amdgpu.fat_raw_buffer_cast %m : memref<8xi32, strided<[1], offset: ?>, #gpu.address_space<global>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
func.return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}"#, "expected result type to be 'memref<8xi32, strided<[1], offset: ?>, #amdgpu.address_space<fat_raw_buffer>>' but got 'memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>'");
    err::<amdgpu::FatRawBufferCastOp>(r#"func.func @fat_raw_buffer_cast_wrong_as(%m: memref<8xi32>) -> memref<8xi32, #amdgpu.address_space<buffer_rsrc>> {
%ret = amdgpu.fat_raw_buffer_cast %m : memref<8xi32> to memref<8xi32, #amdgpu.address_space<buffer_rsrc>>
return %ret : memref<8xi32, #amdgpu.address_space<buffer_rsrc>>
}"#, "expected result type to be 'memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>' but got 'memref<8xi32, #amdgpu.address_space<buffer_rsrc>>'");
    err::<amdgpu::FatRawBufferCastOp>(r#"func.func @fat_raw_buffer_cast_stripping_offset_affine_map(%m: memref<8xi32, affine_map<(d0)[s0] -> (d0 + s0)>>) -> memref<8xi32, #amdgpu.address_space<fat_raw_buffer>> {
%ret = amdgpu.fat_raw_buffer_cast %m resetOffset : memref<8xi32, affine_map<(d0)[s0] -> (d0 + s0)>> to memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
func.return %ret : memref<8xi32, #amdgpu.address_space<fat_raw_buffer>>
}"#, "source type 'memref<8xi32, affine_map<(d0)[s0] -> (d0 + s0)>>' can't have its offset reset");
    err::<amdgpu::RawBufferLoadOp>(r#"func.func @raw_buffer_load_wrong_num_indices(%src: memref<4x4xf32>, %idx: i32) -> f32 {
%0 = amdgpu.raw_buffer_load %src[%idx] : memref<4x4xf32>, i32 -> f32
func.return %0 : f32
}"#, "expected 2 buffer indices, got 1");
    err::<amdgpu::SwizzleBitModeOp>(r#"func.func @swizzle_invalid_type(%arg0 : si32) -> si32 {
%0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : si32
func.return %0 : si32
}"#, "operand #0 must be Integer or Float or fixed-length vector of Integer or Float values of ranks 1");
    err::<amdgpu::SwizzleBitModeOp>(r#"func.func @swizzle_scalable_vec(%arg0 : vector<[4]xf32>) -> vector<[4]xf32> {
%0 = amdgpu.swizzle_bitmode %arg0 1 2 4 : vector<[4]xf32>
func.return %0 : vector<[4]xf32>
}"#, "operand #0 must be Integer or Float or fixed-length vector of Integer or Float values of ranks 1");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_addrspace(%idx1 : index, %idx2 : index, %mem : memref<128x32xf16, 1>) -> vector<4xf16> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xf16, 1> -> vector<4xf16>
func.return %0 : vector<4xf16>
}"#, "source memory address space must be Workgroup");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_addrspace(%idx1 : index, %idx2 : index, %mem : memref<128x32xf16, 1>) -> vector<4xf16> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xf16, 1> -> vector<4xf16>
func.return %0 : vector<4xf16>
}"#, "source memory address space must be Workgroup");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_elem_f32(%idx1 : index, %idx2 : index, %mem : memref<128x32xf32, 3>) -> vector<4xf32> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xf32, 3> -> vector<4xf32>
func.return %0 : vector<4xf32>
}"#, "Unsupported element type size for transpose load: 32 bits");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_vector_size_f16(%idx1 : index, %idx2 : index, %mem : memref<128x32xf16, 3>) -> vector<2xf16> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xf16, 3> -> vector<2xf16>
func.return %0 : vector<2xf16>
}"#, "Transferring type size mismatch: expected num of elements: 4 or 8");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_vector_size_i4(%idx1 : index, %idx2 : index, %mem : memref<128x32xi4, 3>) -> vector<20xi4> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xi4, 3> -> vector<20xi4>
func.return %0 : vector<20xi4>
}"#, "Transferring type size mismatch: expected num of elements: 16");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_vector_size_i8(%idx1 : index, %idx2 : index, %mem : memref<128x32xi8, 3>) -> vector<20xi8> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xi8, 3> -> vector<20xi8>
func.return %0 : vector<20xi8>
}"#, "Transferring type size mismatch: expected num of elements: 8");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_vector_size_i8(%idx1 : index, %idx2 : index, %mem : memref<128x32xi6, 3>) -> vector<8xi6> {
%0 = amdgpu.transpose_load %mem[%idx1, %idx2] : memref<128x32xi6, 3> -> vector<8xi6>
func.return %0 : vector<8xi6>
}"#, "Transferring type size mismatch: expected num of elements: 16");
    err::<amdgpu::TransposeLoadOp>(r#"func.func @transpose_load_wrong_num_indices(%idx : index, %mem : memref<128x32xf16, #gpu.address_space<workgroup>>) -> vector<4xf16> {
%0 = amdgpu.transpose_load %mem[%idx] : memref<128x32xf16, #gpu.address_space<workgroup>> -> vector<4xf16>
func.return %0 : vector<4xf16>
}"#, "expected 2 source indices, got 1");
    err::<amdgpu::GlobalTransposeLoadOp>(r#"func.func @global_transpose_load_wrong_addrspace(%i : index, %j : index,
%src : memref<128x256xf16, 3>) -> vector<8xf16> {
%0 = amdgpu.global_transpose_load %src[%i, %j]
: memref<128x256xf16, 3> -> vector<8xf16>
func.return %0 : vector<8xf16>
}"#, "source memory address space must be Global");
    err::<amdgpu::GlobalTransposeLoadOp>(r#"func.func @global_transpose_load_flat_addrspace(%i : index, %j : index,
%src : memref<128x256xf16>) -> vector<8xf16> {
%0 = amdgpu.global_transpose_load %src[%i, %j]
: memref<128x256xf16> -> vector<8xf16>
func.return %0 : vector<8xf16>
}"#, "source memory address space must be Global");
    err::<amdgpu::GlobalTransposeLoadOp>(r#"func.func @global_transpose_load_integer_flat_addrspace(%i : index,
%j : index, %src : memref<128x256xf16, 0>) -> vector<8xf16> {
%0 = amdgpu.global_transpose_load %src[%i, %j]
: memref<128x256xf16, 0> -> vector<8xf16>
func.return %0 : vector<8xf16>
}"#, "source memory address space must be Global");
    err::<amdgpu::GlobalTransposeLoadOp>(r#"func.func @global_transpose_load_wrong_num_indices(%idx : index, %mem : memref<128x32xf16, #gpu.address_space<global>>) -> vector<8xf16> {
%0 = amdgpu.global_transpose_load %mem[%idx] : memref<128x32xf16, #gpu.address_space<global>> -> vector<8xf16>
func.return %0 : vector<8xf16>
}"#, "expected 2 source indices, got 1");
    err::<amdgpu::GatherToLDSOp>(r#"func.func @gather_to_lds_non_lds(%idx1 : index, %mem1 : memref<32xf16>, %mem2 : memref<32xf16>) {
amdgpu.gather_to_lds %mem1[%idx1], %mem2[%idx1] : vector<2xf16>, memref<32xf16>, memref<32xf16>
func.return
}"#, "destination memory address space must be Workgroup");
    err::<amdgpu::GatherToLDSOp>(r#"func.func @gather_to_lds_non_lds(%idx1 : index, %mem1 : memref<32xf16>, %mem2 : memref<32xf16, strided<[?]>, #gpu.address_space<workgroup>>) {
amdgpu.gather_to_lds %mem1[%idx1], %mem2[%idx1] : vector<2xf16>, memref<32xf16>, memref<32xf16, strided<[?]>, #gpu.address_space<workgroup>>
func.return
}"#, "destination type inner most dim must be contiguous");
    err::<amdgpu::GatherToLDSOp>(r#"func.func @gather_to_lds_wrong_num_indices(%idx : index,
%src : memref<32x32xf16, #gpu.address_space<global>>,
%dst : memref<32x32xf16, #gpu.address_space<workgroup>>) {
amdgpu.gather_to_lds %src[%idx], %dst[%idx, %idx] : vector<2xf16>, memref<32x32xf16, #gpu.address_space<global>>, memref<32x32xf16, #gpu.address_space<workgroup>>
func.return
}"#, "expected 2 source indices, got 1");
    err::<amdgpu::GatherToLDSOp>(r#"func.func @gather_to_lds_bad_integer_address_space(%idx : index,
%src : memref<32xf16, 8>,
%dst : memref<32xf16, #gpu.address_space<workgroup>>) {
amdgpu.gather_to_lds %src[%idx], %dst[%idx] : vector<2xf16>, memref<32xf16, 8>, memref<32xf16, #gpu.address_space<workgroup>>
func.return
}"#, "source memory address space must be global or fat raw buffer");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_non_lds(%idx1 : index,
%mem1 : memref<32xf32, #gpu.address_space<global>>,
%mem2 : memref<32xf32>) {
amdgpu.global_load_async_to_lds %mem1[%idx1], %mem2[%idx1]
: f32, memref<32xf32, #gpu.address_space<global>>, memref<32xf32>
func.return
}"#, "destination memory address space must be Workgroup");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_bad_size_16bit(%idx1 : index,
%mem1 : memref<32xf16, #gpu.address_space<global>>,
%mem2 : memref<32xf16, #gpu.address_space<workgroup>>) {
amdgpu.global_load_async_to_lds %mem1[%idx1], %mem2[%idx1]
: f16, memref<32xf16, #gpu.address_space<global>>,
memref<32xf16, #gpu.address_space<workgroup>>
func.return
}"#, "transfer type size must be 8, 32, 64, or 128 bits");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_src_not_global(%idx1 : index,
%mem1 : memref<32xf32, #gpu.address_space<workgroup>>,
%mem2 : memref<32xf32, #gpu.address_space<workgroup>>) {
amdgpu.global_load_async_to_lds %mem1[%idx1], %mem2[%idx1]
: f32, memref<32xf32, #gpu.address_space<workgroup>>,
memref<32xf32, #gpu.address_space<workgroup>>
func.return
}"#, "source memory address space must be global");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_src_flat(%idx1 : index,
%mem1 : memref<32xf32>,
%mem2 : memref<32xf32, #gpu.address_space<workgroup>>) {
amdgpu.global_load_async_to_lds %mem1[%idx1], %mem2[%idx1]
: f32, memref<32xf32>,
memref<32xf32, #gpu.address_space<workgroup>>
func.return
}"#, "source memory address space must be global");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_src_integer_flat(%idx1 : index,
%mem1 : memref<32xf32, 0>,
%mem2 : memref<32xf32, #gpu.address_space<workgroup>>) {
amdgpu.global_load_async_to_lds %mem1[%idx1], %mem2[%idx1]
: f32, memref<32xf32, 0>,
memref<32xf32, #gpu.address_space<workgroup>>
func.return
}"#, "source memory address space must be global");
    err::<amdgpu::GlobalLoadAsyncToLDSOp>(r#"func.func @global_load_async_to_lds_wrong_num_indices(%idx : index,
%src : memref<32x32xf32, #gpu.address_space<global>>,
%dst : memref<32x32xf32, #gpu.address_space<workgroup>>) {
amdgpu.global_load_async_to_lds %src[%idx, %idx], %dst[%idx]
: f32, memref<32x32xf32, #gpu.address_space<global>>,
memref<32x32xf32, #gpu.address_space<workgroup>>
func.return
}"#, "expected 2 destination indices, got 1");
    err::<amdgpu::ScaledMFMAOp>(r#"func.func @scaled_mfma_invalid_m(%arg0 : vector<4xf8E8M0FNU>, %arg1 : vector<32xf4E2M1FN>, %arg2 : vector<16xf32>) -> vector<16xf32> {
%0 = amdgpu.scaled_mfma 8x32x64 (%arg0[0] * %arg1) * (%arg0[1] * %arg1) + %arg2 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<16xf32>
func.return %0 : vector<16xf32>
}"#, "attribute 'm' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {16, 32}");
    err::<amdgpu::ScaledMFMAOp>(r#"func.func @scaled_mfma_invalid_n(%arg0 : vector<4xf8E8M0FNU>, %arg1 : vector<32xf4E2M1FN>, %arg2 : vector<16xf32>) -> vector<16xf32> {
%0 = amdgpu.scaled_mfma 32x8x64 (%arg0[0] * %arg1) * (%arg0[1] * %arg1) + %arg2 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<16xf32>
func.return %0 : vector<16xf32>
}"#, "attribute 'n' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {16, 32}");
    err::<amdgpu::ScaledMFMAOp>(r#"func.func @scaled_mfma_invalid_k(%arg0 : vector<4xf8E8M0FNU>, %arg1 : vector<32xf4E2M1FN>, %arg2 : vector<16xf32>) -> vector<16xf32> {
%0 = amdgpu.scaled_mfma 32x32x32 (%arg0[0] * %arg1) * (%arg0[1] * %arg1) + %arg2 : vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<4xf8E8M0FNU>, vector<32xf4E2M1FN>, vector<16xf32>
func.return %0 : vector<16xf32>
}"#, "attribute 'k' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {64, 128}");
    err::<amdgpu::MakeDmaBaseOp>(r#"func.func @make_dma_base_invalid_addressspace(%idx: index, %mem: memref<8xi32>) {
amdgpu.make_dma_base %mem[%idx], %mem[%idx] : memref<8xi32>, memref<8xi32> -> !amdgpu.tdm_base<i32>
}"#, "lds memref must have workgroup address space attribute.");
    err::<amdgpu::MakeDmaBaseOp>(r#"func.func @make_dma_base_invalid_addressspace(%idx: index, %smem : memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_dma_base %smem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<workgroup>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeDmaBaseOp>(r#"func.func @make_dma_base_flat_global_addressspace(%idx: index,
%mem: memref<8xi32>,
%smem: memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi32>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeDmaBaseOp>(r#"func.func @make_dma_base_integer_flat_global_addressspace(%idx: index,
%mem: memref<8xi32, 0>,
%smem: memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, 0>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeGatherDmaBaseOp>(r#"func.func @make_gather_dma_base_invalid_addressspace(%idx: index, %mem: memref<8xi32>) {
amdgpu.make_gather_dma_base %mem[%idx], %mem[%idx] : memref<8xi32>, memref<8xi32> -> !amdgpu.tdm_gather_base<i32, i16>
return
}"#, "lds memref must have workgroup address space attribute.");
    err::<amdgpu::MakeGatherDmaBaseOp>(r#"func.func @make_gather_dma_base_invalid_addressspace(%idx: index, %smem : memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_gather_dma_base %smem[%idx], %smem[%idx] : memref<8xi32, #gpu.address_space<workgroup>>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeGatherDmaBaseOp>(r#"func.func @make_gather_dma_base_flat_global_addressspace(%idx: index,
%mem: memref<8xi32>,
%smem: memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_gather_dma_base %mem[%idx], %smem[%idx] : memref<8xi32>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeGatherDmaBaseOp>(r#"func.func @make_gather_dma_base_integer_flat_global_addressspace(%idx: index,
%mem: memref<8xi32, 0>,
%smem: memref<8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_gather_dma_base %mem[%idx], %smem[%idx] : memref<8xi32, 0>, memref<8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
return
}"#, "global memref must have global address space attribute.");
    err::<amdgpu::MakeDmaBaseOp>(r#"func.func @make_dma_base_wrong_num_indices(%idx: index,
%global: memref<8x8xi32, #gpu.address_space<global>>,
%lds: memref<8x8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_dma_base %global[%idx], %lds[%idx, %idx] : memref<8x8xi32, #gpu.address_space<global>>, memref<8x8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_base<i32>
return
}"#, "expected 2 global indices, got 1");
    err::<amdgpu::MakeGatherDmaBaseOp>(r#"func.func @make_gather_dma_base_wrong_num_indices(%idx: index,
%global: memref<8x8xi32, #gpu.address_space<global>>,
%lds: memref<8x8xi32, #gpu.address_space<workgroup>>) {
amdgpu.make_gather_dma_base %global[%idx, %idx], %lds[%idx] : memref<8x8xi32, #gpu.address_space<global>>, memref<8x8xi32, #gpu.address_space<workgroup>> -> !amdgpu.tdm_gather_base<i32, i16>
return
}"#, "expected 2 lds indices, got 1");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_base_invalid_barrier(%base: !amdgpu.tdm_base<i32>, %barrier: memref<8x!amdgpu.ds_barrier_state>, %idx: index) {
amdgpu.make_dma_descriptor %base globalSize [64, 64] globalStride [64, 1] sharedSize [64, 64] atomicBarrier(%barrier[%idx] : memref<8x!amdgpu.ds_barrier_state>) : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
return
}"#, "atomic barrier address must be in LDS.");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_barrier_wrong_num_indices(%base: !amdgpu.tdm_base<i32>,
%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index) {
amdgpu.make_dma_descriptor %base
globalSize [64, 64] globalStride [64, 1] sharedSize [64, 64]
atomicBarrier(%barrier[%idx] : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>)
: !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
return
}"#, "expected 2 atomic barrier indices, got 1");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_barrier_indices_without_address(
%base: !amdgpu.tdm_base<i32>, %idx: index) {
%0 = "amdgpu.make_dma_descriptor"(%base, %idx) <{
global_static_sizes = array<i64: 64, 64>,
global_static_strides = array<i64: 64, 1>,
operandSegmentSizes = array<i32: 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>,
shared_static_sizes = array<i64: 64, 64>
}> : (!amdgpu.tdm_base<i32>, index) -> !amdgpu.tdm_descriptor
return
}"#, "atomic barrier indices require an atomic barrier address");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_invalid_empty_strides(%base: !amdgpu.tdm_base<i32>) {
amdgpu.make_dma_descriptor %base globalSize [0, 1] globalStride [] sharedSize [1, 0] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
func.return
}"#, "strides must not be empty.");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_invalid_innermost_stride(%base: !amdgpu.tdm_base<i32>) {
amdgpu.make_dma_descriptor %base globalSize [2, 2] globalStride [1, 2] sharedSize [1, 0] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
func.return
}"#, "strides for the innermost dimension must be 1.");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_invalid_size_and_stride_sizes(%base: !amdgpu.tdm_base<i32>) {
amdgpu.make_dma_descriptor %base globalSize [1, 1, 1] globalStride [1, 1] sharedSize [1, 0] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
func.return
}"#, "strides and sizes must have same rank.");
    err::<amdgpu::MakeDmaDescriptorOp>(r#"func.func @make_dma_descriptor_invalid_shared_and_global_rank(%base: !amdgpu.tdm_base<i32>) {
amdgpu.make_dma_descriptor %base globalSize [4, 4] globalStride [1, 1] sharedSize [1, 2, 3] : !amdgpu.tdm_base<i32> -> !amdgpu.tdm_descriptor
func.return
}"#, "tensor must have same rank as tile.");
    err::<amdgpu::MakeGatherDmaDescriptorOp>(r#"func.func @make_gather_dma_descriptor_invalid_index_types(%base: !amdgpu.tdm_gather_base<i32, i16>, %indices: vector<8xi32>) {
amdgpu.make_gather_dma_descriptor %base[%indices] globalSize [4, 4] globalStride [1, 1] sharedSize [1, 2] : !amdgpu.tdm_gather_base<i32, i16>, vector<8xi32> -> !amdgpu.tdm_descriptor
func.return
}"#, "indices' element type must match base's element type.");
    err::<amdgpu::MakeGatherDmaDescriptorOp>(r#"func.func @make_gather_dma_descriptor_barrier_wrong_num_indices(%base: !amdgpu.tdm_gather_base<i32, i16>,
%indices: vector<8xi16>,
%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index) {
amdgpu.make_gather_dma_descriptor %base[%indices]
globalSize [4, 4] globalStride [4, 1] sharedSize [1, 2]
atomicBarrier(%barrier[%idx] : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>)
: !amdgpu.tdm_gather_base<i32, i16>, vector<8xi16> -> !amdgpu.tdm_descriptor
func.return
}"#, "expected 2 atomic barrier indices, got 1");
    err::<amdgpu::MakeGatherDmaDescriptorOp>(r#"func.func @make_gather_dma_descriptor_barrier_indices_without_address(
%base: !amdgpu.tdm_gather_base<i32, i16>, %indices: vector<8xi16>,
%idx: index) {
%0 = "amdgpu.make_gather_dma_descriptor"(%base, %indices, %idx) <{
global_static_sizes = array<i64: 4, 4>,
global_static_strides = array<i64: 4, 1>,
operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>,
shared_static_sizes = array<i64: 1, 2>
}> : (!amdgpu.tdm_gather_base<i32, i16>, vector<8xi16>, index) -> !amdgpu.tdm_descriptor
func.return
}"#, "atomic barrier indices require an atomic barrier address");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_dense_not_double_sparse(%a: vector<4xf16>, %b: vector<4xf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<4xf16>, vector<4xf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "operand #1 must be vector of 16-bit float values of length 8/16 or vector of bfloat16 type values of length 8/16 or vector of 8-bit signless integer values of length 16/32 or vector of f8E4M3FN type or f8E5M2 type values of length 16/32 or vector of f8E4M3FNUZ type or f8E5M2FNUZ type values of length 16/32, but got 'vector<4xf16>'");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_mismatched_source_types(%a: vector<4xf16>, %b: vector<8xbf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<4xf16>, vector<8xbf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "expected source operands to have the same element type");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_abid_invalid_for_8bit(%a: vector<8xi8>, %b: vector<16xi8>, %c: vector<4xi32>, %idx: vector<2xi16>) -> vector<4xi32> {
%d = amdgpu.sparse_mfma 16x16x64 %a * %b + %c sparse(%idx : vector<2xi16>) { abid = 2 : i32, cbsz = 0 : i32 } : vector<8xi8>, vector<16xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "ABID must be in [0, 1] for this variant");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_abid_invalid_for_16bit(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) { abid = 4 : i32, cbsz = 0 : i32 } : vector<4xf16>, vector<8xf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "ABID must be in [0, 3] for this variant");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_abid_invalid_for_gfx950_16bit(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<4xf32>, %idx: vector<2xi16>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x64 %a * %b + %c sparse(%idx : vector<2xi16>) { abid = 2 : i32, cbsz = 0 : i32 } : vector<8xf16>, vector<16xf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "ABID must be in [0, 1] for this variant");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_gfx950_8bit_nonzero_cbsz(%a: vector<16xi8>, %b: vector<32xi8>, %c: vector<4xi32>, %idx: i32) -> vector<4xi32> {
%d = amdgpu.sparse_mfma 16x16x128 %a * %b + %c sparse(%idx : i32) { abid = 0 : i32, cbsz = 1 : i32 } : vector<16xi8>, vector<32xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "CBSZ must be 0 for this variant (field is ignored by hardware)");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_gfx950_8bit_nonzero_abid(%a: vector<16xi8>, %b: vector<32xi8>, %c: vector<4xi32>, %idx: i32) -> vector<4xi32> {
%d = amdgpu.sparse_mfma 16x16x128 %a * %b + %c sparse(%idx : i32) { abid = 1 : i32, cbsz = 0 : i32 } : vector<16xi8>, vector<32xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "ABID must be 0 for this variant (field is ignored by hardware)");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_idx_type_for_gfx950_8bit(%a: vector<16xi8>, %b: vector<32xi8>, %c: vector<4xi32>, %idx: vector<2xi16>) -> vector<4xi32> {
%d = amdgpu.sparse_mfma 16x16x128 %a * %b + %c sparse(%idx : vector<2xi16>) : vector<16xi8>, vector<32xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "expected i32 sparse indices for this variant (no internal set structure), but got 'vector<2xi16>'");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_idx_type_for_8bit(%a: vector<8xi8>, %b: vector<16xi8>, %c: vector<4xi32>, %idx: vector<4xi8>) -> vector<4xi32> {
%d = amdgpu.sparse_mfma 16x16x64 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xi8>, vector<16xi8>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "expected vector<2xi16> sparse indices for this variant, but got 'vector<4xi8>'");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_idx_type_for_16bit(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<4xf32>, %idx: vector<2xi16>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x32 %a * %b + %c sparse(%idx : vector<2xi16>) : vector<4xf16>, vector<8xf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "expected vector<4xi8> sparse indices for this variant, but got 'vector<2xi16>'");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_idx_type_for_gfx950_16bit(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<4xf32>, %idx: vector<4xi8>) -> vector<4xf32> {
%d = amdgpu.sparse_mfma 16x16x64 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xf16>, vector<4xf32>
func.return %d : vector<4xf32>
}"#, "expected vector<2xi16> sparse indices for this variant, but got 'vector<4xi8>'");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_source_count(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<16xf32>, %idx: vector<2xi16>) -> vector<16xf32> {
%d = amdgpu.sparse_mfma 32x32x32 %a * %b + %c sparse(%idx : vector<2xi16>) : vector<4xf16>, vector<8xf16>, vector<16xf32>
func.return %d : vector<16xf32>
}"#, "expected 16 source values for this operation but got 8");
    err::<amdgpu::SparseMFMAOp>(r#"func.func @sparse_mfma_wrong_dest_count(%a: vector<4xf16>, %b: vector<8xf16>, %c: vector<16xf32>, %idx: vector<4xi8>) -> vector<16xf32> {
%d = amdgpu.sparse_mfma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<4xf16>, vector<8xf16>, vector<16xf32>
func.return %d : vector<16xf32>
}"#, "expected 4 result values for this operation but got 16");
    err::<amdgpu::DPPOp>(r#"func.func @dpp_rejects_scalable(%a: vector<[16]x[16]xi8>, %b: vector<[16]x[16]xi8>) {
%0 = amdgpu.dpp %a %b row_shl(1 : i32) : vector<[16]x[16]xi8>
func.return
}"#, "fixed-length vector of integer or float with element bitwidth <= 64 values of ranks 1");
    err::<amdgpu::DsBarrierInitOp>(r#"func.func @ds_barrier_init_non_workgroup(%barrier: memref<!amdgpu.ds_barrier_state>, %participants: i32) {
amdgpu.ds_barrier_init %barrier[], %participants : memref<!amdgpu.ds_barrier_state>, i32
func.return
}"#, "barrier must be in workgroup (LDS) memory");
    err::<amdgpu::DsBarrierInitOp>(r#"func.func @ds_barrier_init_wrong_num_indices(%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index, %participants: i32) {
amdgpu.ds_barrier_init %barrier[%idx], %participants : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i32
func.return
}"#, "expected 2 barrier indices, got 1");
    err::<amdgpu::DsBarrierPollStateOp>(r#"func.func @ds_barrier_poll_state_non_workgroup(%barrier: memref<!amdgpu.ds_barrier_state, #gpu.address_space<global>>) -> !amdgpu.ds_barrier_state {
%state = amdgpu.ds_barrier_poll_state %barrier[] : memref<!amdgpu.ds_barrier_state, #gpu.address_space<global>> -> !amdgpu.ds_barrier_state
func.return %state : !amdgpu.ds_barrier_state
}"#, "barrier must be in workgroup (LDS) memory");
    err::<amdgpu::DsBarrierPollStateOp>(r#"func.func @ds_barrier_poll_state_wrong_num_indices(%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index) -> !amdgpu.ds_barrier_state {
%state = amdgpu.ds_barrier_poll_state %barrier[%idx] : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>> -> !amdgpu.ds_barrier_state
func.return %state : !amdgpu.ds_barrier_state
}"#, "expected 2 barrier indices, got 1");
    err::<amdgpu::DsAsyncBarrierArriveOp>(r#"func.func @ds_async_barrier_arrive_wrong_num_indices(%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index) {
amdgpu.ds_async_barrier_arrive %barrier[%idx] : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>
func.return
}"#, "expected 2 barrier indices, got 1");
    err::<amdgpu::DsBarrierArriveOp>(r#"func.func @ds_barrier_arrive_non_workgroup(%barrier: memref<!amdgpu.ds_barrier_state, #amdgpu.address_space<fat_raw_buffer>>, %count: i64) -> !amdgpu.ds_barrier_state {
%old_state = amdgpu.ds_barrier_arrive %barrier[], %count : memref<!amdgpu.ds_barrier_state, #amdgpu.address_space<fat_raw_buffer>>, i64 -> !amdgpu.ds_barrier_state
func.return %old_state : !amdgpu.ds_barrier_state
}"#, "barrier must be in workgroup (LDS) memory");
    err::<amdgpu::DsBarrierArriveOp>(r#"func.func @ds_barrier_arrive_wrong_num_indices(%barrier: memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>,
%idx: index, %count: i64) -> !amdgpu.ds_barrier_state {
%old_state = amdgpu.ds_barrier_arrive %barrier[%idx], %count : memref<8x8x!amdgpu.ds_barrier_state, #gpu.address_space<workgroup>>, i64 -> !amdgpu.ds_barrier_state
func.return %old_state : !amdgpu.ds_barrier_state
}"#, "expected 2 barrier indices, got 1");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_m(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 32x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "attribute 'm' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {16}");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_n(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x32x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "attribute 'n' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {16}");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_k(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x16 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "attribute 'k' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {32, 64, 128}");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_dense_not_double_sparse(%a: vector<8xf16>, %b: vector<8xf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<8xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "expected dense source operand to have exactly double the number of elements of the sparse source operand");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_dense_too_many_elements(%a: vector<8xf16>, %b: vector<32xf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<32xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "expected dense source operand to have exactly double the number of elements of the sparse source operand");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_mismatched_element_types(%a: vector<8xf16>, %b: vector<16xbf16>, %c: vector<8xf32>, %idx: vector<4xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xbf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "expected source operands to have the same element type");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_mismatched_integer_types(%a: vector<8xi8>, %b: vector<16xi4>, %c: vector<8xi32>, %idx: vector<4xi8>) -> vector<8xi32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xi8>, vector<16xi4>, vector<8xi32>
func.return %d : vector<8xi32>
}"#, "expected source operands to have the same element type");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_sparse_idx_type(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<8xf32>, %idx: vector<2xi16>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<2xi16>) : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "operand #3 must be fixed-length vector of 8-bit signless integer values of length 4, but got 'vector<2xi16>'");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_sparse_idx_length(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<8xf32>, %idx: vector<8xi8>) -> vector<8xf32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<8xi8>) : vector<8xf16>, vector<16xf16>, vector<8xf32>
func.return %d : vector<8xf32>
}"#, "operand #3 must be fixed-length vector of 8-bit signless integer values of length 4, but got 'vector<8xi8>'");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_accumulator_type(%a: vector<8xf16>, %b: vector<16xf16>, %c: vector<4xi32>, %idx: vector<4xi8>) -> vector<4xi32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xf16>, vector<16xf16>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "source operand and destination operands must all be either integer or float types");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_wave64_i4_equal_length_wrong_k(%a: vector<8xi4>, %b: vector<8xi4>, %c: vector<4xi32>, %idx: vector<4xi8>) -> vector<4xi32> {
%d = amdgpu.sparse_wmma 16x16x64 %a * %b + %c sparse(%idx : vector<4xi8>) {wave64} : vector<8xi4>, vector<8xi4>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "expected dense source operand to have exactly double the number of elements of the sparse source operand");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_wave32_i4_should_not_have_equal_length(%a: vector<8xi4>, %b: vector<8xi4>, %c: vector<8xi32>, %idx: vector<4xi8>) -> vector<8xi32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<8xi4>, vector<8xi4>, vector<8xi32>
func.return %d : vector<8xi32>
}"#, "expected dense source operand to have exactly double the number of elements of the sparse source operand");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_invalid_output_vector_length(%a: vector<16xf16>, %b: vector<32xf16>, %c: vector<16xf32>, %idx: vector<4xi8>) -> vector<16xf32> {
%d = amdgpu.sparse_wmma 16x16x64 %a * %b + %c sparse(%idx : vector<4xi8>) : vector<16xf16>, vector<32xf16>, vector<16xf32>
func.return %d : vector<16xf32>
}"#, "expected 8 result values for this operation but got 16");
    err::<amdgpu::SparseWMMAOp>(r#"func.func @sparse_wmma_i4_requires_equal_length_wave64(%a: vector<8xi4>, %b: vector<16xi4>, %c: vector<4xi32>, %idx: vector<4xi8>) -> vector<4xi32> {
%d = amdgpu.sparse_wmma 16x16x32 %a * %b + %c sparse(%idx : vector<4xi8>) {wave64} : vector<8xi4>, vector<16xi4>, vector<4xi32>
func.return %d : vector<4xi32>
}"#, "expected dense source operand to have exactly the same the number of elements");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_no_address_space(%src: memref<64x64xf16>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] RT WGP : memref<64x64xf16>
func.return
}"#, "the source must have address space attribute");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_wrong_address_space(%src: memref<64x64xf16, #gpu.address_space<workgroup>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] RT SE : memref<64x64xf16, #gpu.address_space<workgroup>>
func.return
}"#, "the source must reside in global address space");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_wrong_num_indices(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] RT WGP speculative : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "does not support speculative prefetch in WGP scope");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_wrong_num_indices(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64) {
amdgpu.global_prefetch %src[%i] RT DEV : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "expected 2 source indices, got 1");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_nt_mode(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] NT SYS : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "does not support NT and LU modes");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_lu_mode(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] LU DEV : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "does not support NT and LU modes");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_nt_rt_not_speculative(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] NT_RT WGP : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "operates only in the speculative mode");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_rt_nt_not_speculative(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] RT_NT SE : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "operates only in the speculative mode");
    err::<amdgpu::GlobalPrefetchOp>(r#"func.func @global_prefetch_nt_ht_not_speculative(%src: memref<64x64xf16, #gpu.address_space<global>>, %i: i64, %j: i64) {
amdgpu.global_prefetch %src[%i, %j] NT_HT DEV : memref<64x64xf16, #gpu.address_space<global>>
func.return
}"#, "operates only in the speculative mode");
    err::<amdgpu::DotOp>(r#"func.func @dot_float_source_unsigned_a(%a: vector<2xf16>, %b: vector<2xf16>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c {unsignedA} : vector<2xf16>, vector<2xf16>, f32
func.return %r : f32
}"#, "unsignedA/unsignedB are only valid for integer source types");
    err::<amdgpu::DotOp>(r#"func.func @dot_float_source_unsigned_b(%a: vector<2xbf16>, %b: vector<2xbf16>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c {unsignedB} : vector<2xbf16>, vector<2xbf16>, f32
func.return %r : f32
}"#, "unsignedA/unsignedB are only valid for integer source types");
    err::<amdgpu::DotOp>(r#"func.func @dot_integer_bad_accumulator(%a: vector<4xi8>, %b: vector<4xi8>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c : vector<4xi8>, vector<4xi8>, f32
func.return %r : f32
}"#, "expected i32 accumulator for integer sources");
    err::<amdgpu::DotOp>(r#"func.func @dot_cross_float_elems(%a: vector<2xf16>, %b: vector<2xbf16>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c : vector<2xf16>, vector<2xbf16>, f32
func.return %r : f32
}"#, "expected source operands to have the same element type");
    err::<amdgpu::DotOp>(r#"func.func @dot_fp8_mixed_with_int(%a: vector<4xf8E4M3FN>, %b: vector<4xi8>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xi8>, f32
func.return %r : f32
}"#, "expected source operands to have the same element type");
    err::<amdgpu::DotOp>(r#"func.func @dot_fp8_bad_accumulator(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E4M3FN>, %c: f16) -> f16 {
%r = amdgpu.dot %a * %b + %c : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f16
func.return %r : f16
}"#, "expected f32 accumulator for fp8 sources");
    err::<amdgpu::DotOp>(r#"func.func @dot_clamp_f16_f16(%a: vector<2xf16>, %b: vector<2xf16>, %c: f16) -> f16 {
%r = amdgpu.dot %a * %b + %c {clamp} : vector<2xf16>, vector<2xf16>, f16
func.return %r : f16
}"#, "clamp is not supported for this (source, accumulator) combination");
    err::<amdgpu::DotOp>(r#"func.func @dot_clamp_bf16_bf16(%a: vector<2xbf16>, %b: vector<2xbf16>, %c: bf16) -> bf16 {
%r = amdgpu.dot %a * %b + %c {clamp} : vector<2xbf16>, vector<2xbf16>, bf16
func.return %r : bf16
}"#, "clamp is not supported for this (source, accumulator) combination");
    err::<amdgpu::DotOp>(r#"func.func @dot_clamp_fp8(%a: vector<4xf8E4M3FN>, %b: vector<4xf8E4M3FN>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c {clamp} : vector<4xf8E4M3FN>, vector<4xf8E4M3FN>, f32
func.return %r : f32
}"#, "clamp is not supported for this (source, accumulator) combination");
    err::<amdgpu::DotOp>(r#"func.func @dot_clamp_bf8(%a: vector<4xf8E5M2>, %b: vector<4xf8E5M2>, %c: f32) -> f32 {
%r = amdgpu.dot %a * %b + %c {clamp} : vector<4xf8E5M2>, vector<4xf8E5M2>, f32
func.return %r : f32
}"#, "clamp is not supported for this (source, accumulator) combination");
    err::<amdgpu::DotOp>(r#"func.func @dot_mixed_sign_i16(%a: vector<2xi16>, %b: vector<2xi16>, %c: i32) -> i32 {
%r = amdgpu.dot %a * %b + %c {unsignedA} : vector<2xi16>, vector<2xi16>, i32
func.return %r : i32
}"#, "mixed-sign dot is not supported for 16-bit integer sources");
}
