#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Initiates an asynchronous copy operation on the tensor data from global
/// memory to shared::cluster (or) shared::cta memory. This Op supports all
/// the load modes specified in `TMALoadMode`.
///
/// The `multicastMask` operand is optional. When it is present, the Op copies
/// data from global memory to shared memory of multiple CTAs in the cluster.
/// Operand `multicastMask` specifies the destination CTAs in the cluster such
/// that each bit position in the 16-bit `multicastMask` operand corresponds to
/// the `nvvm.read.ptx.sreg.ctaid` of the destination CTA.
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// When the `isCTAOnly` attribute is set to true, the destination is
/// shared::cta only. Hence, `multicastMask` and `CTAGroup` are not applicable
/// when `isCTAOnly` is true.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-tensor)
#[mlir::op(
    "nvvm.cp.async.bulk.tensor.shared.cluster.global",
    verifier,
    format = "$dstMem `,` $tmaDescriptor `,` $mbar `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]`)? (`multicast_mask` `=` $multicastMask^)? (`l2_cache_hint` `=` $l2CacheHint^)? (`predicate` `=` $predicate^)? attr-dict `:` type($dstMem) `,` type($tmaDescriptor)",
    traits(
        AttrSizedOperandSegments,
        NVVMRequiresSM = [900]
    ),
    ods(
        "mode" = C::DialectCases(
            "nvvm.tma_load_mode",
            Pick::OneOf(&[
                "tile",
                "im2col",
                "im2col_w",
                "im2col_w_128",
                "tile_gather4"
            ])
        ),
        "isCTAOnly" = C::Bool,
        "group" = C::DialectCases(
            "nvvm.cta_group",
            Pick::OneOf(&[
                "cta_1",
                "cta_2"
            ])
        )
    ),
    types(
        "dstMem" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(7)
            ])
        ]),
        "tmaDescriptor" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(0)
        ]),
        "coordinates" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "mbar" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "im2colOffsets" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "multicastMask" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "l2CacheHint" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        "predicate" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct CpAsyncBulkTensorGlobalToSharedClusterOp<'a> {
    #[slot(dst_mem_ty, name = "dstMem")]
    pub dst_mem: ValueId,
    #[slot(tma_descriptor_ty, name = "tmaDescriptor")]
    pub tma_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(mbar_ty)]
    pub mbar: ValueId,
    #[slot(im2col_offsets_ty, name = "im2colOffsets")]
    pub im2col_offsets: Vec<ValueId>,
    #[slot(multicast_mask_ty, name = "multicastMask")]
    pub multicast_mask: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[slot(predicate_ty)]
    pub predicate: Vec<ValueId>,
    #[attr(dialect = "nvvm.tma_load_mode", default = "<tile>")]
    pub mode: Option<Attribute<'a>>,
    #[attr(name = "isCTAOnly", default = "false")]
    pub is_c_t_a_only: Option<Attribute<'a>>,
    #[attr(dialect = "nvvm.cta_group")]
    pub group: Option<Attribute<'a>>,
    pub dst_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr", strip = "llvm.ptr")]
    pub tma_descriptor_ty: Type<'a>,
    #[dtype(is = i32)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub mbar_ty: Type<'a>,
    #[dtype(is = i16)]
    pub im2col_offsets_ty: Type<'a>,
    #[dtype(is = i16)]
    pub multicast_mask_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
    #[dtype(is = i1)]
    pub predicate_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CpAsyncBulkTensorGlobalToSharedClusterOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some(n) = super::Rules::group_len(ssa, op, "coordinates")
                && !(1..=5).contains(&n)
            {
                return Err("expects coordinates between 1 to 5 dimension".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_bulk_tensor_shared_cluster_global_upstream {
            input: r#"func.func @tma_load_1d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0] predicate=%p : !llvm.ptr<7>, !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @tma_load_1d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] predicate = %arg4 : !llvm.ptr<7>, !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i1) -> (), sym_name = "tma_load_1d"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_tensor_shared_cluster_global_cover_0 {
            input: r#"func.func @tma_load_multicast1d(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %multicastMask : i16, %crd0: i32, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box [%crd0] multicast_mask = %multicastMask predicate=%p : !llvm.ptr<7>, !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @tma_load_multicast1d(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg4] multicast_mask = %arg3 predicate = %arg5 : !llvm.ptr<7>, !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i16, i32, i1) -> (), sym_name = "tma_load_multicast1d"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i16, %arg4: i32, %arg5: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg4, %arg2, %arg3, %arg5) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_tensor_shared_cluster_global_cover_1 {
            input: r#"func.func @tma_load_3d_all(%tmaDescriptor: !llvm.ptr, %dest : !llvm.ptr<7>, %barrier: !llvm.ptr<3>, %crd0: i32, %crd1: i32, %crd2: i32, %crd3: i32, %off0: i16, %off1: i16, %ctamask : i16, %cacheHint : i64, %p : i1) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tmaDescriptor,  %barrier, box[%crd0,%crd1,%crd2] im2col[%off0] multicast_mask = %ctamask l2_cache_hint = %cacheHint predicate = %p {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @tma_load_3d_all(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i16, %arg10: i64, %arg11: i1) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3, %arg4, %arg5] im2col[%arg7] multicast_mask = %arg9 l2_cache_hint = %arg10 predicate = %arg11 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr<7>, !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i32, i32, i32, i16, i16, i16, i64, i1) -> (), sym_name = "tma_load_3d_all"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i32, %arg5: i32, %arg6: i32, %arg7: i16, %arg8: i16, %arg9: i16, %arg10: i64, %arg11: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg4, %arg5, %arg2, %arg7, %arg9, %arg10, %arg11) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 1, 3, 1, 1, 1, 1, 1>}> : (!llvm.ptr<7>, !llvm.ptr, i32, i32, i32, !llvm.ptr<3>, i16, i16, i64, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_tensor_shared_cluster_global_cover_2 {
            input: r#"llvm.func @tma_load_1d_all_tile(%tma: !llvm.ptr, %dest: !llvm.ptr<3>, %bar: !llvm.ptr<3>, %crd0: i32, %cacheHint: i64) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] {isCTAOnly = true, mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<3>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] l2_cache_hint = %cacheHint {isCTAOnly = true, mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<3>, !llvm.ptr

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_load_1d_all_tile(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i64) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] {isCTAOnly = true} : !llvm.ptr<3>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] l2_cache_hint = %arg4 {isCTAOnly = true} : !llvm.ptr<3>, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<3>, ptr<3>, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_load_1d_all_tile", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<3>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i64):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2) <{isCTAOnly = true, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 0>}> : (!llvm.ptr<3>, !llvm.ptr, i32, !llvm.ptr<3>) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4) <{isCTAOnly = true, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 1, 0>}> : (!llvm.ptr<3>, !llvm.ptr, i32, !llvm.ptr<3>, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_tensor_shared_cluster_global_cover_3 {
            input: r#"llvm.func @tma_load_1d_all_tile(%tma: !llvm.ptr, %dest: !llvm.ptr<7>, %bar: !llvm.ptr<3>, %crd0: i32, %ctamask: i16, %cacheHint: i64) {
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] {mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask {mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>} : !llvm.ptr<7>, !llvm.ptr

  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr

  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
  nvvm.cp.async.bulk.tensor.shared.cluster.global %dest, %tma, %bar, box[%crd0] multicast_mask = %ctamask l2_cache_hint = %cacheHint {mode = #nvvm.tma_load_mode<tile>, group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_load_1d_all_tile(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i16, %arg5: i64) {
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] l2_cache_hint = %arg5 : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 l2_cache_hint = %arg5 : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] {group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] l2_cache_hint = %arg5 {group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 {group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 l2_cache_hint = %arg5 {group = #nvvm.cta_group<cta_1>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] l2_cache_hint = %arg5 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
    nvvm.cp.async.bulk.tensor.shared.cluster.global %arg1, %arg0, %arg2, box[%arg3] multicast_mask = %arg4 l2_cache_hint = %arg5 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<7>, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr<7>, ptr<3>, i32, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_load_1d_all_tile", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i16, %arg5: i64):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg5) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i64) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4, %arg5) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2) <{group = #nvvm.cta_group<cta_1>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg5) <{group = #nvvm.cta_group<cta_1>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i64) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4) <{group = #nvvm.cta_group<cta_1>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4, %arg5) <{group = #nvvm.cta_group<cta_1>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2) <{group = #nvvm.cta_group<cta_2>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg5) <{group = #nvvm.cta_group<cta_2>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 0, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i64) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4) <{group = #nvvm.cta_group<cta_2>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 0, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16) -> ()
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg3, %arg2, %arg4, %arg5) <{group = #nvvm.cta_group<cta_2>, isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 1, 1, 0, 1, 1, 0>}> : (!llvm.ptr<7>, !llvm.ptr, i32, !llvm.ptr<3>, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cp_async_bulk_tensor_shared_cluster_global_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr<7>, !llvm.ptr<3>, i32, i1) -> (), sym_name = "tma_load_1d"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr<7>, %arg2: !llvm.ptr<3>, %arg3: i32, %arg4: i1):
    "nvvm.cp.async.bulk.tensor.shared.cluster.global"(%arg1, %arg0, %arg2, %arg4) <{isCTAOnly = false, mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 1, 0, 0, 0, 1>}> : (!llvm.ptr<7>, !llvm.ptr, !llvm.ptr<3>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expects coordinates between 1 to 5 dimension"#,
        }
    }
}
