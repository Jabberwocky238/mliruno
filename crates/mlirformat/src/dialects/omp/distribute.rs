#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.distribute`: distribute construct
///
/// The distribute construct specifies that the iterations of one or more loops
/// (optionally specified using collapse clause) will be executed by the
/// initial teams in the context of their implicit tasks. The loops that the
/// distribute op is associated with starts with the outermost loop enclosed by
/// the distribute op region and going down the loop nest toward the innermost
/// loop. The iterations are distributed across the initial threads of all
/// initial teams that execute the teams region to which the distribute region
/// binds.
///
/// The distribute loop construct specifies that the iterations of the loop(s)
/// will be executed in parallel by threads in the current context. These
/// iterations are spread across threads that already exist in the enclosing
/// region.
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```mlir
/// omp.distribute <clauses> {
///   omp.loop_nest (%i1, %i2) : index = (%c0, %c0) to (%c10, %c10) step (%c1, %c1) {
///     %a = load %arrA[%i1, %i2] : memref<?x?xf32>
///     %b = load %arrB[%i1, %i2] : memref<?x?xf32>
///     %sum = arith.addf %a, %b : f32
///     store %sum, %arrC[%i1, %i2] : memref<?x?xf32>
///     omp.yield
///   }
/// }
/// ```
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `dist_schedule_static` attribute specifies the schedule for this loop,
/// determining how the loop is distributed across the various teams. The
/// optional `dist_schedule_chunk_size` associated with this determines further
/// controls this distribution.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
/// Generic form only (directive `custom<OrderClause>`).
#[mlir::op("omp.distribute", traits(AttrSizedOperandSegments, HasRecursiveMemoryEffects, NoTerminator, SingleBlock), ods("dist_schedule_static" = C::Unit, "order" = C::DialectCases("omp.orderkind", Pick::OneOf(&["concurrent"])), "order_mod" = C::DialectCases("omp.order_mod", Pick::OneOf(&["reproducible", "unconstrained"])), "private_needs_barrier" = C::Unit))]
pub struct DistributeOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(dist_schedule_chunk_size_ty)]
    pub dist_schedule_chunk_size: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    pub dist_schedule_static: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub dist_schedule_chunk_size_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept distribute_accept_0 {
            input: r#"llvm.func @distribute_dist_schedule(%lb : i32, %ub : i32, %step : i32, %x : i32) {
  omp.distribute dist_schedule_static {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @distribute_dist_schedule(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
    omp.distribute dist_schedule_static {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "distribute_dist_schedule", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.distribute"() <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_accept_1 {
            input: r#"func.func @omp_distribute(%arg0 : index) -> () {
  omp.distribute dist_schedule_static dist_schedule_chunk_size(%arg0 : index) {
    omp.loop_nest (%iv) : index = (%arg0) to (%arg0) step (%arg0) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_distribute(%arg0: index) {
    omp.distribute dist_schedule_static dist_schedule_chunk_size(%arg0 : index) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_distribute"}> ({
  ^bb0(%arg0: index):
    "omp.distribute"(%arg0) <{dist_schedule_static, operandSegmentSizes = array<i32: 0, 0, 1, 0>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept distribute_accept_2 {
            input: r#"llvm.func @distribute() {
  %0 = llvm.mlir.constant(42 : index) : i64
  %1 = llvm.mlir.constant(10 : index) : i64
  %2 = llvm.mlir.constant(1 : index) : i64
  omp.distribute {
    omp.loop_nest (%arg1) : i64 = (%1) to (%0) step (%2) {
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @distribute() {
    %0 = llvm.mlir.constant(42 : index) : i64
    %1 = llvm.mlir.constant(10 : index) : i64
    %2 = llvm.mlir.constant(1 : index) : i64
    omp.distribute {
      omp.loop_nest (%arg0) : i64 = (%1) to (%0) step (%2) {
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "distribute", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 42 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 10 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    "omp.distribute"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.loop_nest"(%1, %0, %2) ({
      ^bb0(%arg0: i64):
        "omp.yield"() : () -> ()
      }) : (i64, i64, i64) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
