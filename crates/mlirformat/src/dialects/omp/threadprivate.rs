#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.threadprivate`: threadprivate directive
///
/// The threadprivate directive specifies that variables are replicated, with
/// each thread having its own copy.
///
/// The current implementation uses the OpenMP runtime to provide thread-local
/// storage (TLS). Using the TLS feature of the LLVM IR will be supported in
/// future.
///
/// This operation takes in the address of a symbol that represents the original
/// variable and returns the address of its TLS. All occurrences of
/// threadprivate variables in a parallel region should use the TLS returned by
/// this operation.
///
/// The `sym_addr` refers to the address of the symbol, which is a pointer to
/// the original variable.
#[mlir::op(
    "omp.threadprivate",
    format = "$sym_addr `:` type($sym_addr) `->` type($tls_addr) attr-dict",
    results(tls_addr),
    types(
        "sym_addr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "tls_addr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    ),
    matches("all of {sym_addr, tls_addr} have same type" = Same(
        What::Type,
        &[
            "sym_addr",
            "tls_addr"
        ]
    ))
)]
pub struct ThreadprivateOp<'a> {
    #[slot(tls_addr)]
    pub sym_addr: ValueId,
    pub tls_addr: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept threadprivate_accept_0 {
            input: r#"func.func @threadprivate(%a: !llvm.ptr) -> () {
  %1 = omp.threadprivate %a : !llvm.ptr -> !llvm.ptr
  return
}
"#,
            custom: r#"module {
  func.func @threadprivate(%arg0: !llvm.ptr) {
    %0 = omp.threadprivate %arg0 : !llvm.ptr -> !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "threadprivate"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "omp.threadprivate"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept threadprivate_accept_1 {
            input: r#"llvm.func @omp_threadprivate() {


  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.mlir.constant(2 : i32) : i32
  %2 = llvm.mlir.constant(3 : i32) : i32

  %3 = llvm.mlir.addressof @_QFsubEx : !llvm.ptr
  %4 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr

  llvm.store %0, %4 : i32, !llvm.ptr

  omp.parallel  {
    %5 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
    llvm.store %1, %5 : i32, !llvm.ptr
    omp.terminator
  }

  llvm.store %2, %4 : i32, !llvm.ptr
  llvm.return
}

llvm.mlir.global internal @_QFsubEx() : i32
"#,
            custom: r#"module {
  llvm.func @omp_threadprivate() {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.mlir.constant(2 : i32) : i32
    %2 = llvm.mlir.constant(3 : i32) : i32
    %3 = llvm.mlir.addressof @_QFsubEx : !llvm.ptr
    %4 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
    llvm.store %0, %4 : i32, !llvm.ptr
    omp.parallel {
      %5 = omp.threadprivate %3 : !llvm.ptr -> !llvm.ptr
      llvm.store %1, %5 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.store %2, %4 : i32, !llvm.ptr
    llvm.return
  }
  llvm.mlir.global internal @_QFsubEx() {addr_space = 0 : i32} : i32
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_threadprivate", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
    %2 = "llvm.mlir.constant"() <{value = 3 : i32}> : () -> i32
    %3 = "llvm.mlir.addressof"() <{global_name = @_QFsubEx}> : () -> !llvm.ptr
    %4 = "omp.threadprivate"(%3) : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%0, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      %5 = "omp.threadprivate"(%3) : (!llvm.ptr) -> !llvm.ptr
      "llvm.store"(%1, %5) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.store"(%2, %4) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<internal>, sym_name = "_QFsubEx", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
