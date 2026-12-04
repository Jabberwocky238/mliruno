#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tcgen05.relinquish_alloc_permit`: Tcgen05 Op to relinquish the right to allocate
///
/// The `tcgen05.relinquish_alloc_permit` Op specifies that the CTA
/// of the executing thread is relinquishing the right to allocate
/// Tensor Memory. So, it is illegal for a CTA to perform `tcgen05.alloc`
/// after any of its constituent threads execute `tcgen05.relinquish_alloc_permit`.
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/#tcgen05-memory-alloc-manage-instructions)
#[mlir::op(
    "nvvm.tcgen05.relinquish_alloc_permit",
    format = "attr-dict",
    traits(NVVMRequiresSM = [
        1002,
        1012,
        1102
    ]),
    ods("group" = C::DialectCases(
        "nvvm.cta_group",
        Pick::OneOf(&[
            "cta_1",
            "cta_2"
        ])
    ))
)]
pub struct Tcgen05RelinquishAllocPermitOp<'a> {
    #[attr(dialect = "nvvm.cta_group", default = "<cta_1>")]
    pub group: Option<Attribute<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tcgen05_relinquish_alloc_permit_accept_0 {
            input: r#"llvm.func @llvm_nvvm_tcgen05_alloc(%addr : !llvm.ptr, %ncols : i32) {
  nvvm.tcgen05.alloc %addr, %ncols : !llvm.ptr, i32

  nvvm.tcgen05.alloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_alloc_shared(%addr : !llvm.ptr<3>, %ncols : i32) {
  nvvm.tcgen05.alloc %addr, %ncols : !llvm.ptr<3>, i32

  nvvm.tcgen05.alloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_dealloc(%addr : !llvm.ptr<6>, %ncols : i32) {
  nvvm.tcgen05.dealloc %addr, %ncols : !llvm.ptr<6>, i32

  nvvm.tcgen05.dealloc %addr, %ncols {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>, i32
  llvm.return
}

llvm.func @llvm_nvvm_tcgen05_relinquish_alloc_permit() {
  nvvm.tcgen05.relinquish_alloc_permit

  nvvm.tcgen05.relinquish_alloc_permit {group = #nvvm.cta_group<cta_2>}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @llvm_nvvm_tcgen05_alloc(%arg0: !llvm.ptr, %arg1: i32) {
    nvvm.tcgen05.alloc %arg0, %arg1 : !llvm.ptr, i32
    nvvm.tcgen05.alloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_alloc_shared(%arg0: !llvm.ptr<3>, %arg1: i32) {
    nvvm.tcgen05.alloc %arg0, %arg1 : !llvm.ptr<3>, i32
    nvvm.tcgen05.alloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_dealloc(%arg0: !llvm.ptr<6>, %arg1: i32) {
    nvvm.tcgen05.dealloc %arg0, %arg1 : !llvm.ptr<6>, i32
    nvvm.tcgen05.dealloc %arg0, %arg1 {group = #nvvm.cta_group<cta_2>} : !llvm.ptr<6>, i32
    llvm.return
  }
  llvm.func @llvm_nvvm_tcgen05_relinquish_alloc_permit() {
    nvvm.tcgen05.relinquish_alloc_permit
    nvvm.tcgen05.relinquish_alloc_permit {group = #nvvm.cta_group<cta_2>}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_alloc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr, %arg5: i32):
    "nvvm.tcgen05.alloc"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr, i32) -> ()
    "nvvm.tcgen05.alloc"(%arg4, %arg5) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_alloc_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>, %arg3: i32):
    "nvvm.tcgen05.alloc"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<3>, i32) -> ()
    "nvvm.tcgen05.alloc"(%arg2, %arg3) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<6>, i32)>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_dealloc", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<6>, %arg1: i32):
    "nvvm.tcgen05.dealloc"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_1>}> : (!llvm.ptr<6>, i32) -> ()
    "nvvm.tcgen05.dealloc"(%arg0, %arg1) <{group = #nvvm.cta_group<cta_2>}> : (!llvm.ptr<6>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "llvm_nvvm_tcgen05_relinquish_alloc_permit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "nvvm.tcgen05.relinquish_alloc_permit"() <{group = #nvvm.cta_group<cta_1>}> : () -> ()
    "nvvm.tcgen05.relinquish_alloc_permit"() <{group = #nvvm.cta_group<cta_2>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
