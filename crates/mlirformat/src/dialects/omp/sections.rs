#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.sections`: sections construct
///
/// The sections construct is a non-iterative worksharing construct that
/// contains `omp.section` operations. The `omp.section` operations are to be
/// distributed among and executed by the threads in a team. Each `omp.section`
/// is executed once by one of the threads in the team in the context of its
/// implicit task.
/// Block arguments for reduction variables should be mirrored in enclosed
/// `omp.section` operations.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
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
    "omp.sections",
    custom,
    verifier,
    traits(AttrSizedOperandSegments),
    ods(
        "nowait" = C::Unit,
        "private_needs_barrier" = C::Unit,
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
        "private_vars" = Tp::Not(&Tp::Token),
        "reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct SectionsOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    pub nowait: bool,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for SectionsOp<'a> {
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

impl<'a> crate::Parse<'a> for SectionsOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.sections` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = SectionsOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = SectionsOpParts { allocate_vars, allocator_vars, private_vars, reduction_vars, region, allocate_vars_ty, allocator_vars_ty, private_vars_ty, reduction_vars_ty };
        Ok((op, SectionsOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for SectionsOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = SectionsOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sections_accept_0 {
            input: r#"llvm.func @omp_sections_empty() -> () {
  omp.sections {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_sections_empty() {
    omp.sections {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_accept_1 {
            input: r#"llvm.func @omp_sections_trivial() -> () {





  omp.sections {
    omp.section {
      omp.terminator
    }
    omp.section {
      omp.terminator
    }
    omp.terminator
  }



  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @omp_sections_trivial() {
    omp.sections {
      omp.section {
        omp.terminator
      }
      omp.section {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_trivial", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.section"() ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_accept_2 {
            input: r#"llvm.func @foo()

llvm.func @omp_sections_with_clauses() -> () {
  omp.sections nowait {
    omp.section {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    omp.section {
      llvm.call @foo() : () -> ()
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_sections_with_clauses() {
    omp.sections nowait {
      omp.section {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      omp.section {
        llvm.call @foo() : () -> ()
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_with_clauses", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0>}> ({
      "omp.section"() ({
        "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.section"() ({
        "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_cover_0 {
            input: r#"llvm.func @sections_task_mod_no_reductions() {
  "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
    "omp.section"() ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "omp.terminator"() : () -> ()
  }) : () -> ()
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @sections_task_mod_no_reductions() {
    omp.sections {
      omp.section {
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "sections_task_mod_no_reductions", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.section"() ({
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_cover_1 {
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

llvm.func @sections_task_reduction(%x: !llvm.ptr) {
  omp.sections reduction(mod: task, @add_i32 %x -> %prv : !llvm.ptr) {
    omp.section {
    ^bb0(%arg: !llvm.ptr):
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}

// On a worksharing (sections) construct the modifier init uses is_ws = 1.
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
  llvm.func @sections_task_reduction(%arg0: !llvm.ptr) {
    omp.sections reduction(mod: task, @add_i32 %arg0 -> %arg1 : !llvm.ptr) {
      omp.section {
      ^bb0(%arg2: !llvm.ptr):
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg5: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg3: i32, %arg4: i32):
    %0 = "llvm.add"(%arg3, %arg4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "sections_task_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.sections"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 1>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(task)>, reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.section"() ({
      ^bb0(%arg2: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_cover_2 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @omp_sections_empty() {
    omp.sections {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_needs_barrier}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sections_cover_3 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_syms = []}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @omp_sections_empty() {
    omp.sections {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_sections_empty", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.sections"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, private_syms = []}> ({
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify sections_cover_4 {
            input: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg5: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg3: i32, %arg4: i32):
    %0 = "llvm.add"(%arg3, %arg4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "sections_task_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.sections"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 1>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(task)>, reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.section"() ({
      ^bb0(%arg2: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify sections_cover_5 {
            input: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg5: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg3: i32, %arg4: i32):
    %0 = "llvm.add"(%arg3, %arg4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "sections_task_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.sections"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 1, 0, 1>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(task)>, reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.section"() ({
      ^bb0(%arg2: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected equal sizes for allocate and allocator variables"#,
        }
        reject_verify sections_cover_6 {
            input: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_i32", type = i32}> ({
  }, {
  ^bb0(%arg5: i32):
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%1) : (i32) -> ()
  }, {
  ^bb0(%arg3: i32, %arg4: i32):
    %0 = "llvm.add"(%arg3, %arg4) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%0) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "sections_task_reduction", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    "omp.sections"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 1>, reduction_byref = array<i1: false>, reduction_mod = #omp<reduction_modifier(task)>, reduction_syms = [@add_i32]}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.section"() ({
      ^bb0(%arg2: !llvm.ptr):
        "omp.terminator"() : () -> ()
      }) : () -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.sections' op expected at least 2 entry block argument(s)"#,
        }
    }
}
