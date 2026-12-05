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
#[mlir::op(
    "omp.parallel",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasRecursiveMemoryEffects
    ),
    ods(
        "private_needs_barrier" = C::Unit,
        "proc_bind_kind" = C::DialectCases(
            "omp.procbindkind",
            Pick::OneOf(&[
                "primary",
                "master",
                "close",
                "spread"
            ])
        ),
        "reduction_mod" = C::DialectCases(
            "omp.reduction_modifier",
            Pick::OneOf(&[
                "defaultmod",
                "inscan",
                "task"
            ])
        ),
        "reduction_byref" = C::DenseArray {
            elem: Elem::Int(1),
            order: None,
            min: None
        }
    ),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "if_expr" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "num_threads_vars" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "private_vars" = Tp::Not(&Tp::Token),
        "reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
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

impl<'a> crate::VerifyOp<'a> for ParallelOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars", "reduction_vars"])?;
            Ok(())
        })?;
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::allocate(ssa, op)?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for ParallelOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (if_expr, __if_expr_ty) = r.take("if_expr");
        let if_expr_ty = __if_expr_ty.into_iter().next().unwrap_or_default();
        let (num_threads_vars, num_threads_vars_ty) = r.take("num_threads_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.parallel` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = ParallelOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = ParallelOpParts { allocate_vars, allocator_vars, if_expr, num_threads_vars, private_vars, reduction_vars, region, allocate_vars_ty, allocator_vars_ty, if_expr_ty, num_threads_vars_ty, private_vars_ty, reduction_vars_ty };
        Ok((op, ParallelOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ParallelOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ParallelOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("if_expr", &parts.if_expr[..]), ("num_threads_vars", &parts.num_threads_vars[..]), ("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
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
        accept parallel_cover_0 {
            input: r#"llvm.func @test_omp_parallel_num_threads_1(%arg0: i32) -> () {
  omp.parallel num_threads(%arg0: i32) {
    omp.barrier
    omp.terminator
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_parallel_num_threads_1(%arg0: i32) {
    omp.parallel num_threads(%arg0 : i32) {
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_num_threads_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_1 {
            input: r#"llvm.func @test_omp_parallel_if_1(%arg0: i32) -> () {

  %0 = llvm.mlir.constant(0 : index) : i32
  %1 = llvm.icmp "slt" %arg0, %0 : i32


  omp.parallel if(%1) {
    omp.barrier
    omp.terminator
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_parallel_if_1(%arg0: i32) {
    %0 = llvm.mlir.constant(0 : index) : i32
    %1 = llvm.icmp "slt" %arg0, %0 : i32
    omp.parallel if(%1) {
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_if_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i32
    %1 = "llvm.icmp"(%arg0, %0) <{predicate = 2 : i64}> : (i32, i32) -> i1
    "omp.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i1) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_2 {
            input: r#"llvm.func @parallel_task_mod_no_reductions() {
  "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
    omp.terminator
  }) : () -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @parallel_task_mod_no_reductions() {
    omp.parallel {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "parallel_task_mod_no_reductions", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_3 {
            input: r#"llvm.func @test_omp_parallel_3() -> () {
  omp.parallel proc_bind(master) {
    omp.barrier
    omp.terminator
  }
  omp.parallel proc_bind(close) {
    omp.barrier
    omp.terminator
  }
  omp.parallel proc_bind(spread) {
    omp.barrier
    omp.terminator
  }

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @test_omp_parallel_3() {
    omp.parallel proc_bind(master) {
      omp.barrier
      omp.terminator
    }
    omp.parallel proc_bind(close) {
      omp.barrier
      omp.terminator
    }
    omp.parallel proc_bind(spread) {
      omp.barrier
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind master>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind close>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, proc_bind_kind = #omp<procbindkind spread>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_4 {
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
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "_QFEx_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "nested_task_with_deps", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "x"} : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "omp.parallel"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0>, private_syms = [@_QFEx_private_i32]}> ({
    ^bb0(%arg0: !llvm.ptr):
      "omp.task"(%arg0) <{depend_iterated_kinds = [], depend_kinds = [#omp<clause_task_depend(taskdependout)>], operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "parallel_infinite_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb1
      "llvm.br"()[^bb1] : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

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
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, private_needs_barrier}> ({
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb1
      "llvm.br"()[^bb1] : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify parallel_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_num_threads_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 1, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify parallel_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_num_threads_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 0, 1, 0, 0>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify parallel_cover_8 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_parallel_num_threads_1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.parallel"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 0, 1>}> ({
      "omp.barrier"() : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.parallel' op operand #1 must be variadic of OpenMP-compatible variable type, but got 'i32'"#,
        }
        accept parallel_cover_9 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "parallel_infinite_loop", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, reduction_byref = array<i1: false>}> ({
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb1
      "llvm.br"()[^bb1] : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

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
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>, reduction_byref = array<i1: false>}> ({
      "llvm.br"()[^bb1] : () -> ()
    ^bb1:  // 2 preds: ^bb0, ^bb1
      "llvm.br"()[^bb1] : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_variant_hand_cover_0 {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

func.func @f(%p: !llvm.ptr) {
  omp.parallel reduction(@add_f32 %p -> %prv : !llvm.ptr) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  omp.declare_reduction @add_f32 : f32 init {
  ^bb0(%arg0: f32):
    %0 = llvm.mlir.constant(0.000000e+00 : f32) : f32
    omp.yield(%0 : f32)
  } combiner {
  ^bb0(%arg0: f32, %arg1: f32):
    %0 = llvm.fadd %arg0, %arg1 : f32
    omp.yield(%0 : f32)
  }
  func.func @f(%arg0: !llvm.ptr) {
    omp.parallel reduction(@add_f32 %arg0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg4: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg2: f32, %arg3: f32):
    %0 = "llvm.fadd"(%arg2, %arg3) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.parallel"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1>, reduction_byref = array<i1: false>, reduction_syms = [@add_f32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
