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
#[mlir::op("nvvm.cp.async.bulk.tensor.shared.cluster.global", format = "$dstMem `,` $tmaDescriptor `,` $mbar `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]` )? (`multicast_mask` `=` $multicastMask^)? (`l2_cache_hint` `=` $l2CacheHint^)? (`predicate` `=` $predicate^)? attr-dict `:` type($dstMem) `,` type($tmaDescriptor)", traits(AttrSizedOperandSegments, NVVMRequiresSM = [900]), ods("mode" = C::DialectCases("nvvm.tma_load_mode", Pick::OneOf(&["tile", "im2col", "im2col_w", "im2col_w_128", "tile_gather4"])), "isCTAOnly" = C::Bool, "group" = C::DialectCases("nvvm.cta_group", Pick::OneOf(&["cta_1", "cta_2"]))))]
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
    }
}
