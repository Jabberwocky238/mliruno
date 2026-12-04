#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Initiates an asynchronous prefetch operation on the tensor data from global
/// memory to L2 cache. This Op supports all the load modes specified in
/// `TMALoadMode`.
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk-prefetch-tensor)
#[mlir::op(
    "nvvm.cp.async.bulk.tensor.prefetch",
    verifier,
    format = "$tmaDescriptor `,` `box` `[`$coordinates `]` (`im2col` `[` $im2colOffsets^ `]`)? (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($tmaDescriptor)",
    traits(AttrSizedOperandSegments),
    ods("mode" = C::DialectCases(
        "nvvm.tma_load_mode",
        Pick::OneOf(&[
            "tile",
            "im2col",
            "im2col_w",
            "im2col_w_128",
            "tile_gather4"
        ])
    )),
    types(
        "tmaDescriptor" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(0)
        ]),
        "coordinates" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "im2colOffsets" = Tp::Int(
            Some(16),
            Some(Sign::Signless)
        ),
        "l2CacheHint" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct CpAsyncBulkTensorPrefetchOp<'a> {
    #[slot(tma_descriptor_ty, name = "tmaDescriptor")]
    pub tma_descriptor: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(im2col_offsets_ty, name = "im2colOffsets")]
    pub im2col_offsets: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[attr(dialect = "nvvm.tma_load_mode", default = "<tile>")]
    pub mode: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr", strip = "llvm.ptr")]
    pub tma_descriptor_ty: Type<'a>,
    #[dtype(is = i32)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i16)]
    pub im2col_offsets_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CpAsyncBulkTensorPrefetchOp<'a> {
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
        accept cp_async_bulk_tensor_prefetch_upstream {
            input: r#"llvm.func @tma_prefetch_1d(%tma_desc : !llvm.ptr, %d0 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0] l2_cache_hint = %ch : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_prefetch_1d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1] l2_cache_hint = %arg2 : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_1d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 0>}> : (!llvm.ptr, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 1>}> : (!llvm.ptr, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cp_async_bulk_tensor_prefetch_cover_0 {
            input: r#"llvm.func @tma_prefetch_3d(%tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %d2 : i32, %off0 : i16, %off1 : i16, %ch : i64) {
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] l2_cache_hint = %ch : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr

  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  nvvm.cp.async.bulk.tensor.prefetch %tma_desc, box[%d0, %d1, %d2] im2col[%off0, %off1] l2_cache_hint = %ch {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_prefetch_3d(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i16, %arg5: i16, %arg6: i64) {
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] l2_cache_hint = %arg6 : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4] {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col_w>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    nvvm.cp.async.bulk.tensor.prefetch %arg0, box[%arg1, %arg2, %arg3] im2col[%arg4, %arg5] l2_cache_hint = %arg6 {mode = #nvvm.tma_load_mode<im2col_w_128>} : !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i32, i32, i16, i16, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_3d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i32, %arg3: i32, %arg4: i16, %arg5: i16, %arg6: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 3, 0, 0>}> : (!llvm.ptr, i32, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg6) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 3, 0, 1>}> : (!llvm.ptr, i32, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 3, 1, 0>}> : (!llvm.ptr, i32, i32, i32, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg6) <{mode = #nvvm.tma_load_mode<im2col>, operandSegmentSizes = array<i32: 1, 3, 1, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 3, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{mode = #nvvm.tma_load_mode<im2col_w>, operandSegmentSizes = array<i32: 1, 3, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i16, i64) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 3, 2, 0>}> : (!llvm.ptr, i32, i32, i32, i16, i16) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2, %arg3, %arg4, %arg5, %arg6) <{mode = #nvvm.tma_load_mode<im2col_w_128>, operandSegmentSizes = array<i32: 1, 3, 2, 1>}> : (!llvm.ptr, i32, i32, i32, i16, i16, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cp_async_bulk_tensor_prefetch_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_prefetch_1d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32, %arg2: i64):
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 0, 0, 0>}> : (!llvm.ptr) -> ()
    "nvvm.cp.async.bulk.tensor.prefetch"(%arg0, %arg1, %arg2) <{mode = #nvvm.tma_load_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 1>}> : (!llvm.ptr, i32, i64) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expects coordinates between 1 to 5 dimension"#,
        }
    }
}
