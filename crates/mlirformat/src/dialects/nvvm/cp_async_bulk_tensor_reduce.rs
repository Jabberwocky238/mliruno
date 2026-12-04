#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Initiates an asynchronous reduction operation of tensor data in
/// global memory with tensor data in shared memory.
///
/// The `mode` attribute indicates whether the copy mode is tile or im2col.
/// The `redOp` attribute specifies the reduction operations applied.
/// The supported reduction operations are:
/// {add, min, max, inc, dec, and, or, xor}
///
/// The `l2CacheHint` operand is optional, and it is used to specify cache
/// eviction policy that may be used during the memory access.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-reduce-async-bulk-tensor)
#[mlir::op(
    "nvvm.cp.async.bulk.tensor.reduce",
    verifier,
    format = "$tmaDescriptor `,` $srcMem `,` `box` `[`$coordinates `]` (`l2_cache_hint` `=` $l2CacheHint^)? attr-dict `:` type($tmaDescriptor) `,` type($srcMem)",
    traits(AttrSizedOperandSegments),
    ods(
        "redKind" = C::DialectCases(
            "nvvm.tma_redux_kind",
            Pick::OneOf(&[
                "add",
                "max",
                "min",
                "inc",
                "dec",
                "and",
                "or",
                "xor"
            ])
        ),
        "mode" = C::DialectCases(
            "nvvm.tma_store_mode",
            Pick::OneOf(&[
                "tile",
                "im2col",
                "tile_scatter4"
            ])
        )
    ),
    types(
        "tmaDescriptor" = Tp::Dialect("llvm.ptr"),
        "srcMem" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "coordinates" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "l2CacheHint" = Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    )
)]
pub struct CpAsyncBulkTensorReduceOp<'a> {
    #[slot(tma_descriptor_ty, name = "tmaDescriptor")]
    pub tma_descriptor: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(coordinates_ty)]
    pub coordinates: Vec<ValueId>,
    #[slot(l2_cache_hint_ty, name = "l2CacheHint")]
    pub l2_cache_hint: Vec<ValueId>,
    #[attr(name = "redKind", dialect = "nvvm.tma_redux_kind")]
    pub red_kind: Attribute<'a>,
    #[attr(dialect = "nvvm.tma_store_mode", default = "<tile>")]
    pub mode: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub tma_descriptor_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = i32)]
    pub coordinates_ty: Type<'a>,
    #[dtype(is = i64)]
    pub l2_cache_hint_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for CpAsyncBulkTensorReduceOp<'a> {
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
        accept cp_async_bulk_tensor_reduce_upstream {
            input: r#"llvm.func @tma_store_reduce_2d(%src : !llvm.ptr<3>, %tma_desc : !llvm.ptr, %d0 : i32, %d1 : i32, %ch : i64) {
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<or>}  : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] l2_cache_hint = %ch {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, !llvm.ptr<3>

  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<or>}  : !llvm.ptr, !llvm.ptr<3>
  nvvm.cp.async.bulk.tensor.reduce %tma_desc, %src, box[%d0, %d1] {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tma_store_reduce_2d(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i64) {
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<or>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] l2_cache_hint = %arg4 {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<add>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<min>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<max>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<inc>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<dec>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<and>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<or>} : !llvm.ptr, <3>
    nvvm.cp.async.bulk.tensor.reduce %arg1, %arg0, box[%arg2, %arg3] {redKind = #nvvm.tma_redux_kind<xor>} : !llvm.ptr, <3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr, i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_store_reduce_2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i64):
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify cp_async_bulk_tensor_reduce_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr, i32, i32, i64)>, linkage = #llvm.linkage<external>, sym_name = "tma_store_reduce_2d", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr, %arg2: i32, %arg3: i32, %arg4: i64):
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 0, 1>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3, %arg4) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 1>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32, i64) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<add>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<min>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<max>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<inc>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<dec>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<and>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<or>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "nvvm.cp.async.bulk.tensor.reduce"(%arg1, %arg0, %arg2, %arg3) <{mode = #nvvm.tma_store_mode<tile>, operandSegmentSizes = array<i32: 1, 1, 2, 0>, redKind = #nvvm.tma_redux_kind<xor>}> : (!llvm.ptr, !llvm.ptr<3>, i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expects coordinates between 1 to 5 dimension"#,
        }
    }
}
