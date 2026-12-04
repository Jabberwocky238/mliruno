#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.yield`: loop yield and termination operation
///
/// "omp.yield" yields SSA values from the OpenMP dialect op region and
/// terminates the region. The semantics of how the values are yielded is
/// defined by the parent operation.
#[mlir::op(
    "omp.yield",
    format = "(`(` $results^ `:` type($results) `)`)? attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            AtomicUpdateOp,
            AtomicCompareOp,
            DeclareReductionOp,
            LoopNestOp,
            PrivateClauseOp,
            IteratorOp
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(results_ty)]
    pub results: Vec<ValueId>,
    pub results_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"omp.private {type = firstprivate} @y.privatizer : index copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  omp.yield(%arg0 : !llvm.ptr)
}
"#,
            custom: r#"module {
  omp.private {type = firstprivate} @y.privatizer : index copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "y.privatizer", type = index}> ({
  }, {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.yield"(%arg0) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"omp.private {type = private} @x.privatizer : memref<?xf32> init {
^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
  omp.yield(%arg0 : memref<?xf32>)
}
"#,
            custom: r#"module {
  omp.private {type = private} @x.privatizer : memref<?xf32> init {
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    omp.yield(%arg0 : memref<?xf32>)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "x.privatizer", type = memref<?xf32>}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    "omp.yield"(%arg0) : (memref<?xf32>) -> ()
  }, {
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"llvm.func @omp_atomic_update_ordering(%x:!llvm.ptr, %expr: i32) {
  omp.atomic.update %x : !llvm.ptr {
  ^bb0(%xval: i32):
    %newval = llvm.shl %expr, %xval : i32
    omp.yield(%newval : i32)
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_atomic_update_ordering(%arg0: !llvm.ptr, %arg1: i32) {
    omp.atomic.update %arg0 : !llvm.ptr {
    ^bb0(%arg2: i32):
      %0 = llvm.shl %arg1, %arg2 : i32
      omp.yield(%0 : i32)
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_atomic_update_ordering", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i32):
    "omp.atomic.update"(%arg0) ({
    ^bb0(%arg2: i32):
      %0 = "llvm.shl"(%arg1, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "omp.yield"(%0) : (i32) -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify yield_cover_0 {
            input: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "y.privatizer", type = index}> ({
  }, {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.yield"() : () -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"Invalid yielded value. Expected type: '!llvm.ptr', got: None"#,
        }
    }
}
