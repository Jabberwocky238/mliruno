#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.mbarrier.inval`: MBarrier Invalidation Operation
///
/// The `nvvm.mbarrier.inval` operation invalidates an *mbarrier object* at the
/// specified memory location.
///
/// This operation marks the *mbarrier object* as invalid, making it safe to repurpose
/// the memory location for other uses or to reinitialize it as a new *mbarrier object*.
/// It is undefined behavior if the *mbarrier object* is already invalid.
///
/// The operation takes the following operand:
/// - `addr`: A pointer to the memory location of the *mbarrier object*. The `addr`
///   must be a pointer to generic or shared::cta memory. When it is generic, the
///   underlying address must be within the shared::cta memory space; otherwise
///   the behavior is undefined.
///
/// [For more information, see PTX ISA](https://docs.nvidia.com/cuda/parallel-thread-execution/index.html#parallel-synchronization-and-communication-instructions-mbarrier-inval)
#[mlir::op(
    "nvvm.mbarrier.inval",
    format = "$addr attr-dict `:` qualified(type($addr))",
    types("addr" = Tp::Or(&[
        Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(0)
        ]),
        Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ])
    ]))
)]
pub struct MBarrierInvalOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    pub addr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbarrier_inval_accept_0 {
            input: r#"llvm.func @cp_async_mbarrier_arrive(%bar_shared: !llvm.ptr<3>, %bar_gen: !llvm.ptr) {
  nvvm.cp.async.mbarrier.arrive %bar_gen : !llvm.ptr
  nvvm.cp.async.mbarrier.arrive %bar_gen {noinc = true} : !llvm.ptr
  nvvm.cp.async.mbarrier.arrive %bar_shared : !llvm.ptr<3>
  nvvm.cp.async.mbarrier.arrive %bar_shared {noinc = true} : !llvm.ptr<3>
  llvm.return
}

llvm.func @mbarrier_init_generic(%barrier: !llvm.ptr) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  nvvm.mbarrier.init %barrier, %count : !llvm.ptr, i32
  llvm.return
}

llvm.func @mbarrier_init_shared(%barrier: !llvm.ptr<3>) {
  %count = nvvm.read.ptx.sreg.ntid.x : i32
  nvvm.mbarrier.init %barrier, %count : !llvm.ptr<3>, i32
  llvm.return
}

llvm.func @mbarrier_inval_generic(%barrier: !llvm.ptr) {
  nvvm.mbarrier.inval %barrier : !llvm.ptr
  llvm.return
}

llvm.func @mbarrier_inval_shared(%barrier: !llvm.ptr<3>) {
  nvvm.mbarrier.inval %barrier : !llvm.ptr<3>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @cp_async_mbarrier_arrive(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr) {
    nvvm.cp.async.mbarrier.arrive %arg1 : !llvm.ptr
    nvvm.cp.async.mbarrier.arrive %arg1 {noinc = true} : !llvm.ptr
    nvvm.cp.async.mbarrier.arrive %arg0 : !llvm.ptr<3>
    nvvm.cp.async.mbarrier.arrive %arg0 {noinc = true} : !llvm.ptr<3>
    llvm.return
  }
  llvm.func @mbarrier_init_generic(%arg0: !llvm.ptr) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    nvvm.mbarrier.init %arg0, %0 : !llvm.ptr, i32
    llvm.return
  }
  llvm.func @mbarrier_init_shared(%arg0: !llvm.ptr<3>) {
    %0 = nvvm.read.ptx.sreg.ntid.x : i32
    nvvm.mbarrier.init %arg0, %0 : !llvm.ptr<3>, i32
    llvm.return
  }
  llvm.func @mbarrier_inval_generic(%arg0: !llvm.ptr) {
    nvvm.mbarrier.inval %arg0 : !llvm.ptr
    llvm.return
  }
  llvm.func @mbarrier_inval_shared(%arg0: !llvm.ptr<3>) {
    nvvm.mbarrier.inval %arg0 : !llvm.ptr<3>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>, ptr)>, linkage = #llvm.linkage<external>, sym_name = "cp_async_mbarrier_arrive", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg4: !llvm.ptr<3>, %arg5: !llvm.ptr):
    "nvvm.cp.async.mbarrier.arrive"(%arg5) <{noinc = false}> : (!llvm.ptr) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg5) <{noinc = true}> : (!llvm.ptr) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg4) <{noinc = false}> : (!llvm.ptr<3>) -> ()
    "nvvm.cp.async.mbarrier.arrive"(%arg4) <{noinc = true}> : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_init_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg3: !llvm.ptr):
    %1 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    "nvvm.mbarrier.init"(%arg3, %1) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_init_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg2: !llvm.ptr<3>):
    %0 = "nvvm.read.ptx.sreg.ntid.x"() : () -> i32
    "nvvm.mbarrier.init"(%arg2, %0) : (!llvm.ptr<3>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_inval_generic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg1: !llvm.ptr):
    "nvvm.mbarrier.inval"(%arg1) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "mbarrier_inval_shared", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    "nvvm.mbarrier.inval"(%arg0) : (!llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
