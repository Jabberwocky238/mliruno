#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.teams`: teams construct
///
/// The teams construct defines a region of code that triggers the creation of a
/// league of teams. Once created, the number of teams remains constant for the
/// duration of its code region.
///
/// If the `if_expr` is present and it evaluates to `false`, the number of teams
/// created is one.
///
/// The `allocator_vars` and `allocate_vars` parameters are a variadic list of
/// values that specify the memory allocator to be used to obtain storage for
/// private values.
///
/// The `dyn_groupprivate_access_group` attribute specifies the access group
/// modifier for the dynamically allocated group-private memory. The
/// `dyn_groupprivate_fallback` attribute specifies the fallback behavior when
/// allocation fails. The `dyn_groupprivate_size` operand specifies the size in
/// bytes to allocate.
///
/// The `num_teams` clause specifies the bounds on the league space formed by the
/// construct on which it appears.
///
/// Multi-dimensional (OpenMP 6.1 dims modifier):
/// - Uses `num_teams_upper_vars` with multiple values (one per dimension)
/// - Values may have different types; they will be cast at LLVM IR translation
/// - Format: `num_teams(to %v0, %v1, ... : type0, type1, ...)`
/// - Example: `num_teams(to %ub0, %ub1, %ub2 : i32, i64, i32)`
/// - The number of dimensions is implicitly `num_teams_upper_vars.size()`
///
/// Uni-dimensional (legacy format):
/// - Uses `num_teams_upper_vars` with one value and optional `num_teams_lower`
/// - If lower bound not specified, it defaults to upper bound value
/// - Format: `num_teams(%lb : type to %ub : type)` or `num_teams(to %ub : type)`
/// - Example: `num_teams(%lb : i32 to %ub : i32)` or `num_teams(to %ub : i32)`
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
/// The `thread_limit` clause specifies the limit on the number of threads.
///
/// Multi-dimensional format (dims modifier):
/// - Multiple values can be specified for multi-dimensional thread limits.
/// - The number of dimensions is derived from the number of values.
/// - Values can have different integer types.
/// - Format: `thread_limit(%v1, %v2, ... : type1, type2, ...)`
/// - Example: `thread_limit(%n, %m : i32, i64)`
///
/// Single value format:
/// - A single value specifies the thread limit.
/// - Format: `thread_limit(%value : type)`
/// - Example: `thread_limit(%n : i32)`
///
#[mlir::op(
    "omp.teams",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects
    ),
    ods(
        "dyn_groupprivate_access_group" = C::DialectCases(
            "omp.access_group_modifier",
            Pick::OneOf(&["cgroup"])
        ),
        "dyn_groupprivate_fallback" = C::DialectCases(
            "omp.fallback_modifier",
            Pick::OneOf(&[
                "abort",
                "null",
                "default_mem"
            ])
        ),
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
        "dyn_groupprivate_size" = Tp::Int(
            None,
            None
        ),
        "if_expr" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "num_teams_lower" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ]),
        "num_teams_upper_vars" = Tp::Or(&[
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
        ]),
        "thread_limit_vars" = Tp::Or(&[
            Tp::Int(
                None,
                None
            ),
            Tp::Index
        ])
    )
)]
pub struct TeamsOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(dyn_groupprivate_size_ty)]
    pub dyn_groupprivate_size: Vec<ValueId>,
    #[slot(if_expr_ty)]
    pub if_expr: Vec<ValueId>,
    #[slot(num_teams_lower_ty)]
    pub num_teams_lower: Vec<ValueId>,
    #[slot(num_teams_upper_vars_ty)]
    pub num_teams_upper_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    #[slot(thread_limit_vars_ty)]
    pub thread_limit_vars: Vec<ValueId>,
    #[attr(dialect = "omp<access_group_modifier")]
    pub dyn_groupprivate_access_group: Option<Attribute<'a>>,
    #[attr(dialect = "omp<fallback_modifier")]
    pub dyn_groupprivate_fallback: Option<Attribute<'a>>,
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
    pub dyn_groupprivate_size_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub if_expr_ty: Type<'a>,
    pub num_teams_lower_ty: Vec<Type<'a>>,
    pub num_teams_upper_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
    pub thread_limit_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for TeamsOp<'a> {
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

impl<'a> crate::Parse<'a> for TeamsOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (dyn_groupprivate_size, dyn_groupprivate_size_ty) = r.take("dyn_groupprivate_size");
        let (if_expr, __if_expr_ty) = r.take("if_expr");
        let if_expr_ty = __if_expr_ty.into_iter().next().unwrap_or_default();
        let (num_teams_lower, num_teams_lower_ty) = r.take("num_teams_lower");
        let (num_teams_upper_vars, num_teams_upper_vars_ty) = r.take("num_teams_upper_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        let (thread_limit_vars, thread_limit_vars_ty) = r.take("thread_limit_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.teams` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = TeamsOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = TeamsOpParts { allocate_vars, allocator_vars, dyn_groupprivate_size, if_expr, num_teams_lower, num_teams_upper_vars, private_vars, reduction_vars, thread_limit_vars, region, allocate_vars_ty, allocator_vars_ty, dyn_groupprivate_size_ty, if_expr_ty, num_teams_lower_ty, num_teams_upper_vars_ty, private_vars_ty, reduction_vars_ty, thread_limit_vars_ty };
        Ok((op, TeamsOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for TeamsOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = TeamsOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("dyn_groupprivate_size", &parts.dyn_groupprivate_size[..]), ("if_expr", &parts.if_expr[..]), ("num_teams_lower", &parts.num_teams_lower[..]), ("num_teams_upper_vars", &parts.num_teams_upper_vars[..]), ("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..]), ("thread_limit_vars", &parts.thread_limit_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept teams_accept_0 {
            input: r#"llvm.func @foo()

llvm.func @omp_teams_simple() {
    omp.teams {
        llvm.call @foo() : () -> ()
        omp.terminator
    }
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_teams_simple() {
    omp.teams {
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
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_accept_1 {
            input: r#"func.func @omp_teams(%arg0 : memref<i32>) -> () {
  omp.teams allocate(%arg0 : memref<i32> -> %arg0 : memref<i32>) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_teams(%arg0: memref<i32>) {
    omp.teams allocate(%arg0 : memref<i32> -> %arg0 : memref<i32>) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "omp_teams"}> ({
  ^bb0(%arg0: memref<i32>):
    "omp.teams"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_accept_2 {
            input: r#"llvm.func @foo(i32) -> ()

llvm.func @omp_teams_shared_simple(%arg0: i32) {
    omp.teams {
        llvm.call @foo(%arg0) : (i32) -> ()
        omp.terminator
    }
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @foo(i32)
  llvm.func @omp_teams_shared_simple(%arg0: i32) {
    omp.teams {
      llvm.call @foo(%arg0) : (i32) -> ()
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_shared_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_0 {
            input: r#"llvm.func @beforeTeams()
llvm.func @duringTeams()
llvm.func @afterTeams()
llvm.func @omp_teams_thread_limit(%threadLimit: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams thread_limit(%threadLimit : i32) {
        llvm.call @duringTeams() : () -> ()
        omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @beforeTeams()
  llvm.func @duringTeams()
  llvm.func @afterTeams()
  llvm.func @omp_teams_thread_limit(%arg0: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams thread_limit(%arg0 : i32) {
      llvm.call @duringTeams() : () -> ()
      omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "beforeTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "duringTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "afterTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_thread_limit", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @beforeTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "omp.teams"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 1>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @duringTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @afterTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_1 {
            input: r#"llvm.func @beforeTeams()
llvm.func @duringTeams()
llvm.func @afterTeams()
llvm.func @omp_teams_num_teams_upper(%numTeamsUpper: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams num_teams(to %numTeamsUpper : i32) {
        llvm.call @duringTeams() : () -> ()
        omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @beforeTeams()
  llvm.func @duringTeams()
  llvm.func @afterTeams()
  llvm.func @omp_teams_num_teams_upper(%arg0: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams num_teams( to %arg0 : i32) {
      llvm.call @duringTeams() : () -> ()
      omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "beforeTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "duringTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "afterTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_num_teams_upper", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @beforeTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "omp.teams"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @duringTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @afterTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_2 {
            input: r#"llvm.func @beforeTeams()
llvm.func @duringTeams()
llvm.func @afterTeams()
llvm.func @omp_teams_num_teams_lower_and_upper(%numTeamsLower: i32, %numTeamsUpper: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams num_teams(%numTeamsLower : i32 to %numTeamsUpper: i32) {
        llvm.call @duringTeams() : () -> ()
        omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @beforeTeams()
  llvm.func @duringTeams()
  llvm.func @afterTeams()
  llvm.func @omp_teams_num_teams_lower_and_upper(%arg0: i32, %arg1: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams num_teams(%arg0 : i32 to %arg1 : i32) {
      llvm.call @duringTeams() : () -> ()
      omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "beforeTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "duringTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "afterTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_num_teams_lower_and_upper", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @beforeTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "omp.teams"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 1, 0, 0, 0>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @duringTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i32, i32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @afterTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_3 {
            input: r#"llvm.func @beforeTeams()
llvm.func @duringTeams()
llvm.func @afterTeams()
llvm.func @teams_if_with_num_teams(%condition: i1, %numTeamsLower: i32, %numTeamsUpper: i32, %threadLimit: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams if(%condition) num_teams(%numTeamsLower: i32 to %numTeamsUpper: i32) thread_limit(%threadLimit: i32) {
        llvm.call @duringTeams() : () -> ()
        omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
}
"#,
            custom: r#"module {
  llvm.func @beforeTeams()
  llvm.func @duringTeams()
  llvm.func @afterTeams()
  llvm.func @teams_if_with_num_teams(%arg0: i1, %arg1: i32, %arg2: i32, %arg3: i32) {
    llvm.call @beforeTeams() : () -> ()
    omp.teams if(%arg0) num_teams(%arg1 : i32 to %arg2 : i32) thread_limit(%arg3 : i32) {
      llvm.call @duringTeams() : () -> ()
      omp.terminator
    }
    llvm.call @afterTeams() : () -> ()
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "beforeTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "duringTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "afterTeams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i1, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "teams_if_with_num_teams", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i1, %arg1: i32, %arg2: i32, %arg3: i32):
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @beforeTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "omp.teams"(%arg0, %arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 1, 1, 1, 0, 0, 1>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @duringTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : (i1, i32, i32, i32) -> ()
    "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @afterTeams, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_4 {
            input: r#"// Only check the overall shape of the code and the presence of relevant
// runtime calls. Actual IR checking is done at the OpenMPIRBuilder level.

omp.declare_reduction @add_reduction_i32 : i32 init {
^bb0(%arg0: i32):
  %0 = llvm.mlir.constant(0 : i32) : i32
  omp.yield(%0 : i32)
} combiner {
^bb0(%arg0: i32, %arg1: i32):
  %0 = llvm.add %arg0, %arg1 : i32
  omp.yield(%0 : i32)
}
llvm.func @simple_teams_only_reduction_() attributes {fir.internal_name = "_QPsimple_teams_only_reduction", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
  %0 = llvm.mlir.constant(1 : i64) : i64
  %1 = llvm.alloca %0 x i32 {bindc_name = "sum"} : (i64) -> !llvm.ptr
  %2 = llvm.mlir.constant(1 : i64) : i64
  %3 = llvm.alloca %2 x i32 {bindc_name = "index_"} : (i64) -> !llvm.ptr
  %4 = llvm.mlir.constant(0 : index) : i64
  %5 = llvm.mlir.constant(10000 : index) : i64
  %6 = llvm.mlir.constant(1 : index) : i64
  %7 = llvm.mlir.constant(0 : i32) : i32
  %8 = llvm.mlir.constant(1 : i64) : i64
  %9 = llvm.mlir.constant(1 : i64) : i64
  llvm.store %7, %1 : i32, !llvm.ptr
  omp.teams reduction(@add_reduction_i32 %1 -> %arg0 : !llvm.ptr) {
    %10 = llvm.trunc %6 : i64 to i32
    llvm.br ^bb1(%10, %5 : i32, i64)
  ^bb1(%11: i32, %12: i64):  // 2 preds: ^bb0, ^bb2
    %13 = llvm.icmp "sgt" %12, %4 : i64
    llvm.cond_br %13, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    llvm.store %11, %3 : i32, !llvm.ptr
    %14 = llvm.load %arg0 : !llvm.ptr -> i32
    %15 = llvm.load %3 : !llvm.ptr -> i32
    %16 = llvm.add %14, %15 : i32
    llvm.store %16, %arg0 : i32, !llvm.ptr
    %17 = llvm.load %3 : !llvm.ptr -> i32
    %18 = llvm.add %17, %10 overflow<nsw> : i32
    %19 = llvm.sub %12, %6 : i64
    llvm.br ^bb1(%18, %19 : i32, i64)
  ^bb3:  // pred: ^bb1
    llvm.store %11, %3 : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}

// Allocate reduction array
// Call to outlined function
// Outlined function.

// Private reduction variable and its initialization.

// Call to the reduction function.
// Check that the reduction array is passed in.

// Non atomic version

// Atomic version not generated


// Reduction function.
"#,
            custom: r#"module {
  omp.declare_reduction @add_reduction_i32 : i32 init {
  ^bb0(%arg0: i32):
    %0 = llvm.mlir.constant(0 : i32) : i32
    omp.yield(%0 : i32)
  } combiner {
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = llvm.add %arg0, %arg1 : i32
    omp.yield(%0 : i32)
  }
  llvm.func @simple_teams_only_reduction_() attributes {fir.internal_name = "_QPsimple_teams_only_reduction", frame_pointer = #llvm.framePointerKind<all>, target_cpu = "x86-64"} {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 {bindc_name = "sum"} : (i64) -> !llvm.ptr
    %2 = llvm.mlir.constant(1 : i64) : i64
    %3 = llvm.alloca %2 x i32 {bindc_name = "index_"} : (i64) -> !llvm.ptr
    %4 = llvm.mlir.constant(0 : index) : i64
    %5 = llvm.mlir.constant(10000 : index) : i64
    %6 = llvm.mlir.constant(1 : index) : i64
    %7 = llvm.mlir.constant(0 : i32) : i32
    %8 = llvm.mlir.constant(1 : i64) : i64
    %9 = llvm.mlir.constant(1 : i64) : i64
    llvm.store %7, %1 : i32, !llvm.ptr
    omp.teams reduction(@add_reduction_i32 %1 -> %arg0 : !llvm.ptr) {
      %10 = llvm.trunc %6 : i64 to i32
      llvm.br ^bb1(%10, %5 : i32, i64)
    ^bb1(%11: i32, %12: i64):  // 2 preds: ^bb0, ^bb2
      %13 = llvm.icmp "sgt" %12, %4 : i64
      llvm.cond_br %13, ^bb2, ^bb3
    ^bb2:  // pred: ^bb1
      llvm.store %11, %3 : i32, !llvm.ptr
      %14 = llvm.load %arg0 : !llvm.ptr -> i32
      %15 = llvm.load %3 : !llvm.ptr -> i32
      %16 = llvm.add %14, %15 : i32
      llvm.store %16, %arg0 : i32, !llvm.ptr
      %17 = llvm.load %3 : !llvm.ptr -> i32
      %18 = llvm.add %17, %10 overflow<nsw> : i32
      %19 = llvm.sub %12, %6 : i64
      llvm.br ^bb1(%18, %19 : i32, i64)
    ^bb3:  // pred: ^bb1
      llvm.store %11, %3 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_reduction_i32", type = i32}> ({
  }, {
  ^bb0(%arg3: i32):
    %21 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    "omp.yield"(%21) : (i32) -> ()
  }, {
  ^bb0(%arg1: i32, %arg2: i32):
    %20 = "llvm.add"(%arg1, %arg2) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
    "omp.yield"(%20) : (i32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, frame_pointer = #llvm.framePointerKind<all>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "simple_teams_only_reduction_", target_cpu = "x86-64", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> {bindc_name = "sum"} : (i64) -> !llvm.ptr
    %2 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %3 = "llvm.alloca"(%2) <{elem_type = i32}> {bindc_name = "index_"} : (i64) -> !llvm.ptr
    %4 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %5 = "llvm.mlir.constant"() <{value = 10000 : index}> : () -> i64
    %6 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %7 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %8 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %9 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    "llvm.store"(%7, %1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
    "omp.teams"(%1) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 1, 0>, reduction_byref = array<i1: false>, reduction_syms = [@add_reduction_i32]}> ({
    ^bb0(%arg0: !llvm.ptr):
      %10 = "llvm.trunc"(%6) <{overflowFlags = 0 : i32}> : (i64) -> i32
      "llvm.br"(%10, %5)[^bb1] : (i32, i64) -> ()
    ^bb1(%11: i32, %12: i64):  // 2 preds: ^bb0, ^bb2
      %13 = "llvm.icmp"(%12, %4) <{predicate = 4 : i64}> : (i64, i64) -> i1
      "llvm.cond_br"(%13)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
    ^bb2:  // pred: ^bb1
      "llvm.store"(%11, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %14 = "llvm.load"(%arg0) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %15 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %16 = "llvm.add"(%14, %15) <{overflowFlags = 0 : i32}> : (i32, i32) -> i32
      "llvm.store"(%16, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      %17 = "llvm.load"(%3) <{ordering = 0 : i64}> : (!llvm.ptr) -> i32
      %18 = "llvm.add"(%17, %10) <{overflowFlags = 1 : i32}> : (i32, i32) -> i32
      %19 = "llvm.sub"(%12, %6) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
      "llvm.br"(%18, %19)[^bb1] : (i32, i64) -> ()
    ^bb3:  // pred: ^bb1
      "llvm.store"(%11, %3) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) {fir.internal_name = "_QPsimple_teams_only_reduction"} : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_5 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_needs_barrier = unit}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_teams_simple() {
    omp.teams {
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
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_needs_barrier}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_6 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_syms = []}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_teams_simple() {
    omp.teams {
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
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, private_syms = []}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_cover_7 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_shared_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.teams"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @foo(i32)
  llvm.func @omp_teams_shared_simple(%arg0: i32) {
    omp.teams dyn_groupprivate(%arg0 : i32) {
      llvm.call @foo(%arg0) : (i32) -> ()
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_shared_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.teams"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "llvm.call"(%arg0) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify teams_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (), sym_name = "omp_teams"}> ({
  ^bb0(%arg0: memref<i32>):
    "omp.teams"(%arg0, %arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 1, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (memref<i32>, memref<i32>, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.teams' op expected at least 1 entry block argument(s)"#,
        }
        accept teams_cover_9 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @foo()
  llvm.func @omp_teams_simple() {
    omp.teams {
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
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "omp_teams_simple", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    "omp.teams"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "llvm.call"() <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @foo, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 0, 0>}> : () -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_variant4_hand_cover_0 {
            input: r#"llvm.func @f(%n: i32) {
  omp.teams dyn_groupprivate(%n : i32) {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i32) {
    omp.teams dyn_groupprivate(%arg0 : i32) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.teams"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept teams_variant7_hand_cover_0 {
            input: r#"llvm.func @f(%n: i32) {
  omp.teams dyn_groupprivate(cgroup, fallback(null), %n : i32) {
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @f(%arg0: i32) {
    omp.teams dyn_groupprivate(cgroup, fallback(null), %arg0 : i32) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    "omp.teams"(%arg0) <{dyn_groupprivate_access_group = #omp<access_group_modifier(cgroup)>, dyn_groupprivate_fallback = #omp<fallback_modifier(null)>, operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0, 0, 0, 0>}> ({
      "omp.terminator"() : () -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
