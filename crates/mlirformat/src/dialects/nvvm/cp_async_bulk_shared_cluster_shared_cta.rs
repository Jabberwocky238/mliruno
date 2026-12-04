#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.cp.async.bulk.shared.cluster.shared.cta`: Async bulk copy from Shared CTA memory to Shared cluster memory
///
/// Initiates an asynchronous copy operation from Shared CTA memory to Shared
/// cluster memory.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#data-movement-and-conversion-instructions-cp-async-bulk)
#[mlir::op(
    "nvvm.cp.async.bulk.shared.cluster.shared.cta",
    format = "$dstMem `,` $srcMem `,` $mbar `,` $size attr-dict `:` type($dstMem) `,` type($srcMem)",
    kinds(operands = [
        K::Any,
        K::Any,
        K::Any,
        K::Integer
    ]),
    types(
        "dstMem" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(7)
        ]),
        "srcMem" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "mbar" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ]),
        "size" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct CpAsyncBulkSharedCTAToSharedClusterOp<'a> {
    #[slot(dst_mem_ty, name = "dstMem")]
    pub dst_mem: ValueId,
    #[slot(src_mem_ty, name = "srcMem")]
    pub src_mem: ValueId,
    #[slot(mbar_ty)]
    pub mbar: ValueId,
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(is = "!llvm.ptr<7>", strip = "llvm.ptr")]
    pub dst_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub src_mem_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub mbar_ty: Type<'a>,
    #[dtype(is = i32)]
    pub size_ty: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept cp_async_bulk_shared_cluster_shared_cta_upstream {
            input: r#"llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster(%dst : !llvm.ptr<7>, %src : !llvm.ptr<3>, %mbar : !llvm.ptr<3>, %size : i32) {
  nvvm.cp.async.bulk.shared.cluster.shared.cta %dst, %src, %mbar, %size : !llvm.ptr<7>, !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster(%arg0: !llvm.ptr<7>, %arg1: !llvm.ptr<3>, %arg2: !llvm.ptr<3>, %arg3: i32) {
    nvvm.cp.async.bulk.shared.cluster.shared.cta %arg0, %arg1, %arg2, %arg3 : <7>, <3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<7>, ptr<3>, ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_cp_async_bulk_shared_cta_to_shared_cluster", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<7>, %arg1: !llvm.ptr<3>, %arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.cp.async.bulk.shared.cluster.shared.cta"(%arg0, %arg1, %arg2, %arg3) : (!llvm.ptr<7>, !llvm.ptr<3>, !llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
