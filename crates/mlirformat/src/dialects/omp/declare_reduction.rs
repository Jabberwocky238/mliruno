#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.declare_reduction`: declares a reduction kind
///
/// Declares an OpenMP reduction kind. This requires two mandatory and four
/// optional regions.
///
///   1. The optional alloc region specifies how to allocate the thread-local
///      reduction value. This region should not contain control flow and all
///      IR should be suitable for inlining straight into an entry block. In
///      the common case this is expected to contain only allocas. It is
///      expected to `omp.yield` the allocated value on all control paths.
///      If allocation is conditional (e.g. only allocate if the mold is
///      allocated), this should be done in the initilizer region and this
///      region not included. The alloc region is not used for by-value
///      reductions (where allocation is implicit).
///   2. The initializer region specifies how to initialize the thread-local
///      reduction value. This is usually the neutral element of the reduction.
///      For convenience, the region has an argument that contains the value
///      of the reduction accumulator at the start of the reduction. If an alloc
///      region is specified, there is a second block argument containing the
///      address of the allocated memory. The initializer region is expected to
///      `omp.yield` the new value on all control flow paths.
///   3. The reduction region specifies how to combine two values into one, i.e.
///      the reduction operator. It accepts the two values as arguments and is
///      expected to `omp.yield` the combined value on all control flow paths.
///   4. The atomic reduction region is optional and specifies how two values
///      can be combined atomically given local accumulator variables. It is
///      expected to store the combined value in the first accumulator variable.
///   5. The cleanup region is optional and specifies how to clean up any memory
///      allocated by the initializer region. The region has an argument that
///      contains the value of the thread-local reduction accumulator. This will
///      be executed after the reduction has completed.
///   6. The DataPtrPtr region specifies how to access the base address of a
///      descriptor. This is used, in particular, for GPU reductions in order
///      know where partial reduction results are stored in remote lanes.
///
/// Note that the MLIR type system does not allow for type-polymorphic
/// reductions. Separate reduction declarations should be created for different
/// element and accumulator types.
///
/// For initializer and reduction regions, the operand to `omp.yield` must
/// match the parent operation's results.
///
/// * `$byref_element_type`: For by-ref reductions, we want to keep track of the
///   boxed/allocated type.  For example, for a `real, allocatable` variable,
///   `real` should be stored in this attribute.
#[mlir::op(
    "omp.declare_reduction",
    format = "$sym_name `:` $type attr-dict-with-keyword (`alloc` $allocRegion^)? `init` $initializerRegion `combiner` $reductionRegion (`atomic` $atomicReductionRegion^)? (`cleanup` $cleanupRegion^)? (`data_ptr_ptr` $dataPtrPtrRegion^)?",
    traits(IsIsolatedFromAbove),
    ods(
        "sym_name" = C::Str,
        "type" = C::Type(None),
        "byref_element_type" = C::Type(None)
    )
)]
pub struct DeclareReductionOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub byref_element_type: Option<Attribute<'a>>,
    #[region(name = "allocRegion")]
    pub alloc_region: RegionId,
    #[region(name = "initializerRegion")]
    pub initializer_region: RegionId,
    #[region(name = "reductionRegion")]
    pub reduction_region: RegionId,
    #[region(name = "atomicReductionRegion")]
    pub atomic_reduction_region: RegionId,
    #[region(name = "cleanupRegion")]
    pub cleanup_region: RegionId,
    #[region(name = "dataPtrPtrRegion")]
    pub data_ptr_ptr_region: RegionId,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_reduction_accept_0 {
            input: r#"omp.declare_reduction @keep_ptr : !llvm.ptr
init {
^bb0(%mold: !llvm.ptr):
  omp.yield(%mold : !llvm.ptr)
}
combiner {
^bb0(%a: !llvm.ptr, %b: !llvm.ptr):
  omp.yield(%a : !llvm.ptr)
}

llvm.func @taskgroup_task_reduction_ptr(%x: !llvm.ptr) {
  omp.taskgroup task_reduction(@keep_ptr %x -> %prv : !llvm.ptr) {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.declare_reduction @keep_ptr : !llvm.ptr init {
  ^bb0(%arg0: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  } combiner {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }
  llvm.func @taskgroup_task_reduction_ptr(%arg0: !llvm.ptr) {
    omp.taskgroup task_reduction(@keep_ptr %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "keep_ptr", type = !llvm.ptr}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr):
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    "omp.yield"(%arg2) : (!llvm.ptr) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_task_reduction_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1>, task_reduction_byref = array<i1: false>, task_reduction_syms = [@keep_ptr]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_reduction_accept_1 {
            input: r#"omp.declare_reduction @add_i32 : i32
init {
^bb0(%arg0: i32):
  %c0 = llvm.mlir.constant(0 : i32) : i32
  omp.yield(%c0 : i32)
}
combiner {
^bb0(%arg0: i32, %arg1: i32):
  %s = llvm.add %arg0, %arg1 : i32
  omp.yield(%s : i32)
}

llvm.func @parallel_task_reduction(%x: !llvm.ptr) {
  omp.parallel reduction(mod: task, @add_i32 %x -> %prv : !llvm.ptr) {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_i32 : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  llvm.func @parallel_task_reduction(%arg0: !llvm.ptr) {
    omp.parallel reduction(mod: task, @add_i32 %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg4: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg2: i32, %arg3: i32):
    %0 = "llvm.add"(%arg2, %arg3) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "parallel_task_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.parallel"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(task)>, reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_reduction_accept_2 {
            input: r#"omp.declare_reduction @add_i32 : i32
init {
^bb0(%arg0: i32):
  %c0 = llvm.mlir.constant(0 : i32) : i32
  omp.yield(%c0 : i32)
}
combiner {
^bb0(%arg0: i32, %arg1: i32):
  %s = llvm.add %arg0, %arg1 : i32
  omp.yield(%s : i32)
}

llvm.func @taskgroup_task_reduction_single(%x: !llvm.ptr) {
  omp.taskgroup task_reduction(@add_i32 %x -> %prv : !llvm.ptr) {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_i32 : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  llvm.func @taskgroup_task_reduction_single(%arg0: !llvm.ptr) {
    omp.taskgroup task_reduction(@add_i32 %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg4: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg2: i32, %arg3: i32):
    %0 = "llvm.add"(%arg2, %arg3) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_task_reduction_single", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1>, task_reduction_byref = array<i1: false>, task_reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept declare_reduction_cover_0 {
            input: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "keep_ptr", type = !llvm.ptr, byref_element_type = i32}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr):
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    "omp.yield"(%arg2) : (!llvm.ptr) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_task_reduction_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1>, task_reduction_byref = array<i1: false>, task_reduction_syms = [@keep_ptr]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  omp.declare_reduction @keep_ptr : !llvm.ptr attributes {byref_element_type = i32} init {
  ^bb0(%arg0: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  } combiner {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }
  llvm.func @taskgroup_task_reduction_ptr(%arg0: !llvm.ptr) {
    omp.taskgroup task_reduction(@keep_ptr %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{byref_element_type = i32, sym_name = "keep_ptr", type = !llvm.ptr}> ({
  }, {
  ^bb0(%arg4: !llvm.ptr):
    "omp.yield"(%arg4) : (!llvm.ptr) -> ()
  }, {
  ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
    "omp.yield"(%arg2) : (!llvm.ptr) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_task_reduction_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.taskgroup"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1>, task_reduction_byref = array<i1: false>, task_reduction_syms = [@keep_ptr]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for DeclareReductionOp<'a> {}
