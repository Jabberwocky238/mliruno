#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.taskgroup`: taskgroup construct
///
/// The taskgroup construct specifies a wait on completion of child tasks of the
/// current task and their descendent tasks.
///
/// When a thread encounters a taskgroup construct, it starts executing the
/// region. All child tasks generated in the taskgroup region and all of their
/// descendants that bind to the same parallel region as the taskgroup region
/// are part of the taskgroup set associated with the taskgroup region. There is
/// an implicit task scheduling point at the end of the taskgroup region. The
/// current task is suspended at the task scheduling point until all tasks in
/// the taskgroup set complete execution.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `task_reduction` clause specifies a reduction among tasks. For each list
/// item, the number of copies is unspecified. Any copies associated with the
/// reduction are initialized before they are accessed by the tasks
/// participating in the reduction. After the end of the region, the original
/// list item contains the result of the reduction. Similarly to the `reduction`
/// clause, accumulator variables must be passed in `task_reduction_vars`,
/// symbols referring to reduction declarations in the `task_reduction_syms`
/// attribute, and whether the reduction variable should be passed into the
/// reduction region by value or by reference in `task_reduction_byref`.
///
#[mlir::op(
    "omp.taskgroup",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope
    ),
    ods("task_reduction_byref" = C::DenseArray {
        elem: Elem::Int(1),
        order: None,
        min: None
    }),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "task_reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct TaskgroupOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(task_reduction_vars_ty)]
    pub task_reduction_vars: Vec<ValueId>,
    #[attr(dense = "i1")]
    pub task_reduction_byref: Option<Attribute<'a>>,
    pub task_reduction_syms: Option<Attribute<'a>>,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub task_reduction_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for TaskgroupOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["task_reduction_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for TaskgroupOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (task_reduction_vars, task_reduction_vars_ty) = r.take("task_reduction_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.taskgroup` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = TaskgroupOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = TaskgroupOpParts { allocate_vars, allocator_vars, task_reduction_vars, region, allocate_vars_ty, allocator_vars_ty, task_reduction_vars_ty };
        Ok((op, TaskgroupOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TaskgroupOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TaskgroupOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("task_reduction_vars", &parts.task_reduction_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept taskgroup_accept_0 {
            input: r#"llvm.func @taskgroup_plain() {
  omp.taskgroup {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @taskgroup_plain() {
    omp.taskgroup {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "taskgroup_plain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept taskgroup_accept_1 {
            input: r#"llvm.func @foo() -> ()

llvm.func @omp_taskgroup(%x: i32, %y: i32, %zaddr: !llvm.ptr) {
  omp.taskgroup {
    llvm.call @foo() : () -> ()
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_taskgroup(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    omp.taskgroup {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    "omp.taskgroup"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept taskgroup_accept_2 {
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
        accept taskgroup_cover_1 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    "omp.taskgroup"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_taskgroup(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr) {
    omp.taskgroup allocate(%arg0 : i32 -> %arg0 : i32) {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "omp_taskgroup", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: !llvm.ptr):
    "omp.taskgroup"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
