#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.parallel`: parallel construct
///
/// The parallel construct includes a region of code which is to be executed
/// by a team of threads.
///
/// The optional `if_expr` parameter specifies a boolean result of a conditional
/// check. If this value is 1 or is not provided then the parallel region runs
/// as normal, if it is 0 then the parallel region is executed with one thread.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `num_threads` clause specifies the number of threads.
///
/// Multi-dimensional format (dims modifier):
/// - Multiple values can be specified for multi-dimensional thread counts.
/// - The number of dimensions is derived from the number of values.
/// - Values can have different integer types.
/// - Format: `num_threads(%v1, %v2, ... : type1, type2, ...)`
/// - Example: `num_threads(%n, %m : i32, i64)`
///
/// Single value format:
/// - A single value specifies the number of threads.
/// - Format: `num_threads(%value : type)`
/// - Example: `num_threads(%n : i32)`
///
/// The optional `proc_bind_kind` attribute controls the thread affinity for the
/// execution of the parallel region.
///
/// Reductions can be performed by specifying the reduction modifer
/// (`default`, `inscan` or `task`) in `reduction_mod`, reduction accumulator
/// variables in `reduction_vars`, symbols referring to reduction declarations
/// in the `reduction_syms` attribute, and whether the reduction variable
/// should be passed into the reduction region by value or by reference in
/// `reduction_byref`. Each reduction is identified by the accumulator it uses
/// and accumulators must not be repeated in the same reduction. A private
/// variable corresponding to the accumulator is used in place of the
/// accumulator inside the body of the operation. The reduction declaration
/// specifies how to combine the values from each iteration, section, team,
/// thread or simd lane defined by the operation's region into the final value,
/// which is available in the accumulator after they all complete.
///
/// Generic form only (directive `custom<PrivateReductionRegion>`).
#[mlir::op("omp.parallel", traits(AttrSizedOperandSegments, AutomaticAllocationScope, HasRecursiveMemoryEffects), ods("private_needs_barrier" = C::Unit, "proc_bind_kind" = C::DialectCases("omp.procbindkind", Pick::OneOf(&["primary", "master", "close", "spread"])), "reduction_mod" = C::DialectCases("omp.reduction_modifier", Pick::OneOf(&["defaultmod", "inscan", "task"])), "reduction_byref" = C::DenseArray { elem: Elem::Int(1), order: None, min: None }))]
pub struct ParallelOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(num_threads_vars_ty)]
    pub num_threads_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<procbindkind")]
    pub proc_bind_kind: Option<Attribute<'a>>,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub num_threads_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parallel_accept_0 {
            input: r#"llvm.func @parallel_infinite_loop() -> () {
  omp.parallel {
    llvm.br ^bb1
  ^bb1:
    llvm.br ^bb1
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @parallel_infinite_loop() {
    omp.parallel {
      llvm.br ^bb1
    ^bb1:  // 2 preds: ^bb0, ^bb1
      llvm.br ^bb1
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "parallel_infinite_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb1
      "llvm.br"()[^bb1] : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_1 {
            input: r#"llvm.func @scope_basic() {
  omp.parallel {
    omp.scope {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @scope_basic() {
    omp.parallel {
      omp.scope {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "scope_basic", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.scope"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_2 {
            input: r#"llvm.func @scope_nowait() {
  omp.parallel {
    omp.scope nowait {
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @scope_nowait() {
    omp.parallel {
      omp.scope nowait {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "scope_nowait", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.scope"() <{nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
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
