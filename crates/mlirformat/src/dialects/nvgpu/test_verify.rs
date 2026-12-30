//! nvgpu 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例与报错文字取自上游
//! `Dialect/NVGPU/invalid.mlir`、`nvgpu-truncf-invalid.mlir`、`nvgpu-extf-invalid.mlir`（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, gpu, memref, nvgpu, nvvm, vector};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(gpu::GpuDialect::all());
    d.add(nvgpu::NvgpuDialect::all());
    d.add(nvvm::NvvmDialect::all());
    d
}

/// 读入 `src`，校验全部 `T`、报第一个错（同 mlir-opt；顶层可能有多个 op，合法的同类 op 可能在前）
fn verify<T: Op + IRVerify>(src: &str) -> Result<(), String> {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let ids: alloc::vec::Vec<_> = ssa.block(ssa.cfg().top()).ops().flat_map(|t| ssa.op(t).preorder()).filter(|o| ssa.op(*o).is::<T>()).collect();
    assert!(!ids.is_empty(), "找到 op");
    ids.into_iter().try_for_each(|id| ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME)))
}

fn err<T: Op + IRVerify>(src: &str, want: &str) {
    match verify::<T>(src) {
        Err(m) => assert!(m.contains(want), "报错 {m:?} 不含 {want:?}"),
        Ok(()) => panic!("应报错：{want}"),
    }
}

#[test]
fn case_00() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_address_space_f16_x4(%arg0: memref<128x128xf16, 2>) ->  vector<4x1xf16> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf16, 2> -> vector<4x1xf16>
  return %a : vector<4x1xf16>
}"#, r#"expected nvgpu.ldmatrix srcMemref must have a memory space attribute of IntegerAttr(3) or gpu::AddressSpaceAttr(Workgroup)"#);
}

#[test]
fn case_01() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_num_elements_f16_x4(%arg0: memref<128x128xf16, 3>) ->  vector<4x1xf16> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf16, 3> -> vector<4x1xf16>
  return %a : vector<4x1xf16>
}"#, r#"expected vector register shape[1] = 2"#);
}

#[test]
fn case_02() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_num_tiles_f16_x4(%arg0: memref<128x128xf16, 3>) ->  vector<2x2xf16> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf16, 3> -> vector<2x2xf16>
  return %a : vector<2x2xf16>
}"#, r#"expected vector register shape[0] and numTiles to match"#);
}

#[test]
fn case_03() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_num_tiles_f32_x4(%arg0: memref<128x128xf32, 3>) ->  vector<4x2xf32> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf32, 3> -> vector<4x2xf32>
  return %a : vector<4x2xf32>
}"#, r#"expected vector register shape[1] = 1"#);
}

#[test]
fn case_04() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_trans_f32_x4(%arg0: memref<128x128xf32, 3>) ->  vector<4x1xf32> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = true, numTiles = 4 : i32} : memref<128x128xf32, 3> -> vector<4x1xf32>
  return %a : vector<4x1xf32>
}"#, r#"nvgpu.ldmatrix transpose works only at 16b granularity"#);
}

#[test]
fn case_05() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_trans_f32_x4(%arg0: memref<128x128xf32, 3>) ->  vector<4xf32> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf32, 3> -> vector<4xf32>
  return %a : vector<4xf32>
}"#, r#"results must be 2 dimensional vector"#);
}

#[test]
fn case_06() {
    err::<nvgpu::LdMatrixOp>(r#"func.func @ldmatrix_type_x4(%arg0: memref<128x128xf32, 3>) ->  vector<4x2xf16> {
  %c0  = arith.constant 0 : index
  %a = nvgpu.ldmatrix %arg0[%c0, %c0] {transpose = false, numTiles = 4 : i32} : memref<128x128xf32, 3> -> vector<4x2xf16>
  return %a : vector<4x2xf16>
}"#, r#"failed to verify that srcMemref and res have same element type"#);
}

#[test]
fn case_07() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k16_fp16_vector_shape_a(%arg0: vector<4x4xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x4xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"expected 256 warp-wide matrix A elements"#);
}

#[test]
fn case_08() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k16_fp16_vector_shape_b(%arg0: vector<4x2xf16>, %arg1: vector<2x4xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x2xf16>, vector<2x4xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"expected 128 warp-wide matrix B elements"#);
}

#[test]
fn case_09() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k16_fp16_vector_shape_c(%arg0: vector<4x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x4xf16>) -> vector<2x4xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x2xf16>, vector<2x2xf16>, vector<2x4xf16>) -> vector<2x4xf16>
  return %d : vector<2x4xf16>
}"#, r#"expected 128 warp-wide matrix C elements"#);
}

#[test]
fn case_10() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k16_fp16_vector_shape_a_extended(%arg0: vector<2x4xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<2x4xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"expected matrix A to be shaped (4 x 2)"#);
}

#[test]
fn case_11() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k16_fp16_tf32Enabled(%arg0: vector<4x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16], tf32Enabled} : (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"expected tf32 tensor cores only for F32 operands"#);
}

#[test]
fn case_12() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k8_fp32_vector_shape_a(%arg0: vector<4x2xf32>, %arg1: vector<2x1xf32>, %arg2: vector<2x2xf32>) -> vector<2x2xf32> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 8]} : (vector<4x2xf32>, vector<2x1xf32>, vector<2x2xf32>) -> vector<2x2xf32>
  return %d : vector<2x2xf32>
}"#, r#"expected 128 warp-wide matrix A elements"#);
}

#[test]
fn case_13() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k8_fp32_vector_shape_a_extended(%arg0: vector<1x4xf32>, %arg1: vector<2x1xf32>, %arg2: vector<2x2xf32>) -> vector<2x2xf32> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 8]} : (vector<1x4xf32>, vector<2x1xf32>, vector<2x2xf32>) -> vector<2x2xf32>
  return %d : vector<2x2xf32>
}"#, r#"expected matrix A to be shaped (4 x 1)"#);
}

#[test]
fn case_14() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m8n8k4_fp64_vector_shape_a(%arg0: vector<1x2xf64>, %arg1: vector<1x1xf64>, %arg2: vector<1x2xf64>) -> vector<1x2xf64> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [8, 8, 4]} : (vector<1x2xf64>, vector<1x1xf64>, vector<1x2xf64>) -> vector<1x2xf64>
  return %d : vector<1x2xf64>
}"#, r#"expected 32 warp-wide matrix A elements"#);
}

#[test]
fn case_15() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m8n8k4_fp64_vector_shape_c_extended(%arg0: vector<1x1xf64>, %arg1: vector<1x1xf64>, %arg2: vector<2x1xf64>) -> vector<2x1xf64> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [8, 8, 4]} : (vector<1x1xf64>, vector<1x1xf64>, vector<2x1xf64>) -> vector<2x1xf64>
  return %d : vector<2x1xf64>
}"#, r#"expected matrix C to be shaped (1 x 2)"#);
}

#[test]
fn case_16() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k32_int8_vector_shape_b(%arg0: vector<4x4xi8>, %arg1: vector<4x4xi8>, %arg2: vector<2x2xi32>) -> vector<2x2xi32> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 32]} : (vector<4x4xi8>, vector<4x4xi8>, vector<2x2xi32>) -> vector<2x2xi32>
  return %d : vector<2x2xi32>
}"#, r#"expected 256 warp-wide matrix B elements"#);
}

#[test]
fn case_17() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @m16n8k32_int32_datatype(%arg0: vector<4x4xi32>, %arg1: vector<2x4xi8>, %arg2: vector<2x2xi32>) -> vector<2x2xi32> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 32]} : (vector<4x4xi32>, vector<2x4xi8>, vector<2x2xi32>) -> vector<2x2xi32>
  return %d : vector<2x2xi32>
}"#, r#"failed to verify that matrixA and matrixB have same element type"#);
}

#[test]
fn case_18() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_memory_space(%dst : memref<16xf32>, %src : memref<16xf32>, %i : index) -> () {
  nvgpu.device_async_copy %src[%i], %dst[%i], 16 : memref<16xf32> to memref<16xf32>
  return
}"#, r#"destination memref must have a memory space attribute of IntegerAttr(3) or gpu::AddressSpaceAttr(Workgroup)"#);
}

#[test]
fn case_19() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_memref_type(%dst : memref<16xi32, 3>, %src : memref<16xf32>, %i : index) -> () {
  nvgpu.device_async_copy %src[%i], %dst[%i], 16 : memref<16xf32> to memref<16xi32, 3>
  return
}"#, r#"source and destination must have the same element type"#);
}

#[test]
fn case_20() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_num_src_indices(%dst : memref<16xf32, 3>, %src : memref<16x16xf32>, %i : index) -> () {
  nvgpu.device_async_copy %src[%i], %dst[%i], 16 : memref<16x16xf32> to memref<16xf32, 3>
  return
}"#, r#"expected 2 source indices, got 1"#);
}

#[test]
fn case_21() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_num_dst_indices(%dst : memref<16x16xf32, 3>, %src : memref<16xf32>, %i : index) -> () {
  nvgpu.device_async_copy %src[%i], %dst[%i], 16 : memref<16xf32> to memref<16x16xf32, 3>
  return
}"#, r#"expected 2 destination indices, got 1"#);
}

#[test]
fn case_22() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_num_src_stride(
  %dst : memref<200x100xf32, 3>,
  %src : memref<200x100xf32, affine_map<(d0, d1) -> (200*d0 + 2*d1)>>,
  %i : index) -> () {
  nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i], 16 :
    memref<200x100xf32, affine_map<(d0, d1) -> (200*d0 + 2*d1)>> to memref<200x100xf32, 3>
  return
}"#, r#"source memref most minor dim must have unit stride"#);
}

#[test]
fn case_23() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_num_dst_stride(
  %dst : memref<200x100xf32, affine_map<(d0, d1) -> (200*d0 + 2*d1)>, 3>,
  %src : memref<200x100xf32>,
  %i : index) -> () {
  nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i], 16 :
    memref<200x100xf32> to memref<200x100xf32, affine_map<(d0, d1) -> (200*d0 + 2*d1)>, 3>
  return
}"#, r#"destination memref most minor dim must have unit stride"#);
}

#[test]
fn case_24() {
    err::<nvgpu::MmaSparseSyncOp>(r#"func.func @mma_sp_sync_f16_16816(%arg0: vector<2x2xf16>,
                                 %arg1: vector<2x2xf16>,
                                 %arg2: vector<2x2xf16>,
                                 %arg3: vector<2xi16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 16], sparsitySelector = 42 : i32} :
       (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"sparsity selector should be 0 or 1"#);
}

#[test]
fn case_25() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_zfill_f32_align1(
  %src: memref<128x128xf32>, %dst: memref<3x16x128xf32, 3>, %i : index, %srcElements : index) {
  %0 = nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i, %i], 1, %srcElements {bypassL1} : memref<128x128xf32> to memref<3x16x128xf32, 3>
  return
}"#, r#"bypassL1 does not satify alignment for 'memref<3x16x128xf32, 3>' with destination element 1. Unset bypassL1, or set destination element to 4"#);
}

#[test]
fn case_26() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_size_invalid_f32(
  %src: memref<128x128xf32>, %dst: memref<3x16x128xf32, 3>, %i : index) {
  %0 = nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i, %i], 3: memref<128x128xf32> to memref<3x16x128xf32, 3>
  return
}"#, r#"Requested copy elements is 3 with width 32. But copy elements could be one of 1, 2, 4."#);
}

#[test]
fn case_27() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_size_invalid_f16(
  %src: memref<128x128xf16>, %dst: memref<3x16x128xf16, 3>, %i : index) {
  %0 = nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i, %i], 3: memref<128x128xf16> to memref<3x16x128xf16, 3>
  return
}"#, r#"Requested copy elements is 3 with width 16. But copy elements could be one of 2, 4, 8."#);
}

#[test]
fn case_28() {
    err::<nvgpu::DeviceAsyncCopyOp>(r#"func.func @async_cp_size_invalid_f64(
  %src: memref<128x128xf64>, %dst: memref<3x16x128xf64, 3>, %i : index) {
  %0 = nvgpu.device_async_copy %src[%i, %i], %dst[%i, %i, %i], 3: memref<128x128xf64> to memref<3x16x128xf64, 3>
  return
}"#, r#"Requested copy elements is 3 with width 64. But copy elements could be one of 1, 2."#);
}

#[test]
fn case_29() {
    err::<nvgpu::WarpgroupMmaOp>(r#"!tResult = !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
!tDescA  = !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
!tDescB  = !nvgpu.warpgroup.descriptor<tensor = memref<64x121xf16, 3>>

func.func @warpgroup_mma_wrong_input(%descA: !tDescA, %descB: !tDescB, %acc: !tResult) {
  %0 = nvgpu.warpgroup.mma %descA, %descB, %acc: !tDescA, !tDescB, !tResult -> !tResult
  return
}"#, r#"2nd dim matrix-B ( 121 ) != 2nd dim matrix-C ( 128 )"#);
}

#[test]
fn case_30() {
    err::<nvgpu::WarpgroupMmaOp>(r#"!tResult = !nvgpu.warpgroup.accumulator<fragmented = vector<128xf32>>
!tDescA  = !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
!tDescB  = !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf16, 3>>
func.func @warpgroup_mma_wrong_input(%descA: !tDescA, %descB: !tDescB, %acc: !tResult) {
  %0 = nvgpu.warpgroup.mma %descA, %descB, %acc: !tDescA, !tDescB, !tResult -> !tResult
  return
}"#, r#"has matrices A, B, C and D, they must be 2 dimensional"#);
}

#[test]
fn case_31() {
    err::<nvgpu::WarpgroupMmaOp>(r#"!tResult = !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
!tDescA  = !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
!tDescB  = !nvgpu.warpgroup.descriptor<tensor = memref<64x128xf32, 3>>
func.func @warpgroup_mma_wrong_input(%descA: !tDescA, %descB: !tDescB, %acc: !tResult) {
  %0 = nvgpu.warpgroup.mma %descA, %descB, %acc: !tDescA, !tDescB, !tResult -> !tResult
  return
}"#, r#"'f32' += 'f16' * 'f32', it is not supported."#);
}

#[test]
fn case_32() {
    err::<nvgpu::WarpgroupMmaOp>(r#"!tResult = !nvgpu.warpgroup.accumulator<fragmented = vector<128x128xf32>>
!tDescA  = !nvgpu.warpgroup.descriptor<tensor = memref<128x64xf16, 3>>
!tDescB  = !nvgpu.warpgroup.descriptor<tensor = memref<64x512xf16, 3>>
func.func @warpgroup_mma_wrong_input(%descA: !tDescA, %descB: !tDescB, %acc: !tResult) {
  %0 = nvgpu.warpgroup.mma %descA, %descB, %acc: !tDescA, !tDescB, !tResult -> !tResult
  return
}"#, r#"2nd dim matrix-B ( 512 ) != 2nd dim matrix-C ( 128 )"#);
}

#[test]
fn case_33() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>, swizzle=swizzle_32b, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_load_1(%desc: !desc, %buffer1: memref<128xf32,3>, %buffer2: memref<32x8xf32,3>, %buffer3: memref<32x32xf32>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer2 : !desc, !mbarrier -> memref<32x8xf32,3>
  nvgpu.tma.async.load %desc[%c0, %c0, %c0, %c0, %c0, %c0], %mbarrier[%c0] to %buffer2 : !desc, !mbarrier -> memref<32x8xf32,3>
  return
}"#, r#"Maximum 5 coordinates are supported."#);
}

#[test]
fn case_34() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<32x32xf32>, swizzle=swizzle_32b, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_load_2(%desc: !desc,  %buffer1: memref<128xf32,3>, %buffer2: memref<32x32xf32,3>, %buffer3: memref<32x32xf32>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer2 : !desc, !mbarrier -> memref<32x32xf32,3>
  return
}"#, r#"the tensor map descriptor has incorrect address space, it must be shared memory address space."#);
}

#[test]
fn case_35() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>, swizzle=swizzle_32b, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_load_3(%desc: !desc, %buffer1: memref<128xf32,3>, %buffer2: memref<32x32xf32,3>, %buffer3: memref<32x8xf32>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer3 : !desc, !mbarrier -> memref<32x8xf32>
  return
}"#, r#"the destination memref has incorrect address space, it must be shared memory address space"#);
}

#[test]
fn case_36() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<32x8xf32,3>, swizzle=swizzle_32b, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_load_4(%desc: !desc,  %buffer1: memref<128xf32,3>, %buffer2: memref<32x32xf32,3>, %buffer3: memref<32x32xf32>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer1 : !desc, !mbarrier -> memref<128xf32,3>
  return
}"#, r#"the shape of tensor map descriptor and memref must have same rank"#);
}

#[test]
fn case_37() {
    err::<nvgpu::TmaCreateDescriptorOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<64x128xf16,3>, swizzle=swizzle_128b, l2promo = none, oob = zero, interleave = none>
func.func @tma_generate_descriptor_incorrect_last_dim(%b0 : index, %b1 : index, %mem : memref<*xf16>) {
  %descA = nvgpu.tma.create.descriptor %mem box[%b0, %b1] : memref<*xf16> -> !desc
  return
}"#, r#"the tensormap descriptor must have last dimension of 128 bytes but it is 256 bytes"#);
}

#[test]
fn case_38() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<64x128xf32,3>, swizzle=swizzle_128b, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_generate_descriptor_incorrect_last_dim(%desc: !desc,  %buffer2: memref<64x128xf32,3>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer2 : !desc, !mbarrier -> memref<64x128xf32,3>
  return
}"#, r#"the tensormap descriptor must have last dimension of 128 bytes but it is 512 bytes"#);
}

#[test]
fn case_39() {
    err::<nvgpu::RcpOp>(r#"func.func @rcp_unsupported_rounding_0(%in : vector<16xf32>) {
  %out = nvgpu.rcp %in {rounding = #nvvm.fp_rnd_mode<rn>, approx = true, ftz = true} : vector<16xf32>
}"#, r#"has a limitation. #nvvm.fp_rnd_mode<rn> is not supported yet."#);
}

#[test]
fn case_40() {
    err::<nvgpu::RcpOp>(r#"func.func @rcp_unsupported_rounding_1(%in : vector<16xf32>) {
  %out = nvgpu.rcp %in {ftz = true} : vector<16xf32>
}"#, r#"has a limitation. non-approx or non-ftz is not supported yet."#);
}

#[test]
fn case_41() {
    err::<nvgpu::RcpOp>(r#"func.func @rcp_unsupported_ftz(%in : vector<16xf32>) {
  %out = nvgpu.rcp %in {approx = true} : vector<16xf32>
}"#, r#"has a limitation. non-approx or non-ftz is not supported yet."#);
}

#[test]
fn case_42() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @check_matrixA_dim(%arg0: vector<16xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<16xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"matrixA must be 2 dimensional vector"#);
}

#[test]
fn case_43() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @check_matrixB_dim(%arg0: vector<4x4xf16>, %arg1: vector<4xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x4xf16>, vector<4xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"matrixB must be 2 dimensional vector"#);
}

#[test]
fn case_44() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @check_matrixC_dim(%arg0: vector<4x4xf16>, %arg1: vector<2x2xf16>, %arg2: vector<4xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16]} : (vector<4x4xf16>, vector<2x2xf16>, vector<4xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"matrixC must be 2 dimensional vector"#);
}

#[test]
fn case_45() {
    err::<nvgpu::TmaAsyncLoadOp>(r#"!desc = !nvgpu.tensormap.descriptor<tensor = memref<32x8xi8,3>, swizzle=none, l2promo = none, oob = zero, interleave = none>
!mbarrier = !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
func.func @tma_last_dim_bytes(%desc: !desc, %buffer: memref<32x8xi8,3>, %mbarrier: !mbarrier) {
  %c0 = arith.constant 0 : index
  nvgpu.tma.async.load %desc[%c0, %c0], %mbarrier[%c0] to %buffer : !desc, !mbarrier -> memref<32x8xi8,3>
  return
}"#, r#"the bytes in the last dimension of the tensor map must be a multiple of 16"#);
}

#[test]
fn case_46() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @mma_sync_invalid_shape_2_elements(%arg0: vector<4x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8]} : (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"mmaShape must have exactly 3 elements"#);
}

#[test]
fn case_47() {
    err::<nvgpu::MmaSyncOp>(r#"func.func @mma_sync_invalid_shape_4_elements(%arg0: vector<4x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sync (%arg0, %arg1, %arg2) {mmaShape = [16, 8, 16, 4]} : (vector<4x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"mmaShape must have exactly 3 elements"#);
}

#[test]
fn case_48() {
    err::<nvgpu::MmaSparseSyncOp>(r#"func.func @mma_sparse_sync_invalid_shape_2_elements(%arg0: vector<2x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>, %arg3: vector<2xi16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8], sparsitySelector = 0 : i32} :
       (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"mmaShape must have exactly 3 elements"#);
}

#[test]
fn case_49() {
    err::<nvgpu::MmaSparseSyncOp>(r#"func.func @mma_sparse_sync_invalid_shape_4_elements(%arg0: vector<2x2xf16>, %arg1: vector<2x2xf16>, %arg2: vector<2x2xf16>, %arg3: vector<2xi16>) -> vector<2x2xf16> {
  %d = nvgpu.mma.sp.sync(%arg0, %arg1, %arg2) metadata(%arg3) {mmaShape = [16, 8, 16, 4], sparsitySelector = 0 : i32} :
       (vector<2x2xf16>, vector<2x2xf16>, vector<2x2xf16>) -> vector<2x2xf16>
  return %d : vector<2x2xf16>
}"#, r#"mmaShape must have exactly 3 elements"#);
}

#[test]
fn case_50() {
    err::<nvgpu::WarpgroupMmaInitAccumulatorOp>(r#"func.func @warpgroup_mma_init_accumulator_invalid_m() {
  %acc = nvgpu.warpgroup.mma.init.accumulator
      -> !nvgpu.warpgroup.accumulator<fragmented = vector<65x128xf32>>
  return
}"#, r#"does not fit into warp-group level"#);
}

#[test]
fn case_51() {
    err::<nvgpu::WarpgroupMmaInitAccumulatorOp>(r#"func.func @warpgroup_mma_init_accumulator_invalid_n() {
  %acc = nvgpu.warpgroup.mma.init.accumulator
      -> !nvgpu.warpgroup.accumulator<fragmented = vector<64x121xf32>>
  return
}"#, r#"does not fit into warp-group level"#);
}

#[test]
fn case_52() {
    err::<nvgpu::WarpgroupMmaStoreOp>(r#"func.func @warpgroup_mma_store_non_f32_result(
    %acc: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf16>>,
    %dst: memref<64x128xf16, 3>) {
  nvgpu.warpgroup.mma.store %acc, %dst :
      !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf16>>
      to memref<64x128xf16, 3>
  return
}"#, r#"only f32 results for the time being"#);
}

#[test]
fn case_53() {
    err::<nvgpu::WarpgroupMmaStoreOp>(r#"func.func @warpgroup_mma_store_mismatched_shape(
    %acc: !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>,
    %dst: memref<64x64xf32, 3>) {
  nvgpu.warpgroup.mma.store %acc, %dst :
      !nvgpu.warpgroup.accumulator<fragmented = vector<64x128xf32>>
      to memref<64x64xf32, 3>
  return
}"#, r#"does not have same size as results"#);
}

#[test]
fn case_54() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_narrower(%in : vector<16xf16>) {
  %out = nvgpu.truncf %in : vector<16xf16> to vector<16xf32>
  return
}"#, r#"result type 'f32' must be narrower than operand type 'f16'"#);
}

#[test]
fn case_55() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_src_bitwidth(%in : vector<16xf8E5M2>) {
  %out = nvgpu.truncf %in : vector<16xf8E5M2> to vector<16xf4E2M1FN>
  return
}"#, r#"input type must be 64/32/16 bitwidth, but got 8"#);
}

#[test]
fn case_56() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_e8m0_bad_rounding(%in : vector<16xf32>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rn>}
      : vector<16xf32> to vector<16xf8E8M0FNU>
  return
}"#, r#"expects RZ or RP rounding mode when result type is e8m0, but got #nvvm.fp_rnd_mode<rn>"#);
}

#[test]
fn case_57() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_unsupported_sat_mode(%in : vector<8xf32>) {
  %out = nvgpu.truncf %in {sat = #nvvm.sat_mode<sat>}
      : vector<8xf32> to vector<8xf8E4M3FN>
  return
}"#, r#"attribute 'sat' failed to satisfy constraint: Describes the saturation mode whose value is one of {none, satfinite"#);
}

#[test]
fn case_58() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_f32_to_f8_rz(%in : vector<16xf32>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rz>}
      : vector<16xf32> to vector<16xf8E4M3FN>
  return
}"#, r#"expects RN rounding mode, but got #nvvm.fp_rnd_mode<rz>"#);
}

#[test]
fn case_59() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_f64_to_f16_rz(%in : vector<4xf64>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rz>}
      : vector<4xf64> to vector<4xf16>
  return
}"#, r#"expects RN rounding mode for f64 input, but got #nvvm.fp_rnd_mode<rz>"#);
}

#[test]
fn case_60() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_rs_unsupported_types(%in : vector<16xf32>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rs>}
      : vector<16xf32> to vector<16xf8E4M3FN>
  return
}"#, r#"RS (stochastic) rounding is only supported for f32->f16/bf16, got 'f32' -> 'f8E4M3FN'"#);
}

#[test]
fn case_61() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_rs_no_random_bits(%in : vector<4xf32>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rs>}
      : vector<4xf32> to vector<4xf16>
  return
}"#, r#"random_bits operand is required with RS rounding"#);
}

#[test]
fn case_62() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_bad_rounding(%in : vector<16xf32>) {
  %out = nvgpu.truncf %in {rnd = #nvvm.fp_rnd_mode<rp>}
      : vector<16xf32> to vector<16xf8E4M3FN>
  return
}"#, r#"expects RN rounding mode, but got #nvvm.fp_rnd_mode<rp>"#);
}

#[test]
fn case_63() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_random_bits_no_rs(%in : vector<4xf32>, %rbits : i32) {
  %out = nvgpu.truncf %in, %rbits
      : vector<4xf32> to vector<4xf16>
  return
}"#, r#"random_bits can only be used with RS rounding mode"#);
}

#[test]
fn case_64() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_shape_mismatch(%in : vector<16xf32>) {
  %out = nvgpu.truncf %in : vector<16xf32> to vector<8xf8E4M3FN>
  return
}"#, r#"input and output shapes must match"#);
}

#[test]
fn case_65() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_scalar_vector_mismatch(%in : f32) {
  %out = nvgpu.truncf %in : f32 to vector<1xf16>
  return
}"#, r#"input and output must both be scalars or both be vectors"#);
}

#[test]
fn case_66() {
    err::<nvgpu::TruncfOp>(r#"func.func @fptrunc_rank0_vector(%in : vector<f32>) {
  %out = nvgpu.truncf %in : vector<f32> to vector<f16>
  return
}"#, r#"operand #0 must be floating-point or vector of floating-point values, but got 'vector<f32>'"#);
}

#[test]
fn case_67() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_wider(%in : vector<16xf8E5M2>) {
  %out = nvgpu.extf %in : vector<16xf8E5M2> to vector<16xf4E2M1FN>
  return
}"#, r#"result type 'f4E2M1FN' must be wider than operand type 'f8E5M2'"#);
}

#[test]
fn case_68() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_dst_bitwidth(%in : vector<16xf4E2M1FN>) {
  %out = nvgpu.extf %in : vector<16xf4E2M1FN> to vector<16xf8E4M3FN>
  return
}"#, r#"result type must be 16, 32, or 64 bitwidth, but got 8"#);
}

#[test]
fn case_69() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_e8m0_to_f16(%in : vector<16xf8E8M0FNU>) {
  %out = nvgpu.extf %in : vector<16xf8E8M0FNU> to vector<16xf16>
  return
}"#, r#"expects bf16 or f32 output type when input type is e8m0."#);
}

#[test]
fn case_70() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_bad_rounding(%in : vector<16xf8E5M2>) {
  %out = nvgpu.extf %in {rnd = #nvvm.fp_rnd_mode<rz>}
      : vector<16xf8E5M2> to vector<16xf16>
  return
}"#, r#"expects RN rounding mode, but got #nvvm.fp_rnd_mode<rz>"#);
}

#[test]
fn case_71() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_relu_bf16(%in : vector<8xf8E5M2>) {
  %out = nvgpu.extf %in {relu = true} : vector<8xf8E5M2> to vector<8xbf16>
  return
}"#, r#"relu is not supported for bf16 destination"#);
}

#[test]
fn case_72() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_shape_mismatch(%in : vector<16xf8E5M2>) {
  %out = nvgpu.extf %in : vector<16xf8E5M2> to vector<8xf16>
  return
}"#, r#"input and output shapes must match"#);
}

#[test]
fn case_73() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_scalar_vector_mismatch(%in : f8E4M3FN) {
  %out = nvgpu.extf %in : f8E4M3FN to vector<1xf16>
  return
}"#, r#"input and output must both be scalars or both be vectors"#);
}

#[test]
fn case_74() {
    err::<nvgpu::ExtfOp>(r#"func.func @fpext_rank0_vector(%in : vector<f8E4M3FN>) {
  %out = nvgpu.extf %in : vector<f8E4M3FN> to vector<f16>
  return
}"#, r#"operand #0 must be floating-point or vector of floating-point values, but got 'vector<f8E4M3FN>'"#);
}

/// 读入 `src`，每个 `T` 都须校验通过（回归里误报过的正例）
fn ok<T: Op + IRVerify>(src: &str) {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare(&mut ctx);
    let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let ids: alloc::vec::Vec<_> = ssa.op(top).preorder().filter(|o| ssa.op(*o).is::<T>()).collect();
    assert!(!ids.is_empty(), "找到 op");
    for id in ids {
        ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME)).unwrap_or_else(|e| panic!("不该报错：{e}"));
    }
}

/// unotest `pass/nvgpu-optimize-shared-memory/small_column_size_f64`：`device_async_copy` 的结果是 `!nvgpu.device.async.token`
#[test]
fn ok_async_token() {
    let src = r#"func.func @f(%arg0: memref<32x32xf64>, %ldRow: index, %ldCol: index, %stRow: index, %stCol: index) {
  %shm = memref.alloc() : memref<32x4xf64, 3>
  %0 = nvgpu.device_async_copy %arg0[%ldRow, %ldCol], %shm[%stRow, %stCol], 2
      : memref<32x32xf64> to memref<32x4xf64, 3>
  %1 = nvgpu.device_async_create_group %0
  nvgpu.device_async_wait %1 { numGroups = 1 : i32}
  return
}"#;
    ok::<nvgpu::DeviceAsyncCopyOp>(src);
    ok::<nvgpu::DeviceAsyncCreateGroupOp>(src);
}
