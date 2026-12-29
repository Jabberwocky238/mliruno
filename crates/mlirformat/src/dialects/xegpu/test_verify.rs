//! xegpu 方言的 op 约束（`traits(..)` 里的约束项，宏生成 `IRVerify`）：用例与报错文字取自上游 invalid.mlir
//!（报错去掉 `'op' op ` 前缀，按包含比对）
use mlircontext::{Context, Op, StaticSingleAssignment};

use crate::dialects::{arith, builtin, func, gpu, memref, vector, xegpu};
use crate::{Dialects, IRVerify};

fn dialects() -> Dialects {
    let mut d = Dialects::new();
    d.add(builtin::BuiltinDialect::all());
    d.add(func::FuncDialect::all());
    d.add(arith::ArithDialect::all());
    d.add(memref::MemrefDialect::all());
    d.add(vector::VectorDialect::all());
    d.add(gpu::GpuDialect::all());
    d.add(xegpu::XegpuDialect::all());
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
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_1(%src: memref<24xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24xf32> -> !xegpu.tensor_desc<8x16xf32>
  return
}"#, r#"Expecting the TensorDesc rank is not greater than the ranks of shape, strides or the memref source"#);
}

#[test]
fn case_01() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_2(%src: memref<24x32xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf16>
  return
}"#, r#"TensorDesc should have the same element type with the source if it is a memref"#);
}

#[test]
fn case_02() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_3(%src: memref<2x24x32xf32, 3>) {
  %1 = xegpu.create_nd_tdesc %src : memref<2x24x32xf32, 3> -> !xegpu.tensor_desc<8x16xf32, #xegpu.block_tdesc_attr<memory_space = slm>>
  return
}"#, r#"SLM is only supported for 1D block tensor"#);
}

#[test]
fn case_03() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_4(%src: memref<2x24x32xf32, 3>) {
  %1 = xegpu.create_nd_tdesc %src : memref<2x24x32xf32, 3> -> !xegpu.tensor_desc<16xf32>
  return
}"#, r#"Memory space mismatch"#);
}

#[test]
fn case_04() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_5(%src: memref<128x128xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<128x128xf32> -> !xegpu.tensor_desc<128x128xf32, #xegpu.layout<sg_layout = [4, 2], sg_data = [24, 48]>>
  return
}"#, r#"cannot distribute [128, 128] using #xegpu.layout<sg_layout = [4, 2], sg_data = [24, 48]>"#);
}

#[test]
fn case_05() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_6(%src: memref<128x128xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<128x128xf32> -> !xegpu.tensor_desc<128x128xf32, #xegpu.layout<sg_layout = [4, 2], sg_data = [32, 64], inst_data = [24, 48]>>
  return
}"#, r#"cannot distribute [128, 128] using #xegpu.layout<sg_layout = [4, 2], sg_data = [32, 64], inst_data = [24, 48]>"#);
}

#[test]
fn case_06() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_7(%src: memref<128x128xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<128x128xf32> -> !xegpu.tensor_desc<128x128xf32, #xegpu.layout<sg_layout = [4, 2], sg_data = [32, 64], inst_data = [64, 32]>>
  return
}"#, r#"cannot distribute [128, 128] using #xegpu.layout<sg_layout = [4, 2], sg_data = [32, 64], inst_data = [64, 32]>"#);
}

#[test]
fn case_07() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_8(%src: ui64) {
  %1 = xegpu.create_nd_tdesc %src : ui64-> !xegpu.tensor_desc<128x128xf32>
  return
}"#, r#"expecting strides and shape to be present for integer source"#);
}

#[test]
fn case_08() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_9(%src: ui64) {
  %1 = xegpu.create_nd_tdesc %src : ui64-> !xegpu.tensor_desc<128x128xf32>
  return
}"#, r#"expecting strides and shape to be present for integer source"#);
}

#[test]
fn case_09() {
    err::<xegpu::CreateNdDescOp>(r#"func.func @create_nd_tdesc_10(%src: memref<24xindex>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24xindex> -> !xegpu.tensor_desc<24xindex>
  return
}"#, r#"unsupported element type 'index': expected integer or float"#);
}

#[test]
fn case_10() {
    err::<xegpu::PrefetchNdOp>(r#"func.func @prefetch_nd_vc_1(%src: memref<24x32xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf16> -> !xegpu.tensor_desc<8x16xf16>
  xegpu.prefetch_nd %1[0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>: !xegpu.tensor_desc<8x16xf16>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<write_back>"#);
}

#[test]
fn case_11() {
    err::<xegpu::LoadNdOp>(r#"func.func @load_nd_vc_1(%src: memref<8x16xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  %2 = xegpu.load_nd %1[0, 0] <{l1_hint = #xegpu.cache_hint<write_back>}>
      : !xegpu.tensor_desc<8x16xf16> -> vector<4x16x2xf16>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<write_back>"#);
}

#[test]
fn case_12() {
    err::<xegpu::LoadNdOp>(r#"func.func @load_nd_vc_4(%src: memref<24x32xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf32> ->
    !xegpu.tensor_desc<8x16xf32>
  %2 = xegpu.load_nd %1[0, 0] <{l1_hint = #xegpu.cache_hint<cached>,
      l2_hint = #xegpu.cache_hint<uncached>}>
    : !xegpu.tensor_desc<8x16xf32> -> vector<8x1xf32>
  return
}"#, r#"Result shape [8, 1] is not consistent with tensor descriptor"#);
}

#[test]
fn case_13() {
    err::<xegpu::LoadNdOp>(r#"func.func @subgroup_load_nd_9(%src: memref<4x8x16xf16>) {
  %1 = xegpu.create_nd_tdesc %src : memref<4x8x16xf16> -> !xegpu.tensor_desc<4x8x16xf16>
  %2 = xegpu.load_nd %1[0, 0, 0] <{l1_hint = #xegpu.cache_hint<cached>, l2_hint = #xegpu.cache_hint<uncached>}> : !xegpu.tensor_desc<4x8x16xf16> -> vector<4x8x8xf16>
  return
}"#, r#"Result shape [4, 8, 8] is not consistent with tensor descriptor"#);
}

#[test]
fn case_14() {
    err::<xegpu::LoadNdOp>(r#"func.func @subgroup_load_nd_offset_1(%src: memref<4x8x16xf16>, %x : index) {
  %1 = xegpu.create_nd_tdesc %src: memref<4x8x16xf16> -> !xegpu.tensor_desc<16xf16>
  %2 = xegpu.load_nd %1[0, 0] : !xegpu.tensor_desc<16xf16> -> vector<16xf16>
  return
}"#, r#"Mismatched ranks between offsets and tensor descriptor"#);
}

#[test]
fn case_15() {
    err::<xegpu::PrefetchNdOp>(r#"func.func @subgroup_load_nd_offset_2(%src: memref<4x8x16xf16>, %x : index) {
  %3 = xegpu.create_nd_tdesc %src: memref<4x8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  xegpu.prefetch_nd %3[0] : !xegpu.tensor_desc<8x16xf16>
  return
}"#, r#"Mismatched ranks between offsets and tensor descriptor"#);
}

#[test]
fn case_16() {
    err::<xegpu::StoreNdOp>(r#"func.func @subgroup_load_nd_offset_3(%src: memref<4x8x16xf16>, %x : index) {
  %3 = xegpu.create_nd_tdesc %src: memref<4x8x16xf16> -> !xegpu.tensor_desc<8x16xf16>
  %5 = xegpu.load_nd %3[0, 0] : !xegpu.tensor_desc<8x16xf16> -> vector<8x16xf16>
  xegpu.store_nd %5, %3[%x] : vector<8x16xf16>, !xegpu.tensor_desc<8x16xf16>
  return
}"#, r#"Mismatched ranks between offsets and tensor descriptor"#);
}

#[test]
fn case_17() {
    err::<xegpu::LoadNdOp>(r#"func.func @load_nd_layout(%src: memref<24x32xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<16xf32>
  %2 = xegpu.load_nd %1[0] <{l1_hint = #xegpu.cache_hint<cached>,
      l2_hint = #xegpu.cache_hint<uncached>}> : !xegpu.tensor_desc<16xf32> -> vector<3xf32>
  return
}"#, r#"Result shape [3] is not a valid distribution for tensor descriptor"#);
}

#[test]
fn case_18() {
    err::<xegpu::LoadNdOp>(r#"func.func @load_nd_simt(%src: memref<24x32xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf32, #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>>
  %2 = xegpu.load_nd %1[0, 0] : !xegpu.tensor_desc<8x16xf32, #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>> -> vector<8xf32>
  return
}"#, r#"TensorDesc doesn't need LayoutAttr for SIMT code"#);
}

#[test]
fn case_19() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_vc_1(%dst: memref<24x32xf16>) {
  %1 = arith.constant dense<1.0>: vector<24x32xf16>
  %2 = xegpu.create_nd_tdesc %dst : memref<24x32xf16> -> !xegpu.tensor_desc<24x32xf16>
  xegpu.store_nd %1, %2[0, 0] <{l1_hint = #xegpu.cache_hint<streaming>}>: vector<24x32xf16>, !xegpu.tensor_desc<24x32xf16>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<streaming>"#);
}

#[test]
fn case_20() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_vc_3(%dst: memref<24x32xf16>) {
  %1 = arith.constant dense<1.0>: vector<2x24x32xf16>
  %2 = xegpu.create_nd_tdesc %dst : memref<24x32xf16> -> !xegpu.tensor_desc<24x32xf16, #xegpu.block_tdesc_attr<array_length = 2>>
  xegpu.store_nd %1, %2[0, 0]: vector<2x24x32xf16>, !xegpu.tensor_desc<24x32xf16, #xegpu.block_tdesc_attr<array_length = 2>>
  return
}"#, r#"array length is not supported by store_nd"#);
}

#[test]
fn case_21() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_vc_4(%dst: memref<8x24x32xf16>) {
  %1 = arith.constant dense<1.0>: vector<8x24x16xf16>
  %2 = xegpu.create_nd_tdesc %dst : memref<8x24x32xf16> -> !xegpu.tensor_desc<8x24x32xf16>
  xegpu.store_nd %1, %2[0, 0, 0] <{l1_hint = #xegpu.cache_hint<write_back>, l2_hint = #xegpu.cache_hint<uncached>}>: vector<8x24x16xf16>, !xegpu.tensor_desc<8x24x32xf16>
  return
}"#, r#"Value shape [8, 24, 16] is not consistent with tensor descriptor"#);
}

#[test]
fn case_22() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_simt(%dst: memref<24x32xf32>, %data: vector<3xf32>) {
  %1 = xegpu.create_nd_tdesc %dst : memref<24x32xf32> -> !xegpu.tensor_desc<16xf32>
  xegpu.store_nd %data, %1[0] : vector<3xf32>, !xegpu.tensor_desc<16xf32>
  return
}"#, r#"Value shape [3] is not a valid distribution for tensor descriptor"#);
}

#[test]
fn case_23() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_simt(%src: memref<24x32xf32>, %data: vector<8xf32>) {
  %1 = xegpu.create_nd_tdesc %src : memref<24x32xf32> -> !xegpu.tensor_desc<8x16xf32, #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>>
  xegpu.store_nd %data, %1[0, 0] : vector<8xf32>, !xegpu.tensor_desc<8x16xf32, #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>>
  return
}"#, r#"TensorDesc doesn't need LayoutAttr for SIMT code"#);
}

#[test]
fn case_24() {
    err::<xegpu::StoreNdOp>(r#"func.func @store_nd_vc_5(%dst: memref<24x32xf32>, %data: vector<8x1xf32>) {
  %1 = xegpu.create_nd_tdesc %dst : memref<24x32xf32> ->
    !xegpu.tensor_desc<8x16xf32>
  xegpu.store_nd %data, %1[0, 0] : vector<8x1xf32>, !xegpu.tensor_desc<8x16xf32>
  return
}"#, r#"Value shape [8, 1] is not consistent with tensor descriptor"#);
}

#[test]
fn case_25() {
    err::<xegpu::PrefetchOp>(r#"func.func @prefetch_vc_2(%src: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  xegpu.prefetch %src[%0] <{l1_hint = #xegpu.cache_hint<write_back>}> : memref<?xf32>, vector<4xindex>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<write_back>"#);
}

#[test]
fn case_26() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_vc_2(%src: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<4xi1>
  %2 = xegpu.load %src[%0], %1 <{l1_hint = #xegpu.cache_hint<write_back>}>
      : memref<?xf32>, vector<4xindex>, vector<4xi1> -> vector<4xf32>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<write_back>"#);
}

#[test]
fn case_27() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_vc_3(%src: memref<?xf32>) {
  %offsets = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %mask = arith.constant dense<1>: vector<8xi1>
  %2 = xegpu.load %src[%offsets], %mask <{chunk_size = 2}>
      : memref<?xf32>, vector<4xindex>, vector<8xi1> -> vector<4x2xf32>
  return
}"#, r#"Mask should match value except the chunk size dim"#);
}

#[test]
fn case_28() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_simt_1(%src: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<4xi1>
  %2 = xegpu.load %src[%0], %1 <{chunk_size = 2}>
      : memref<?xf32>, vector<4xindex>, vector<4xi1> -> vector<6xf32>
  return
}"#, r#"value elements must match chunk size"#);
}

#[test]
fn case_29() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_vc_2(%dst: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<4xi1>
  %2 = arith.constant dense<2.9>: vector<4xf32>
  xegpu.store %2, %dst[%0], %1 <{l1_hint = #xegpu.cache_hint<streaming>}>
      : vector<4xf32>, memref<?xf32>, vector<4xindex>, vector<4xi1>
  return
}"#, r#"invalid l1_hint: #xegpu.cache_hint<streaming>"#);
}

#[test]
fn case_30() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_vc_3(%dst: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<8xi1>
  %2 = arith.constant dense<2.9>: vector<4x2xf32>
  xegpu.store %2, %dst[%0], %1 <{chunk_size = 2}>
      : vector<4x2xf32>, memref<?xf32>, vector<4xindex>, vector<8xi1>
  return
}"#, r#"Mask should match value except the chunk size dim"#);
}

#[test]
fn case_31() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_simt_1(%dst: memref<?xf32>) {
  %0 = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %1 = arith.constant dense<1>: vector<4xi1>
  %2 = arith.constant dense<2.9>: vector<6xf32>
  xegpu.store %2, %dst[%0], %1 <{chunk_size = 2}>
      : vector<6xf32>, memref<?xf32>, vector<4xindex>, vector<4xi1>
  return
}"#, r#"value elements must match chunk size"#);
}

#[test]
fn case_32() {
    err::<xegpu::PrefetchOp>(r#"func.func @prefetch_offset_wi_1(%src: memref<4x4xf32>) {
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  xegpu.prefetch %src[%offsets]: memref<4x4xf32>, vector<1xindex>
  return
}"#, r#"op operand #0 must be 1D memref"#);
}

#[test]
fn case_33() {
    err::<xegpu::PrefetchOp>(r#"func.func @prefetch_offset_wi_4(%src: memref<16xf32>) {
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  xegpu.prefetch %src[%offsets] <{offset_align_byte = 4}>: memref<16xf32>, vector<1xindex>
  return
}"#, r#"offset_align_byte only allowed with integer source."#);
}

#[test]
fn case_34() {
    err::<xegpu::PrefetchOp>(r#"func.func @prefetch_offset_wi_5(%src: i64) {
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  xegpu.prefetch %src[%offsets] : i64, vector<1xindex>
  return
}"#, r#"offset_align_byte is required with integer source."#);
}

#[test]
fn case_35() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_offset_sg(%src: memref<?xf16>) {
  %offsets = arith.constant dense<[0, 8, 16, 24]> : vector<4xindex>
  %mask = arith.constant dense<1>: vector<8xi1>
  %2 = xegpu.load %src[%offsets], %mask
        : memref<?xf16>, vector<4xindex>, vector<8xi1>
          -> vector<4x2xf16>
  return
}"#, r#"Mask should match value except the chunk size dim"#);
}

#[test]
fn case_36() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_offset_wi(%src: ui64) {
  %mask = arith.constant dense<1>: vector<1xi1>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %2 = xegpu.load %src[%offsets], %mask <{chunk_size = 2}> : ui64,  vector<1xindex>, vector<1xi1> -> vector<3xf32>
  return
}"#, r#"value elements must match chunk size"#);
}

#[test]
fn case_37() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_offset_wi_1(%src: memref<?xf16>) {
  %val = arith.constant dense<2.9>: vector<4xf16>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %mask = arith.constant dense<1>: vector<1xi1>
  xegpu.store %val, %src[%offsets], %mask
        : vector<4xf16>, memref<?xf16>, vector<1xindex>, vector<1xi1>
  return
}"#, r#"Mask should match value except the chunk size dim"#);
}

#[test]
fn case_38() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_offset_wi_2(%src: memref<4x4xf16>) {
  %val = arith.constant dense<2.9>: vector<4xf16>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %mask = arith.constant dense<1>: vector<1xi1>
  xegpu.store %val, %src[%offsets], %mask
        : vector<4xf16>, memref<4x4xf16>, vector<1xindex>, vector<1xi1>
  return
}"#, r#"op operand #1 must be 1D memref"#);
}

#[test]
fn case_39() {
    err::<xegpu::StoreScatterOp>(r#"func.func @store_scatter_offset_wi_4(%src: !xegpu.tensor_desc<1x1xf32>) {
  %val = arith.constant dense<2.9>: vector<1xf16>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %mask = arith.constant dense<1>: vector<1xi1>
  xegpu.store %val, %src[%offsets], %mask
        : vector<1xf16>, !xegpu.tensor_desc<1x1xf32>, vector<1xindex>, vector<1xi1>
  return
}"#, r#"op operand #1 must be 1D memref"#);
}

#[test]
fn case_40() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_offset_wi_4(%src: !xegpu.tensor_desc<1x2xf16>) {
  %mask = arith.constant dense<1>: vector<1xi1>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %2 = xegpu.load %src[%offsets], %mask <{chunk_size = 2}> : !xegpu.tensor_desc<1x2xf16>, vector<1xindex>, vector<1xi1> -> vector<2xf16>
  return
}"#, r#"op operand #0 must be 1D memref"#);
}

#[test]
fn case_41() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_offset_wi_2(%src: ui64) {
  %mask = arith.constant dense<1>: vector<1xi1>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %2 = xegpu.load %src[%offsets], %mask <{chunk_size = 2}> : ui64,  vector<1xindex>, vector<1xi1> -> vector<3xf16>
  return
}"#, r#"value elements must match chunk size"#);
}

#[test]
fn case_42() {
    err::<xegpu::LoadGatherOp>(r#"func.func @load_gather_offset_wi_1(%src: memref<4x4xf32>) {
  %mask = arith.constant dense<1>: vector<1xi1>
  %offsets = arith.constant dense<[0]> : vector<1xindex>
  %2 = xegpu.load %src[%offsets], %mask <{chunk_size = 2}> : memref<4x4xf32>,  vector<1xindex>, vector<1xi1> -> vector<2xf32>
  return
}"#, r#"op operand #0 must be 1D memref"#);
}

#[test]
fn case_43() {
    err::<xegpu::DpasOp>(r#"func.func @dpas_vc_1(%a : vector<8x8xf16>, %b: vector<16x16xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x8xf16>, vector<16x16xf16> -> vector<8x16xf32>
  return
}"#, r#"K-dimension mismatch"#);
}

#[test]
fn case_44() {
    err::<xegpu::DpasOp>(r#"func.func @dpas_vc_2(%a : vector<8x8x2xf16>, %b: vector<8x16x2xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x8x2xf16>, vector<8x16x2xf16> -> vector<8x16xf32>
  return
}"#, r#"Rank mismatch among A, B, and result"#);
}

#[test]
fn case_45() {
    err::<xegpu::DpasOp>(r#"func.func @dpas_3(%a : vector<8x8xf16>, %b: vector<16x16xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x8xf16>, vector<16x16xf16> -> vector<8x16xf32>
  return
}"#, r#"K-dimension mismatch"#);
}

#[test]
fn case_46() {
    err::<xegpu::DpasOp>(r#"func.func @dpas_4(%a : vector<16x16xf16>, %b: vector<16x16xf16>) {
  %1 = xegpu.dpas %a, %b : vector<16x16xf16>, vector<16x16xf16> -> vector<8x16xf32>
  return
}"#, r#"M-dimension mismatch"#);
}

#[test]
fn case_47() {
    err::<xegpu::DpasOp>(r#"func.func @dpas_5(%a : vector<8x16xf16>, %b: vector<16x8xf16>) {
  %1 = xegpu.dpas %a, %b : vector<8x16xf16>, vector<16x8xf16> -> vector<8x16xf32>
  return
}"#, r#"N-dimension mismatch"#);
}

#[test]
fn case_48() {
    err::<xegpu::ConvertLayoutOp>(r#"func.func @convert_layout_unmatch(%a: vector<32x64xf16>) {
  %2 = xegpu.convert_layout %a <{input_layout = #xegpu.layout<sg_layout = [2, 4], sg_data = [16, 16], lane_layout = [1, 16], lane_data = [1, 1]>,
                                target_layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>}> : vector<32x64xf16>
  gpu.return
}"#, r#"expected input layout and target layout be WgLayout or SgLayout at the same time"#);
}

#[test]
fn case_49() {
    err::<xegpu::CreateMemDescOp>(r#"func.func @create_mem_desc_non_slm() {
  %m = memref.alloca() {alignment = 1024} : memref<2048xi8, 1>
  %mem_desc = xegpu.create_mem_desc %m : memref<2048xi8, 1> -> !xegpu.mem_desc<16x64xf16>
  return
}"#, r#"operand #0 must be reside in share memory and statically 1d shaped memref"#);
}

#[test]
fn case_50() {
    err::<xegpu::CreateMemDescOp>(r#"func.func @create_mem_desc_mismatch_sizes() {
  %m = memref.alloca() {alignment = 1024} : memref<2048xi8, 3>
  %mem_desc = xegpu.create_mem_desc %m : memref<2048xi8, 3> -> !xegpu.mem_desc<16x32xf16>
  return
}"#, r#"failed to verify that all of {source, mem_desc} have same size in bits"#);
}

#[test]
fn case_51() {
    err::<xegpu::LoadMatrixOp>(r#"func.func @load_mem_desc_mismatch_element_type(%arg0: !xegpu.mem_desc<16x64xf16>) {
  %data = xegpu.load_matrix %arg0[8, 8]: !xegpu.mem_desc<16x64xf16> -> vector<8x16xf32>
  return
}"#, r#"failed to verify that all of {mem_desc, res} have same element type"#);
}

#[test]
fn case_52() {
    err::<xegpu::LoadMatrixOp>(r#"func.func @load_mem_desc_invalid_result_size(%arg0: !xegpu.mem_desc<16x64xf16>) {
  %data = xegpu.load_matrix %arg0[8, 8]: !xegpu.mem_desc<16x64xf16> -> vector<32x16xf16>
  return
}"#, r#"data shape must not exceed mem_desc shape"#);
}

#[test]
fn case_53() {
    err::<xegpu::LoadMatrixOp>(r#"func.func @load_mem_desc_1d_exceeds_shape(%arg0: !xegpu.mem_desc<16xf16>) {
  %data = xegpu.load_matrix %arg0[0]: !xegpu.mem_desc<16xf16> -> vector<32xf16>
  return
}"#, r#"data shape must not exceed mem_desc shape"#);
}

#[test]
fn case_54() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @store_mem_desc_mismatch_element_type(%arg0: !xegpu.mem_desc<16x64xf16>, %arg1: vector<16x16xf32>) {
  xegpu.store_matrix %arg1, %arg0[8, 8] : vector<16x16xf32>, !xegpu.mem_desc<16x64xf16>
  return
}"#, r#"failed to verify that all of {mem_desc, data} have same element type"#);
}

#[test]
fn case_55() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @store_mem_desc_invalid_data_size(%arg0: !xegpu.mem_desc<16x64xf16>, %arg1: vector<32x32xf16>) {
  xegpu.store_matrix %arg1, %arg0[8, 8] : vector<32x32xf16>, !xegpu.mem_desc<16x64xf16>
  return
}"#, r#"data shape must not exceed mem_desc shape"#);
}

#[test]
fn case_56() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @store_mem_desc_1d_exceeds_shape(%arg0: !xegpu.mem_desc<16xf16>, %arg1: vector<32xf16>) {
  xegpu.store_matrix %arg1, %arg0[0] : vector<32xf16>, !xegpu.mem_desc<16xf16>
  return
}"#, r#"data shape must not exceed mem_desc shape"#);
}

#[test]
fn case_57() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @simt_store_matrix_vector_nonlinear(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [32, 1]>>, %arg1: vector<2x16xf32>) {
  xegpu.store_matrix %arg1, %arg0[0, 0] {subgroup_block_io, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [2, 1]>} :
        vector<2x16xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [32, 1]>>
  return
}"#, r#"With subgroup_block_io, accessed data must be contiguous and coalesced"#);
}

#[test]
fn case_58() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @simt_store_matrix_vector_noncoalesced(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [1, 32], block = [1, 16]>>, %arg1: vector<16x2xf32>) {
  xegpu.store_matrix %arg1, %arg0[0, 0] {subgroup_block_io, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 2]>} :
        vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [1, 32], block = [1, 16]>>
  return
}"#, r#"With subgroup_block_io, the distributed dimensions must be contiguous"#);
}

#[test]
fn case_59() {
    err::<xegpu::StoreMatrixOp>(r#"func.func @simt_store_matrix_vector_noncoalesced(%arg0: !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [32, 1], block = [1, 17]>>, %arg1: vector<16x2xf32>) {
  xegpu.store_matrix %arg1, %arg0[0, 0] {subgroup_block_io, layout = #xegpu.layout<lane_layout = [1, 16], lane_data = [1, 1]>} :
        vector<16x2xf32>, !xegpu.mem_desc<32x32xf32, #xegpu.mem_layout<stride = [32, 1], block = [1, 17]>>
  return
}"#, r#"With subgroup_block_io, the block shape must match the lane layout"#);
}

#[test]
fn case_60() {
    err::<xegpu::TruncfOp>(r#"func.func @truncf_invalid_result_size(%a: vector<8x16xf16>) {
  %1 = xegpu.truncf %a : vector<8x16xf16> -> vector<8x16xf32>
  return
}"#, r#"op input type must be wider than result type"#);
}

#[test]
fn case_61() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_acc_result_type_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xbf16>) {
  %1 = xegpu.dpas_mx %a, %b, %acc : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xbf16>) -> vector<8x16xf32>
  return
}"#, r#"Accumulator type must match result type."#);
}

#[test]
fn case_62() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_a_not_2d(%a : vector<128xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<128xf8E5M2>, vector<16x16xf8E5M2>) -> vector<8x16xf32>
  return
}"#, r#"A operand must be at least a 2D vector."#);
}

#[test]
fn case_63() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_b_not_2d(%a : vector<8x16xf8E5M2>, %b: vector<256xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<256xf8E5M2>) -> vector<8x16xf32>
  return
}"#, r#"B operand must be at least a 2D vector."#);
}

#[test]
fn case_64() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_result_not_2d(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>) -> vector<128xf32>
  return
}"#, r#"Result must be at least a 2D vector."#);
}

#[test]
fn case_65() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_k_dimension_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<8x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<8x16xf8E5M2>) -> vector<8x16xf32>
  return
}"#, r#"K-dimension mismatch: A has K=16 but B has K=8."#);
}

#[test]
fn case_66() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_m_dimension_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>) -> vector<16x16xf32>
  return
}"#, r#"M-dimension mismatch: A has M=8 but result has M=16."#);
}

#[test]
fn case_67() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_n_dimension_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>) -> vector<8x8xf32>
  return
}"#, r#"N-dimension mismatch: B has N=16 but result has N=8."#);
}

#[test]
fn case_68() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_scale_a_m_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xf32>, %scale_a: vector<4x2xf8E8M0FNU>) {
  %1 = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xf32>, vector<4x2xf8E8M0FNU>) -> vector<8x16xf32>
  return
}"#, r#"Scale A M dimension [4] must match A M dimension [8]."#);
}

#[test]
fn case_69() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_scale_b_n_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xf32>, %scale_a: vector<8x2xf8E8M0FNU>, %scale_b: vector<2x8xf8E8M0FNU>) {
  %1 = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a scale_b = %scale_b : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xf32>, vector<8x2xf8E8M0FNU>, vector<2x8xf8E8M0FNU>) -> vector<8x16xf32>
  return
}"#, r#"Scale B N dimension [8] must match B N dimension [16]."#);
}

#[test]
fn case_70() {
    err::<xegpu::DpasMxOp>(r#"func.func @dpas_mx_scale_k_mismatch(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xf32>, %scale_a_val: vector<8x2xf8E8M0FNU>, %scale_b_val: vector<4x16xf8E8M0FNU>) {
  %1 = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a_val scale_b = %scale_b_val : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xf32>, vector<8x2xf8E8M0FNU>, vector<4x16xf8E8M0FNU>) -> vector<8x16xf32>
  return
}"#, r#"Scale K dimension mismatch: scale_a has K=2 but scale_b has K=4."#);
}

#[test]
fn case_71() {
    err::<xegpu::DpasMxOp>(r#"#layout_a = #xegpu.layout<sg_layout = [1, 1], sg_data = [8, 32]>
#layout_b = #xegpu.layout<sg_layout = [1, 1], sg_data = [32, 16]>
#layout_cd = #xegpu.layout<sg_layout = [1, 1], sg_data = [8, 16]>
func.func @dpas_mx_layout_not_distributable(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>) {
  %1 = xegpu.dpas_mx %a, %b {layout_a = #layout_a, layout_b = #layout_b, layout_cd = #layout_cd} : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>) -> vector<8x16xf32>
  return
}"#, r#"A shape is not distributable with the layout"#);
}

#[test]
fn case_72() {
    err::<xegpu::DpasMxOp>(r#"#layout_a_scale_invalid = #xegpu.layout<sg_layout = [1, 1], sg_data = [5, 3]>
func.func @dpas_mx_scale_a_layout_not_distributable(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xf32>, %scale_a_val: vector<8x2xf8E8M0FNU>) {
  %1 = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a_val {layout_a_scale = #layout_a_scale_invalid} : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xf32>, vector<8x2xf8E8M0FNU>) -> vector<8x16xf32>
  return
}"#, r#"ScaleA shape is not distributable with the layout"#);
}

#[test]
fn case_73() {
    err::<xegpu::DpasMxOp>(r#"#layout_b_scale_invalid = #xegpu.layout<sg_layout = [1, 1], sg_data = [3, 11]>
func.func @dpas_mx_scale_b_layout_not_distributable(%a : vector<8x16xf8E5M2>, %b: vector<16x16xf8E5M2>, %acc: vector<8x16xf32>, %scale_a_val: vector<8x2xf8E8M0FNU>, %scale_b_val: vector<2x16xf8E8M0FNU>) {
  %1 = xegpu.dpas_mx %a, %b, %acc scale_a = %scale_a_val scale_b = %scale_b_val {layout_b_scale = #layout_b_scale_invalid} : (vector<8x16xf8E5M2>, vector<16x16xf8E5M2>, vector<8x16xf32>, vector<8x2xf8E8M0FNU>, vector<2x16xf8E8M0FNU>) -> vector<8x16xf32>
  return
}"#, r#"ScaleB shape is not distributable with the layout"#);
}

#[test]
fn case_74() {
    err::<xegpu::LoadGatherOp>(r#"func.func @contiguity_too_small(%src: i64, %offset: vector<16xindex>, %mask: vector<16xi1>) {
  %val = xegpu.load %src[%offset], %mask <{contiguity = 1 : i64}>
      : i64, vector<16xindex>, vector<16xi1> -> vector<16xf32>
  return
}"#, r#"contiguity = 1 (must be >= 2)"#);
}

#[test]
fn case_75() {
    err::<xegpu::LoadGatherOp>(r#"func.func @contiguity_does_not_divide(%src: i64, %offset: vector<6xindex>, %mask: vector<6xi1>) {
  %val = xegpu.load %src[%offset], %mask <{contiguity = 4 : i64}>
      : i64, vector<6xindex>, vector<6xi1> -> vector<6xf32>
  return
}"#, r#"contiguity = 4 (must divide the innermost offsets dim 6)"#);
}

/// 读入 `src`，每个 `T` 都须校验通过（回归里误报过的正例）
fn ok<T: Op + IRVerify>(src: &str) {
    let (mut ctx, d) = (Context::new(), dialects());
    d.declare_traits(&mut ctx);
    let mut cfg = d.parse(&ctx, src, &crate::test_exec()).unwrap_or_else(|e| panic!("parse: {e}"));
    let ssa = StaticSingleAssignment::new(&mut cfg);
    let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
    let ids: alloc::vec::Vec<_> = ssa.op(top).preorder().filter(|o| ssa.op(*o).is::<T>()).collect();
    assert!(!ids.is_empty(), "找到 op");
    for id in ids {
        ssa.op(id).get::<T>().expect("是 T").ir_verify(&ctx, &ssa, id).map_err(|m| m.line(<T as Op>::NAME)).unwrap_or_else(|e| panic!("不该报错：{e}"));
    }
}

/// unotest `Conversion/XeGPUToXeVM/fence`：枚举值写成裸词
#[test]
fn ok_fence() {
    ok::<xegpu::FenceOp>("func.func @f() {\n  xegpu.fence memory_kind = global, fence_scope = workgroup\n  return\n}");
}

/// unotest `Dialect/XeGPU/peephole-optimize/0006-xevm_module`：`array_length = 2 : i64` 带类型后缀
#[test]
fn ok_load_nd_array_length() {
    ok::<xegpu::LoadNdOp>(
        r#"#b = #xegpu.layout<lane_layout = [16, 1], lane_data = [1, 2], order = [0, 1]>
func.func @f(%arg1: memref<256x256xf16>, %c0: index, %arg3: index) {
  %3 = xegpu.create_nd_tdesc %arg1 : memref<256x256xf16>
    -> !xegpu.tensor_desc<32x16xf16, #b, #xegpu.block_tdesc_attr<array_length = 2 : i64>>
  %6 = xegpu.load_nd %3[%c0, %arg3]  { layout = #b }
    : !xegpu.tensor_desc<32x16xf16, #b, #xegpu.block_tdesc_attr<array_length = 2 : i64>> -> vector<2x32x16xf16>
  return
}"#,
    );
}
