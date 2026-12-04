//! The `arm_sme` dialect, as upstream's `ArmSMEOps.td`, `ArmSMEIntrinsicOps.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod copy_tile;
pub use copy_tile::*;
mod extract_tile_slice;
pub use extract_tile_slice::*;
mod fmopa_2way;
pub use fmopa_2way::*;
mod fmops_2way;
pub use fmops_2way::*;
mod get_tile;
pub use get_tile::*;
mod insert_tile_slice;
pub use insert_tile_slice::*;
mod intr_cntsd;
pub use intr_cntsd::*;
mod intr_ld1b_horiz;
pub use intr_ld1b_horiz::*;
mod intr_ld1b_vert;
pub use intr_ld1b_vert::*;
mod intr_ld1d_horiz;
pub use intr_ld1d_horiz::*;
mod intr_ld1d_vert;
pub use intr_ld1d_vert::*;
mod intr_ld1h_horiz;
pub use intr_ld1h_horiz::*;
mod intr_ld1h_vert;
pub use intr_ld1h_vert::*;
mod intr_ld1q_horiz;
pub use intr_ld1q_horiz::*;
mod intr_ld1q_vert;
pub use intr_ld1q_vert::*;
mod intr_ld1w_horiz;
pub use intr_ld1w_horiz::*;
mod intr_ld1w_vert;
pub use intr_ld1w_vert::*;
mod intr_mopa;
pub use intr_mopa::*;
mod intr_mopa_wide;
pub use intr_mopa_wide::*;
mod intr_mops;
pub use intr_mops::*;
mod intr_mops_wide;
pub use intr_mops_wide::*;
mod intr_read_horiz;
pub use intr_read_horiz::*;
mod intr_read_vert;
pub use intr_read_vert::*;
mod intr_smopa_wide;
pub use intr_smopa_wide::*;
mod intr_smopa_za32;
pub use intr_smopa_za32::*;
mod intr_smops_wide;
pub use intr_smops_wide::*;
mod intr_smops_za32;
pub use intr_smops_za32::*;
mod intr_st1b_horiz;
pub use intr_st1b_horiz::*;
mod intr_st1b_vert;
pub use intr_st1b_vert::*;
mod intr_st1d_horiz;
pub use intr_st1d_horiz::*;
mod intr_st1d_vert;
pub use intr_st1d_vert::*;
mod intr_st1h_horiz;
pub use intr_st1h_horiz::*;
mod intr_st1h_vert;
pub use intr_st1h_vert::*;
mod intr_st1q_horiz;
pub use intr_st1q_horiz::*;
mod intr_st1q_vert;
pub use intr_st1q_vert::*;
mod intr_st1w_horiz;
pub use intr_st1w_horiz::*;
mod intr_st1w_vert;
pub use intr_st1w_vert::*;
mod intr_str;
pub use intr_str::*;
mod intr_sumopa_wide;
pub use intr_sumopa_wide::*;
mod intr_sumops_wide;
pub use intr_sumops_wide::*;
mod intr_umopa_wide;
pub use intr_umopa_wide::*;
mod intr_umopa_za32;
pub use intr_umopa_za32::*;
mod intr_umops_wide;
pub use intr_umops_wide::*;
mod intr_umops_za32;
pub use intr_umops_za32::*;
mod intr_usmopa_wide;
pub use intr_usmopa_wide::*;
mod intr_usmops_wide;
pub use intr_usmops_wide::*;
mod intr_write_horiz;
pub use intr_write_horiz::*;
mod intr_write_vert;
pub use intr_write_vert::*;
mod intr_zero;
pub use intr_zero::*;
mod load_tile_slice;
pub use load_tile_slice::*;
mod outerproduct;
pub use outerproduct::*;
mod smopa_2way;
pub use smopa_2way::*;
mod smopa_4way;
pub use smopa_4way::*;
mod smops_2way;
pub use smops_2way::*;
mod smops_4way;
pub use smops_4way::*;
mod store_tile_slice;
pub use store_tile_slice::*;
mod streaming_vl;
pub use streaming_vl::*;
mod sumopa_4way;
pub use sumopa_4way::*;
mod sumops_4way;
pub use sumops_4way::*;
mod tile_load;
pub use tile_load::*;
mod tile_store;
pub use tile_store::*;
mod umopa_2way;
pub use umopa_2way::*;
mod umopa_4way;
pub use umopa_4way::*;
mod umops_2way;
pub use umops_2way::*;
mod umops_4way;
pub use umops_4way::*;
mod usmopa_4way;
pub use usmopa_4way::*;
mod usmops_4way;
pub use usmops_4way::*;
mod zero;
pub use zero::*;
mod _verify;
pub(crate) use _verify::ArmSme as Rules;

/// The `arm_sme` dialect.
#[mlircontext::dialect(
    "arm_sme",
    ops = [
        CopyTileOp<'a>,
        ExtractTileSliceOp<'a>,
        FMopa2WayOp<'a>,
        FMops2WayOp<'a>,
        GetTileOp<'a>,
        InsertTileSliceOp<'a>,
        aarch64_sme_cntsd<'a>,
        aarch64_sme_ld1b_horiz<'a>,
        aarch64_sme_ld1b_vert<'a>,
        aarch64_sme_ld1d_horiz<'a>,
        aarch64_sme_ld1d_vert<'a>,
        aarch64_sme_ld1h_horiz<'a>,
        aarch64_sme_ld1h_vert<'a>,
        aarch64_sme_ld1q_horiz<'a>,
        aarch64_sme_ld1q_vert<'a>,
        aarch64_sme_ld1w_horiz<'a>,
        aarch64_sme_ld1w_vert<'a>,
        aarch64_sme_mopa<'a>,
        aarch64_sme_mopa_wide<'a>,
        aarch64_sme_mops<'a>,
        aarch64_sme_mops_wide<'a>,
        aarch64_sme_read_horiz<'a>,
        aarch64_sme_read_vert<'a>,
        aarch64_sme_smopa_wide<'a>,
        aarch64_sme_smopa_za32<'a>,
        aarch64_sme_smops_wide<'a>,
        aarch64_sme_smops_za32<'a>,
        aarch64_sme_st1b_horiz<'a>,
        aarch64_sme_st1b_vert<'a>,
        aarch64_sme_st1d_horiz<'a>,
        aarch64_sme_st1d_vert<'a>,
        aarch64_sme_st1h_horiz<'a>,
        aarch64_sme_st1h_vert<'a>,
        aarch64_sme_st1q_horiz<'a>,
        aarch64_sme_st1q_vert<'a>,
        aarch64_sme_st1w_horiz<'a>,
        aarch64_sme_st1w_vert<'a>,
        aarch64_sme_str<'a>,
        aarch64_sme_sumopa_wide<'a>,
        aarch64_sme_sumops_wide<'a>,
        aarch64_sme_umopa_wide<'a>,
        aarch64_sme_umopa_za32<'a>,
        aarch64_sme_umops_wide<'a>,
        aarch64_sme_umops_za32<'a>,
        aarch64_sme_usmopa_wide<'a>,
        aarch64_sme_usmops_wide<'a>,
        aarch64_sme_write_horiz<'a>,
        aarch64_sme_write_vert<'a>,
        aarch64_sme_zero<'a>,
        LoadTileSliceOp<'a>,
        OuterProductOp<'a>,
        SMopa2WayOp<'a>,
        SMopa4WayOp<'a>,
        SMops2WayOp<'a>,
        SMops4WayOp<'a>,
        StoreTileSliceOp<'a>,
        StreamingVLOp<'a>,
        SuMopa4WayOp<'a>,
        SuMops4WayOp<'a>,
        TileLoadOp<'a>,
        TileStoreOp<'a>,
        UMopa2WayOp<'a>,
        UMopa4WayOp<'a>,
        UMops2WayOp<'a>,
        UMops4WayOp<'a>,
        UsMopa4WayOp<'a>,
        UsMops4WayOp<'a>,
        ZeroOp<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum ArmSmeDialect<'a> {}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_sme_combined_0 {
            input: r#"func.func @arm_sme_extract_tile_slice_i16(%tile_slice_index : index) -> vector<[8]xi16> {
  %tile = arm_sme.get_tile : vector<[8]x[8]xi16>
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[8]xi16> from vector<[8]x[8]xi16>
  return %slice : vector<[8]xi16>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i16(%arg0: index) -> vector<[8]xi16> {
    %0 = arm_sme.get_tile : vector<[8]x[8]xi16>
    %1 = arm_sme.extract_tile_slice %0[%arg0] : vector<[8]xi16> from vector<[8]x[8]xi16>
    return %1 : vector<[8]xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[8]xi16>, sym_name = "arm_sme_extract_tile_slice_i16"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[8]x[8]xi16>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index) -> vector<[8]xi16>
    "func.return"(%1) : (vector<[8]xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_combined_1 {
            input: r#"func.func @arm_sme_extract_tile_slice_i32(%tile_slice_index : index) -> vector<[4]xi32> {
  %tile = arm_sme.get_tile : vector<[4]x[4]xi32>
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[4]xi32> from vector<[4]x[4]xi32>
  return %slice : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i32(%arg0: index) -> vector<[4]xi32> {
    %0 = arm_sme.get_tile : vector<[4]x[4]xi32>
    %1 = arm_sme.extract_tile_slice %0[%arg0] : vector<[4]xi32> from vector<[4]x[4]xi32>
    return %1 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[4]xi32>, sym_name = "arm_sme_extract_tile_slice_i32"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[4]x[4]xi32>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[4]x[4]xi32>, index) -> vector<[4]xi32>
    "func.return"(%1) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_combined_2 {
            input: r#"func.func @arm_sme_extract_tile_slice_i64(%tile_slice_index : index) -> vector<[2]xi64> {
  %tile = arm_sme.get_tile : vector<[2]x[2]xi64>
  %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[2]xi64> from vector<[2]x[2]xi64>
  return %slice : vector<[2]xi64>
}
"#,
            custom: r#"module {
  func.func @arm_sme_extract_tile_slice_i64(%arg0: index) -> vector<[2]xi64> {
    %0 = arm_sme.get_tile : vector<[2]x[2]xi64>
    %1 = arm_sme.extract_tile_slice %0[%arg0] : vector<[2]xi64> from vector<[2]x[2]xi64>
    return %1 : vector<[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> vector<[2]xi64>, sym_name = "arm_sme_extract_tile_slice_i64"}> ({
  ^bb0(%arg0: index):
    %0 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xi64>
    %1 = "arm_sme.extract_tile_slice"(%0, %arg0) <{layout = #arm_sme.layout<horizontal>}> : (vector<[2]x[2]xi64>, index) -> vector<[2]xi64>
    "func.return"(%1) : (vector<[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_0 {
            input: r#"llvm.func @arm_sme_store(%nxv1i1  : vector<[1]xi1>,
                         %nxv2i1  : vector<[2]xi1>,
                         %nxv4i1  : vector<[4]xi1>,
                         %nxv8i1  : vector<[8]xi1>,
                         %nxv16i1 : vector<[16]xi1>,
                         %ptr    : !llvm.ptr) {
  %c0 = llvm.mlir.constant(0 : index) : i32
  "arm_sme.intr.st1q.horiz"(%nxv1i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[1]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1d.horiz"(%nxv2i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[2]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1w.horiz"(%nxv4i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[4]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1h.horiz"(%nxv8i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[8]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1b.horiz"(%nxv16i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[16]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1q.vert"(%nxv1i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[1]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1d.vert"(%nxv2i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[2]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1w.vert"(%nxv4i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[4]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1h.vert"(%nxv8i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[8]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.st1b.vert"(%nxv16i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[16]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.str"(%c0, %ptr, %c0) : (i32, !llvm.ptr, i32) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_store(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : index) : i32
    "arm_sme.intr.st1q.horiz"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1d.horiz"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1w.horiz"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1h.horiz"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1b.horiz"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1q.vert"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1d.vert"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1w.vert"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1h.vert"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1b.vert"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.str"(%0, %arg5, %0) : (i32, !llvm.ptr, i32) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, ptr)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_store", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i32
    "arm_sme.intr.st1q.horiz"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1d.horiz"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1w.horiz"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1h.horiz"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1b.horiz"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1q.vert"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1d.vert"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1w.vert"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1h.vert"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.st1b.vert"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.str"(%0, %arg5, %0) : (i32, !llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_1 {
            input: r#"llvm.func @arm_sme_load(%nxv1i1  : vector<[1]xi1>,
                        %nxv2i1  : vector<[2]xi1>,
                        %nxv4i1  : vector<[4]xi1>,
                        %nxv8i1  : vector<[8]xi1>,
                        %nxv16i1 : vector<[16]xi1>,
                        %ptr    : !llvm.ptr) {
  %c0 = llvm.mlir.constant(0 : index) : i32
  "arm_sme.intr.ld1q.horiz"(%nxv1i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[1]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1d.horiz"(%nxv2i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[2]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1w.horiz"(%nxv4i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[4]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1h.horiz"(%nxv8i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[8]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1b.horiz"(%nxv16i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[16]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1q.vert"(%nxv1i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[1]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1d.vert"(%nxv2i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[2]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1w.vert"(%nxv4i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[4]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1h.vert"(%nxv8i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[8]xi1>, !llvm.ptr, i32) -> ()
  "arm_sme.intr.ld1b.vert"(%nxv16i1, %ptr, %c0) <{tile_id = 0 : i32}> :
              (vector<[16]xi1>, !llvm.ptr, i32) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_load(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: !llvm.ptr) {
    %0 = llvm.mlir.constant(0 : index) : i32
    "arm_sme.intr.ld1q.horiz"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1d.horiz"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1w.horiz"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1h.horiz"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1b.horiz"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1q.vert"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1d.vert"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1w.vert"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1h.vert"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1b.vert"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[1]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, ptr)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_load", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[1]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i32
    "arm_sme.intr.ld1q.horiz"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1d.horiz"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1w.horiz"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1h.horiz"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1b.horiz"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1q.vert"(%arg0, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[1]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1d.vert"(%arg1, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1w.vert"(%arg2, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[4]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1h.vert"(%arg3, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, !llvm.ptr, i32) -> ()
    "arm_sme.intr.ld1b.vert"(%arg4, %arg5, %0) <{tile_id = 0 : i32}> : (vector<[16]xi1>, !llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_2 {
            input: r#"llvm.func @arm_sme_imopa(%nxv8i16 : vector<[8]xi16>,
                         %nxv16i8 : vector<[16]xi8>,
                         %nxv8i1  : vector<[8]xi1>,
                         %nxv16i1 : vector<[16]xi1>) {
  "arm_sme.intr.smopa.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.umopa.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.sumopa.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.usmopa.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.smopa.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.umopa.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.sumopa.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.usmopa.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.smopa.za32"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.umopa.za32"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_imopa(%arg0: vector<[8]xi16>, %arg1: vector<[16]xi8>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>) {
    "arm_sme.intr.smopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.sumopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.usmopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.smopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.umopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.sumopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.usmopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.smopa.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umopa.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi16>, vector<[16]xi8>, vector<[8]xi1>, vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_imopa", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[16]xi8>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>):
    "arm_sme.intr.smopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.sumopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.usmopa.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.smopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.umopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.sumopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.usmopa.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.smopa.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umopa.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_3 {
            input: r#"llvm.func @arm_sme_imops(%nxv8i16 : vector<[8]xi16>,
                         %nxv16i8 : vector<[16]xi8>,
                         %nxv8i1  : vector<[8]xi1>,
                         %nxv16i1 : vector<[16]xi1>) {
  "arm_sme.intr.smops.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.umops.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.sumops.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.usmops.wide"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.smops.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.umops.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.sumops.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.usmops.wide"(%nxv16i1, %nxv16i1, %nxv16i8, %nxv16i8) <{tile_id = 0 : i32}> :
    (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  "arm_sme.intr.smops.za32"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  "arm_sme.intr.umops.za32"(%nxv8i1, %nxv8i1, %nxv8i16, %nxv8i16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_imops(%arg0: vector<[8]xi16>, %arg1: vector<[16]xi8>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>) {
    "arm_sme.intr.smops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.sumops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.usmops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.smops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.umops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.sumops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.usmops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.smops.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umops.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi16>, vector<[16]xi8>, vector<[8]xi1>, vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_imops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[16]xi8>, %arg2: vector<[8]xi1>, %arg3: vector<[16]xi1>):
    "arm_sme.intr.smops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.sumops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.usmops.wide"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.smops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.umops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.sumops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.usmops.wide"(%arg3, %arg3, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[16]xi1>, vector<[16]xi1>, vector<[16]xi8>, vector<[16]xi8>) -> ()
    "arm_sme.intr.smops.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "arm_sme.intr.umops.za32"(%arg2, %arg2, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xi16>, vector<[8]xi16>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_4 {
            input: r#"func.func @arm_sme_store_tile_slice_ver_f64(%tile_slice_index : index, %mask : vector<[2]xi1>, %dest : memref<?x?xf64>) -> () {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.get_tile : vector<[2]x[2]xf64>
  arm_sme.store_tile_slice %tile, %tile_slice_index, %mask, %dest[%c0] layout<vertical> : memref<?x?xf64>, vector<[2]xi1>, vector<[2]x[2]xf64>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.insert_tile_slice
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_store_tile_slice_ver_f64(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xf64>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.get_tile : vector<[2]x[2]xf64>
    arm_sme.store_tile_slice %0, %arg0, %arg1, %arg2[%c0] layout<vertical> : memref<?x?xf64>, vector<[2]xi1>, vector<[2]x[2]xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, vector<[2]xi1>, memref<?x?xf64>) -> (), sym_name = "arm_sme_store_tile_slice_ver_f64"}> ({
  ^bb0(%arg0: index, %arg1: vector<[2]xi1>, %arg2: memref<?x?xf64>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.get_tile"() : () -> vector<[2]x[2]xf64>
    "arm_sme.store_tile_slice"(%1, %arg0, %arg1, %arg2, %0) <{layout = #arm_sme.layout<vertical>}> : (vector<[2]x[2]xf64>, index, vector<[2]xi1>, memref<?x?xf64>, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_5 {
            input: r#"func.func @arm_sme_zero_f64() {
  %0 = arm_sme.zero : vector<[2]x[2]xf64>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.tile_load
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_zero_f64() {
    %0 = arm_sme.zero : vector<[2]x[2]xf64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "arm_sme_zero_f64"}> ({
    %0 = "arm_sme.zero"() : () -> vector<[2]x[2]xf64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_6 {
            input: r#"func.func @arm_sme_streaming_vl_double_words() -> index {
  %svl_d = arm_sme.streaming_vl <double>
  return %svl_d : index
}

//===----------------------------------------------------------------------===//
// arm_sme.fmopa_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_streaming_vl_double_words() -> index {
    %0 = arm_sme.streaming_vl <double>
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "arm_sme_streaming_vl_double_words"}> ({
    %0 = "arm_sme.streaming_vl"() <{type_size = #arm_sme.type_size<double>}> : () -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_7 {
            input: r#"func.func @arm_sme_smopa_2way_i16i16_to_i32(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
  %result = arm_sme.smopa_2way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
  return %result : vector<[4]x[4]xi32>
}

//===----------------------------------------------------------------------===//
// arm_sme.smops_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_smopa_2way_i16i16_to_i32(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.smopa_2way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smopa_2way_i16i16_to_i32"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.smopa_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_8 {
            input: r#"func.func @arm_sme_smops_2way_i16i16_to_i32(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
  %result = arm_sme.smops_2way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
  return %result : vector<[4]x[4]xi32>
}

//===----------------------------------------------------------------------===//
// arm_sme.umopa_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_smops_2way_i16i16_to_i32(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.smops_2way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_smops_2way_i16i16_to_i32"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.smops_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_9 {
            input: r#"func.func @arm_sme_umopa_2way_i16i16_to_i32(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
  %result = arm_sme.umopa_2way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
  return %result : vector<[4]x[4]xi32>
}

//===----------------------------------------------------------------------===//
// arm_sme.umops_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_umopa_2way_i16i16_to_i32(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.umopa_2way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_umopa_2way_i16i16_to_i32"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.umopa_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_10 {
            input: r#"func.func @arm_sme_umops_2way_i16i16_to_i32(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
  %result = arm_sme.umops_2way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
  return %result : vector<[4]x[4]xi32>
}

//===----------------------------------------------------------------------===//
// arm_sme.smopa_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_umops_2way_i16i16_to_i32(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[4]x[4]xi32> {
    %0 = arm_sme.umops_2way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[4]x[4]xi32>
    return %0 : vector<[4]x[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>, sym_name = "arm_sme_umops_2way_i16i16_to_i32"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.umops_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[4]x[4]xi32>
    "func.return"(%0) : (vector<[4]x[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_11 {
            input: r#"func.func @arm_sme_smopa_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.smopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.smops_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_smopa_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.smopa_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_smopa_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.smopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_12 {
            input: r#"func.func @arm_sme_smops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.smops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.umopa_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_smops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.smops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_smops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.smops_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_13 {
            input: r#"func.func @arm_sme_umopa_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.umopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.umops_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_umopa_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.umopa_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_umopa_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.umopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_14 {
            input: r#"func.func @arm_sme_umops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.umops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.sumopa_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_umops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.umops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_umops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.umops_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_15 {
            input: r#"func.func @arm_sme_sumopa_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.sumopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.sumops_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_sumopa_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.sumopa_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_sumopa_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.sumopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_16 {
            input: r#"func.func @arm_sme_sumops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %result = arm_sme.sumops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %result : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.usmopa_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_sumops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.sumops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_sumops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.sumops_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_17 {
            input: r#"func.func @arm_sme_usmopa_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %reuslt = arm_sme.usmopa_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %reuslt : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.usmops_4way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_usmopa_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.usmopa_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_usmopa_4way_i16i16_to_i64"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0 = "arm_sme.usmopa_4way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%0) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_18 {
            input: r#"func.func @arm_sme_fmops_2way_bf16bf16_to_f32(%vecA: vector<[8]xbf16>, %vecB: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmops_2way %vecA, %vecB : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}

//===----------------------------------------------------------------------===//
// arm_sme.smopa_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_fmops_2way_bf16bf16_to_f32(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmops_2way %arg0, %arg1 : vector<[8]xbf16>, vector<[8]xbf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmops_2way_bf16bf16_to_f32"}> ({
  ^bb0(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>):
    %0 = "arm_sme.fmops_2way"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_19 {
            input: r#"/// Layout is optional and horizontal is the default, verify it's still parsed.
func.func @arm_sme_tile_load_explicit_hor(%src : memref<?x?xi8>) {
  %c0 = arith.constant 0 : index
  %tile = arm_sme.tile_load %src[%c0, %c0] layout<horizontal> : memref<?x?xi8>, vector<[16]x[16]xi8>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.tile_store
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_tile_load_explicit_hor(%arg0: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.tile_load %arg0[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_load_explicit_hor"}> ({
  ^bb0(%arg0: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.tile_load"(%arg0, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 2, 0, 0>}> : (memref<?x?xi8>, index, index) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_20 {
            input: r#"func.func @arm_sme_insert_tile_slice_ver_i8(%vector : vector<[16]xi8>, %tile : vector<[16]x[16]xi8>, %tile_slice_index : index) -> () {
  %c0 = arith.constant 0 : index
  arm_sme.insert_tile_slice %vector, %tile[%tile_slice_index] layout<vertical> : vector<[16]xi8> into vector<[16]x[16]xi8>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.extract_tile_slice
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_insert_tile_slice_ver_i8(%arg0: vector<[16]xi8>, %arg1: vector<[16]x[16]xi8>, %arg2: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.insert_tile_slice %arg0, %arg1[%arg2] layout<vertical> : vector<[16]xi8> into vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]x[16]xi8>, index) -> (), sym_name = "arm_sme_insert_tile_slice_ver_i8"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]x[16]xi8>, %arg2: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.insert_tile_slice"(%arg0, %arg1, %arg2) <{layout = #arm_sme.layout<vertical>}> : (vector<[16]xi8>, vector<[16]x[16]xi8>, index) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_21 {
            input: r#"/// Layout is optional and horizontal is the default, verify it's still parsed.
func.func @arm_sme_tile_store_ver_i8(%tile : vector<[16]x[16]xi8>, %dest : memref<?x?xi8>) {
  %c0 = arith.constant 0 : index
  arm_sme.tile_store %tile, %dest[%c0, %c0] layout<horizontal> : memref<?x?xi8>, vector<[16]x[16]xi8>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.load_tile_slice
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_tile_store_ver_i8(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>) {
    %c0 = arith.constant 0 : index
    arm_sme.tile_store %arg0, %arg1[%c0, %c0] : memref<?x?xi8>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]x[16]xi8>, memref<?x?xi8>) -> (), sym_name = "arm_sme_tile_store_ver_i8"}> ({
  ^bb0(%arg0: vector<[16]x[16]xi8>, %arg1: memref<?x?xi8>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "arm_sme.tile_store"(%arg0, %arg1, %0, %0) <{layout = #arm_sme.layout<horizontal>, operandSegmentSizes = array<i32: 1, 1, 2, 0>}> : (vector<[16]x[16]xi8>, memref<?x?xi8>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_22 {
            input: r#"func.func @arm_sme_outerproduct_with_everything(%vecA: vector<[16]xi8>, %vecB: vector<[16]xi8>, %acc: vector<[16]x[16]xi8>, %maskA: vector<[16]xi1>, %maskB: vector<[16]xi1>) -> vector<[16]x[16]xi8> {
  %result = arm_sme.outerproduct %vecA, %vecB kind<sub> acc(%acc) masks(%maskA, %maskB) : vector<[16]xi8>, vector<[16]xi8>
  return %result : vector<[16]x[16]xi8>
}

//===----------------------------------------------------------------------===//
// arm_sme.streaming_vl
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_outerproduct_with_everything(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]x[16]xi8>, %arg3: vector<[16]xi1>, %arg4: vector<[16]xi1>) -> vector<[16]x[16]xi8> {
    %0 = arm_sme.outerproduct %arg0, %arg1 kind<sub> acc(%arg2) masks(%arg3, %arg4) : vector<[16]xi8>, vector<[16]xi8>
    return %0 : vector<[16]x[16]xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[16]x[16]xi8>, vector<[16]xi1>, vector<[16]xi1>) -> vector<[16]x[16]xi8>, sym_name = "arm_sme_outerproduct_with_everything"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]x[16]xi8>, %arg3: vector<[16]xi1>, %arg4: vector<[16]xi1>):
    %0 = "arm_sme.outerproduct"(%arg0, %arg1, %arg3, %arg4, %arg2) <{kind = #arm_sme.kind<sub>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi1>, vector<[16]xi1>, vector<[16]x[16]xi8>) -> vector<[16]x[16]xi8>
    "func.return"(%0) : (vector<[16]x[16]xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_23 {
            input: r#"func.func @arm_sme_fmopa_2way_with_everything(%vecA: vector<[8]xf16>, %vecB: vector<[8]xf16>, %acc : vector<[4]x[4]xf32>, %maskA: vector<[8]xi1>, %maskB: vector<[8]xi1>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.fmopa_2way %vecA, %vecB acc(%acc) masks(%maskA, %maskB) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}

//===----------------------------------------------------------------------===//
// arm_sme.fmops_2way
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_fmopa_2way_with_everything(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[4]x[4]xf32>, %arg3: vector<[8]xi1>, %arg4: vector<[8]xi1>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.fmopa_2way %arg0, %arg1 acc(%arg2) masks(%arg3, %arg4) : vector<[8]xf16>, vector<[8]xf16> into vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>, vector<[8]xf16>, vector<[4]x[4]xf32>, vector<[8]xi1>, vector<[8]xi1>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_fmopa_2way_with_everything"}> ({
  ^bb0(%arg0: vector<[8]xf16>, %arg1: vector<[8]xf16>, %arg2: vector<[4]x[4]xf32>, %arg3: vector<[8]xi1>, %arg4: vector<[8]xi1>):
    %0 = "arm_sme.fmopa_2way"(%arg0, %arg1, %arg3, %arg4, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>}> : (vector<[8]xf16>, vector<[8]xf16>, vector<[8]xi1>, vector<[8]xi1>, vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_24 {
            input: r#"/// Layout is optional and horizontal is the default, verify it's still parsed.
func.func @arm_sme_load_tile_slice_hor_i8(%src : memref<?x?xi8>, %mask : vector<[16]xi1>, %tile : vector<[16]x[16]xi8>, %tile_slice_index : index) {
  %c0 = arith.constant 0 : index
  %tile_update = arm_sme.load_tile_slice %src[%c0], %mask, %tile, %tile_slice_index layout<horizontal> : memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>
  return
}

//===----------------------------------------------------------------------===//
// arm_sme.store_tile_slice
//===----------------------------------------------------------------------===//
"#,
            custom: r#"module {
  func.func @arm_sme_load_tile_slice_hor_i8(%arg0: memref<?x?xi8>, %arg1: vector<[16]xi1>, %arg2: vector<[16]x[16]xi8>, %arg3: index) {
    %c0 = arith.constant 0 : index
    %0 = arm_sme.load_tile_slice %arg0[%c0], %arg1, %arg2, %arg3 : memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>, index) -> (), sym_name = "arm_sme_load_tile_slice_hor_i8"}> ({
  ^bb0(%arg0: memref<?x?xi8>, %arg1: vector<[16]xi1>, %arg2: vector<[16]x[16]xi8>, %arg3: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arm_sme.load_tile_slice"(%arg0, %arg1, %arg2, %0, %arg3) <{layout = #arm_sme.layout<horizontal>}> : (memref<?x?xi8>, vector<[16]xi1>, vector<[16]x[16]xi8>, index, index) -> vector<[16]x[16]xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_25 {
            input: r#"func.func @arm_sme_usmops_4way_i16i16_to_i64(%vecA: vector<[8]xi16>, %vecB: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
  %reuslt = arm_sme.usmops_4way %vecA, %vecB : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
  return %reuslt : vector<[2]x[2]xi64>
}

//===----------------------------------------------------------------------===//
// arm_sme.copy_tile
//===----------------------------------------------------------------------===//

func.func @arm_sme_copy_tile(%vec: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
  %result = arm_sme.copy_tile %vec : vector<[4]x[4]xf32>
  return %result : vector<[4]x[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sme_usmops_4way_i16i16_to_i64(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> vector<[2]x[2]xi64> {
    %0 = arm_sme.usmops_4way %arg0, %arg1 : vector<[8]xi16>, vector<[8]xi16> into vector<[2]x[2]xi64>
    return %0 : vector<[2]x[2]xi64>
  }
  func.func @arm_sme_copy_tile(%arg0: vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32> {
    %0 = arm_sme.copy_tile %arg0 : vector<[4]x[4]xf32>
    return %0 : vector<[4]x[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>, sym_name = "arm_sme_usmops_4way_i16i16_to_i64"}> ({
  ^bb0(%arg1: vector<[8]xi16>, %arg2: vector<[8]xi16>):
    %1 = "arm_sme.usmops_4way"(%arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0>}> : (vector<[8]xi16>, vector<[8]xi16>) -> vector<[2]x[2]xi64>
    "func.return"(%1) : (vector<[2]x[2]xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>, sym_name = "arm_sme_copy_tile"}> ({
  ^bb0(%arg0: vector<[4]x[4]xf32>):
    %0 = "arm_sme.copy_tile"(%arg0) : (vector<[4]x[4]xf32>) -> vector<[4]x[4]xf32>
    "func.return"(%0) : (vector<[4]x[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_26 {
            input: r#"llvm.func @arm_sme_fmopa(%nxv2f64 : vector<[2]xf64>,
                         %nxv4f32 : vector<[4]xf32>,
                         %nxv8f16 : vector<[8]xf16>,
                         %nxv8bf16: vector<[8]xbf16>,
                         %nxv2i1  : vector<[2]xi1>,
                         %nxv4i1  : vector<[4]xi1>,
                         %nxv8i1  : vector<[8]xi1>) {
  "arm_sme.intr.mopa"(%nxv2i1, %nxv2i1, %nxv2f64, %nxv2f64) <{tile_id = 0 : i32}> :
    (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
  "arm_sme.intr.mopa"(%nxv4i1, %nxv4i1, %nxv4f32, %nxv4f32) <{tile_id = 0 : i32}> :
    (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
  "arm_sme.intr.mopa.wide"(%nxv8i1, %nxv8i1, %nxv8f16, %nxv8f16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
  "arm_sme.intr.mopa.wide"(%nxv8i1, %nxv8i1, %nxv8bf16, %nxv8bf16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_fmopa(%arg0: vector<[2]xf64>, %arg1: vector<[4]xf32>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[2]xi1>, %arg5: vector<[4]xi1>, %arg6: vector<[8]xi1>) {
    "arm_sme.intr.mopa"(%arg4, %arg4, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
    "arm_sme.intr.mopa"(%arg5, %arg5, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
    "arm_sme.intr.mopa.wide"(%arg6, %arg6, %arg2, %arg2) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
    "arm_sme.intr.mopa.wide"(%arg6, %arg6, %arg3, %arg3) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[2]xf64>, vector<[4]xf32>, vector<[8]xf16>, vector<[8]xbf16>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_fmopa", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[2]xf64>, %arg1: vector<[4]xf32>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[2]xi1>, %arg5: vector<[4]xi1>, %arg6: vector<[8]xi1>):
    "arm_sme.intr.mopa"(%arg4, %arg4, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
    "arm_sme.intr.mopa"(%arg5, %arg5, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
    "arm_sme.intr.mopa.wide"(%arg6, %arg6, %arg2, %arg2) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
    "arm_sme.intr.mopa.wide"(%arg6, %arg6, %arg3, %arg3) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_27 {
            input: r#"llvm.func @arm_sme_fmops(%nxv2f64 : vector<[2]xf64>,
                         %nxv4f32 : vector<[4]xf32>,
                         %nxv8f16 : vector<[8]xf16>,
                         %nxv8bf16: vector<[8]xbf16>,
                         %nxv2i1  : vector<[2]xi1>,
                         %nxv4i1  : vector<[4]xi1>,
                         %nxv8i1  : vector<[8]xi1>) {
  "arm_sme.intr.mops"(%nxv2i1, %nxv2i1, %nxv2f64, %nxv2f64) <{tile_id = 0 : i32}> :
    (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
  "arm_sme.intr.mops"(%nxv4i1, %nxv4i1, %nxv4f32, %nxv4f32) <{tile_id = 0 : i32}> :
    (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
  "arm_sme.intr.mops.wide"(%nxv8i1, %nxv8i1, %nxv8f16, %nxv8f16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
  "arm_sme.intr.mops.wide"(%nxv8i1, %nxv8i1, %nxv8bf16, %nxv8bf16) <{tile_id = 0 : i32}> :
    (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_fmops(%arg0: vector<[2]xf64>, %arg1: vector<[4]xf32>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[2]xi1>, %arg5: vector<[4]xi1>, %arg6: vector<[8]xi1>) {
    "arm_sme.intr.mops"(%arg4, %arg4, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
    "arm_sme.intr.mops"(%arg5, %arg5, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
    "arm_sme.intr.mops.wide"(%arg6, %arg6, %arg2, %arg2) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
    "arm_sme.intr.mops.wide"(%arg6, %arg6, %arg3, %arg3) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[2]xf64>, vector<[4]xf32>, vector<[8]xf16>, vector<[8]xbf16>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_fmops", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[2]xf64>, %arg1: vector<[4]xf32>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[2]xi1>, %arg5: vector<[4]xi1>, %arg6: vector<[8]xi1>):
    "arm_sme.intr.mops"(%arg4, %arg4, %arg0, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi1>, vector<[2]xi1>, vector<[2]xf64>, vector<[2]xf64>) -> ()
    "arm_sme.intr.mops"(%arg5, %arg5, %arg1, %arg1) <{tile_id = 0 : i32}> : (vector<[4]xi1>, vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> ()
    "arm_sme.intr.mops.wide"(%arg6, %arg6, %arg2, %arg2) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xf16>, vector<[8]xf16>) -> ()
    "arm_sme.intr.mops.wide"(%arg6, %arg6, %arg3, %arg3) <{tile_id = 0 : i32}> : (vector<[8]xi1>, vector<[8]xi1>, vector<[8]xbf16>, vector<[8]xbf16>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_28 {
            input: r#"llvm.func @arm_sme_streaming_vl() {
  %svl_d = "arm_sme.intr.cntsd"() : () -> i64
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_streaming_vl() {
    %0 = "arm_sme.intr.cntsd"() : () -> i64
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_streaming_vl", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arm_sme.intr.cntsd"() : () -> i64
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_29 {
            input: r#"llvm.func @arm_sme_zero() {
  "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_zero() {
    "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_zero", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "arm_sme.intr.zero"() <{tile_mask = 0 : i32}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_30 {
            input: r#"llvm.func @arm_sme_vector_to_tile_vert(%tileslice : i32,
                                       %nxv16i1 : vector<[16]xi1>,
                                       %nxv8i1 : vector<[8]xi1>,
                                       %nxv4i1 : vector<[4]xi1>,
                                       %nxv2i1 : vector<[2]xi1>,
                                       %nxv1i1 : vector<[1]xi1>,
                                       %nxv16i8 : vector<[16]xi8>,
                                       %nxv8i16 : vector<[8]xi16>,
                                       %nxv4i32 : vector<[4]xi32>,
                                       %nxv2i64 : vector<[2]xi64>,
                                       %nxv1i128 : vector<[1]xi128>,
                                       %nxv8f16 : vector<[8]xf16>,
                                       %nxv8bf16 : vector<[8]xbf16>,
                                       %nxv4f32 : vector<[4]xf32>,
                                       %nxv2f64 : vector<[2]xf64>) {
  "arm_sme.intr.write.vert"(%tileslice, %nxv16i1, %nxv16i8) <{tile_id = 0 : i32}> :
      (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv8i1, %nxv8i16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv4i1, %nxv4i32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv2i1, %nxv2i64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv1i1, %nxv1i128) <{tile_id = 0 : i32}> :
      (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv8i1, %nxv8f16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv8i1, %nxv8bf16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv4i1, %nxv4f32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
  "arm_sme.intr.write.vert"(%tileslice, %nxv2i1, %nxv2f64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_vector_to_tile_vert(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    "arm_sme.intr.write.vert"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_vector_to_tile_vert", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    "arm_sme.intr.write.vert"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.vert"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_31 {
            input: r#"llvm.func @arm_sme_vector_to_tile_horiz(%tileslice : i32,
                                        %nxv16i1 : vector<[16]xi1>,
                                        %nxv8i1 : vector<[8]xi1>,
                                        %nxv4i1 : vector<[4]xi1>,
                                        %nxv2i1 : vector<[2]xi1>,
                                        %nxv1i1 : vector<[1]xi1>,
                                        %nxv16i8 : vector<[16]xi8>,
                                        %nxv8i16 : vector<[8]xi16>,
                                        %nxv4i32 : vector<[4]xi32>,
                                        %nxv2i64 : vector<[2]xi64>,
                                        %nxv1i128 : vector<[1]xi128>,
                                        %nxv8f16 : vector<[8]xf16>,
                                        %nxv8bf16 : vector<[8]xbf16>,
                                        %nxv4f32 : vector<[4]xf32>,
                                        %nxv2f64 : vector<[2]xf64>) {
  "arm_sme.intr.write.horiz"(%tileslice, %nxv16i1, %nxv16i8) <{tile_id = 0 : i32}> :
      (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8i16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv4i1, %nxv4i32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv2i1, %nxv2i64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv1i1, %nxv1i128) <{tile_id = 0 : i32}> :
      (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8f16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv8i1, %nxv8bf16) <{tile_id = 0 : i32}> :
      (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv4i1, %nxv4f32) <{tile_id = 0 : i32}> :
      (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
  "arm_sme.intr.write.horiz"(%tileslice, %nxv2i1, %nxv2f64) <{tile_id = 0 : i32}> :
      (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_vector_to_tile_horiz(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    "arm_sme.intr.write.horiz"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_vector_to_tile_horiz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    "arm_sme.intr.write.horiz"(%arg0, %arg1, %arg6) <{tile_id = 0 : i32}> : (i32, vector<[16]xi1>, vector<[16]xi8>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg7) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xi16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg8) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xi32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg9) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xi64>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg5, %arg10) <{tile_id = 0 : i32}> : (i32, vector<[1]xi1>, vector<[1]xi128>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg11) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg2, %arg12) <{tile_id = 0 : i32}> : (i32, vector<[8]xi1>, vector<[8]xbf16>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg3, %arg13) <{tile_id = 0 : i32}> : (i32, vector<[4]xi1>, vector<[4]xf32>) -> ()
    "arm_sme.intr.write.horiz"(%arg0, %arg4, %arg14) <{tile_id = 0 : i32}> : (i32, vector<[2]xi1>, vector<[2]xf64>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_32 {
            input: r#"llvm.func @arm_sme_tile_slice_to_vector_vert(%tileslice : i32,
                                              %nxv16i1  : vector<[16]xi1>,
                                              %nxv8i1   : vector<[8]xi1>,
                                              %nxv4i1   : vector<[4]xi1>,
                                              %nxv2i1   : vector<[2]xi1>,
                                              %nxv1i1   : vector<[1]xi1>,
                                              %nxv16i8  : vector<[16]xi8>,
                                              %nxv8i16  : vector<[8]xi16>,
                                              %nxv4i32  : vector<[4]xi32>,
                                              %nxv2i64  : vector<[2]xi64>,
                                              %nxv1i128 : vector<[1]xi128>,
                                              %nxv8f16  : vector<[8]xf16>,
                                              %nxv8bf16 : vector<[8]xbf16>,
                                              %nxv4f32  : vector<[4]xf32>,
                                              %nxv2f64  : vector<[2]xf64>) {
  %res0 = "arm_sme.intr.read.vert"(%nxv16i8, %nxv16i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
  %res1 = "arm_sme.intr.read.vert"(%nxv8i16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
  %res2 = "arm_sme.intr.read.vert"(%nxv4i32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
  %res3 = "arm_sme.intr.read.vert"(%nxv2i64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
  %res4 = "arm_sme.intr.read.vert"(%nxv1i128, %nxv1i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
  %res5 = "arm_sme.intr.read.vert"(%nxv8f16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
  %res6 = "arm_sme.intr.read.vert"(%nxv8bf16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
  %res7 = "arm_sme.intr.read.vert"(%nxv4f32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
  %res8 = "arm_sme.intr.read.vert"(%nxv2f64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_tile_slice_to_vector_vert(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    %0 = "arm_sme.intr.read.vert"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.vert"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.vert"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.vert"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.vert"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.vert"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.vert"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.vert"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.vert"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_tile_slice_to_vector_vert", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    %0 = "arm_sme.intr.read.vert"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.vert"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.vert"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.vert"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.vert"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.vert"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.vert"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.vert"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.vert"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_33 {
            input: r#"llvm.func @arm_sme_tile_slice_to_vector_horiz(%tileslice : i32,
                                              %nxv16i1   : vector<[16]xi1>,
                                              %nxv8i1    : vector<[8]xi1>,
                                              %nxv4i1    : vector<[4]xi1>,
                                              %nxv2i1    : vector<[2]xi1>,
                                              %nxv1i1    : vector<[1]xi1>,
                                              %nxv16i8   : vector<[16]xi8>,
                                              %nxv8i16   : vector<[8]xi16>,
                                              %nxv4i32   : vector<[4]xi32>,
                                              %nxv2i64   : vector<[2]xi64>,
                                              %nxv1i128  : vector<[1]xi128>,
                                              %nxv8f16   : vector<[8]xf16>,
                                              %nxv8bf16  : vector<[8]xbf16>,
                                              %nxv4f32   : vector<[4]xf32>,
                                              %nxv2f64   : vector<[2]xf64>) {
  %res0 = "arm_sme.intr.read.horiz"(%nxv16i8, %nxv16i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
  %res1 = "arm_sme.intr.read.horiz"(%nxv8i16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
  %res2 = "arm_sme.intr.read.horiz"(%nxv4i32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
  %res3 = "arm_sme.intr.read.horiz"(%nxv2i64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
  %res4 = "arm_sme.intr.read.horiz"(%nxv1i128, %nxv1i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
  %res5 = "arm_sme.intr.read.horiz"(%nxv8f16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
  %res6 = "arm_sme.intr.read.horiz"(%nxv8bf16, %nxv8i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
  %res7 = "arm_sme.intr.read.horiz"(%nxv4f32, %nxv4i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
  %res8 = "arm_sme.intr.read.horiz"(%nxv2f64, %nxv2i1, %tileslice) <{tile_id = 0 : i32}>
    : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sme_tile_slice_to_vector_horiz(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>) {
    %0 = "arm_sme.intr.read.horiz"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.horiz"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.horiz"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.horiz"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.horiz"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.horiz"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.horiz"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.horiz"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.horiz"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, vector<[16]xi1>, vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>, vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>, vector<[1]xi128>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xf32>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sme_tile_slice_to_vector_horiz", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: vector<[16]xi1>, %arg2: vector<[8]xi1>, %arg3: vector<[4]xi1>, %arg4: vector<[2]xi1>, %arg5: vector<[1]xi1>, %arg6: vector<[16]xi8>, %arg7: vector<[8]xi16>, %arg8: vector<[4]xi32>, %arg9: vector<[2]xi64>, %arg10: vector<[1]xi128>, %arg11: vector<[8]xf16>, %arg12: vector<[8]xbf16>, %arg13: vector<[4]xf32>, %arg14: vector<[2]xf64>):
    %0 = "arm_sme.intr.read.horiz"(%arg6, %arg1, %arg0) <{tile_id = 0 : i32}> : (vector<[16]xi8>, vector<[16]xi1>, i32) -> vector<[16]xi8>
    %1 = "arm_sme.intr.read.horiz"(%arg7, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xi16>, vector<[8]xi1>, i32) -> vector<[8]xi16>
    %2 = "arm_sme.intr.read.horiz"(%arg8, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi1>, i32) -> vector<[4]xi32>
    %3 = "arm_sme.intr.read.horiz"(%arg9, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xi64>, vector<[2]xi1>, i32) -> vector<[2]xi64>
    %4 = "arm_sme.intr.read.horiz"(%arg10, %arg5, %arg0) <{tile_id = 0 : i32}> : (vector<[1]xi128>, vector<[1]xi1>, i32) -> vector<[1]xi128>
    %5 = "arm_sme.intr.read.horiz"(%arg11, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xf16>, vector<[8]xi1>, i32) -> vector<[8]xf16>
    %6 = "arm_sme.intr.read.horiz"(%arg12, %arg2, %arg0) <{tile_id = 0 : i32}> : (vector<[8]xbf16>, vector<[8]xi1>, i32) -> vector<[8]xbf16>
    %7 = "arm_sme.intr.read.horiz"(%arg13, %arg3, %arg0) <{tile_id = 0 : i32}> : (vector<[4]xf32>, vector<[4]xi1>, i32) -> vector<[4]xf32>
    %8 = "arm_sme.intr.read.horiz"(%arg14, %arg4, %arg0) <{tile_id = 0 : i32}> : (vector<[2]xf64>, vector<[2]xi1>, i32) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sme_dialect_cover_34 {
            input: r#"!rich_t = vector<[8]x[8]xi16>
func.func @rich(%rich_c: i1, %tile : !rich_t, %tile_slice_index : index) {
  cf.cond_br %rich_c, ^bb1, ^bb2
^bb1:
  scf.execute_region {
    scf.execute_region {
      %slice = arm_sme.extract_tile_slice %tile[%tile_slice_index] : vector<[8]xi16> from vector<[8]x[8]xi16>
      scf.yield
    }
    scf.yield
  }
  cf.br ^bb2
^bb2:
  return
}
"#,
            custom: r#"module {
  func.func @rich(%arg0: i1, %arg1: vector<[8]x[8]xi16>, %arg2: index) {
    cf.cond_br %arg0, ^bb1, ^bb2
  ^bb1:  // pred: ^bb0
    scf.execute_region {
      scf.execute_region {
        %0 = arm_sme.extract_tile_slice %arg1[%arg2] : vector<[8]xi16> from vector<[8]x[8]xi16>
        scf.yield
      }
      scf.yield
    }
    cf.br ^bb2
  ^bb2:  // 2 preds: ^bb0, ^bb1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, vector<[8]x[8]xi16>, index) -> (), sym_name = "rich"}> ({
  ^bb0(%arg0: i1, %arg1: vector<[8]x[8]xi16>, %arg2: index):
    "cf.cond_br"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb1:  // pred: ^bb0
    "scf.execute_region"() ({
      "scf.execute_region"() ({
        %0 = "arm_sme.extract_tile_slice"(%arg1, %arg2) <{layout = #arm_sme.layout<horizontal>}> : (vector<[8]x[8]xi16>, index) -> vector<[8]xi16>
        "scf.yield"() : () -> ()
      }) : () -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "cf.br"()[^bb2] : () -> ()
  ^bb2:  // 2 preds: ^bb0, ^bb1
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
