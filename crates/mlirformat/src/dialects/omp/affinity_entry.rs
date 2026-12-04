#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The omp ops of a custom form of MLIR's C++ (`OpenMPDialect.cpp`): their clauses, written in
// any order and printed in the order of the op's clause list, and the clauses that bind the
// arguments of the entry block (`private(@p %x -> %arg : t)`) before the region


// ---- from omp.gen.rs ----

/// `omp.affinity_entry`: OpenMP affinity clause entry value
#[mlir::op(
    "omp.affinity_entry",
    format = "$addr `,` $len `:` `(` type($addr) `,` type($len) `)` `->` qualified(type($entry)) attr-dict",
    results(entry),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "addr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "len" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "entry" = Tp::Dialect("omp.affinity_entry_ty")
    )
)]
pub struct AffinityEntryOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(len_ty)]
    pub len: ValueId,
    pub addr_ty: Type<'a>,
    pub len_ty: Type<'a>,
    #[dtype(strip = "omp.affinity_entry_ty")]
    pub entry: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept affinity_entry_accept_0 {
            input: r#"omp.private {type = private} @_QFEx_private_i32 : i32
llvm.func @nested_task_with_deps() {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "x"} : (i64) -> !llvm.ptr
  %2 = llvm.mlir.constant(1 : i64) : i64
  omp.parallel private(@_QFEx_private_i32 %1 -> %arg0 : !llvm.ptr) {
    omp.task depend(taskdependout -> %arg0 : !llvm.ptr) {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}







llvm.func @task_affinity_plain(%arr: !llvm.ptr {llvm.nocapture}) {
  %len = llvm.mlir.constant(4 : i64) : i64

  omp.parallel {
    omp.single {
      %ae = omp.affinity_entry %arr, %len
        : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>

      omp.task affinity(%ae : !omp.affinity_entry_ty<!llvm.ptr, i64>) {
        omp.terminator
      }
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @_QFEx_private_i32 : i32
  llvm.func @nested_task_with_deps() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    omp.parallel private(@_QFEx_private_i32 %1 -> %arg0 : !llvm.ptr) {
      omp.task depend(taskdependout -> %arg0 : !llvm.ptr) {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
  llvm.func @task_affinity_plain(%arg0: !llvm.ptr {llvm.nocapture}) {
    %0 = llvm.mlir.constant(4 : i64) : i64
    omp.parallel {
      omp.single {
        %1 = omp.affinity_entry %arg0, %0 : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>
        omp.task affinity(%1 : !omp.affinity_entry_ty<!llvm.ptr, i64>) {
          omp.terminator
        }
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEx_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nested_task_with_deps", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "x"} : (i64) -> !llvm.ptr
    %4 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "omp.parallel"(%3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEx_private_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.task"(%arg1) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependout)>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, arg_attrs = [{llvm.nocapture}], function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "task_affinity_plain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 4 : i64}> : () -> i64
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.single"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
        %1 = "omp.affinity_entry"(%arg0, %0) : (!llvm.ptr, i64) -> !omp.affinity_entry_ty<!llvm.ptr, i64>
        "omp.task"(%1) <{operandSegmentSizes = array<i32: 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
          "omp.terminator"() : () -> ()
        }) : (!omp.affinity_entry_ty<!llvm.ptr, i64>) -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
