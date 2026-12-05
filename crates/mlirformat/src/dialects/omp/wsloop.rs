#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.wsloop`: worksharing-loop construct
///
/// The worksharing-loop construct specifies that the iterations of the loop(s)
/// will be executed in parallel by threads in the current context. These
/// iterations are spread across threads that already exist in the enclosing
/// parallel region.
///
/// The body region can only contain a single block which must contain a single
/// operation. This operation must be another compatible loop wrapper or an
/// `omp.loop_nest`.
///
/// ```text
/// omp.wsloop <clauses> {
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
/// The `linear_step_vars` operand additionally specifies the step for each
/// associated linear operand. Note that the `linear_vars` and
/// `linear_step_vars` variadic lists should contain the same number of
/// elements.
///
/// The `linear_modifiers` attribute optionally specifies a per-variable
/// linear-modifier: `val`, `ref`, or `uval`. When omitted, the default
/// modifier is determined by the language semantics.
///
/// The optional `nowait` attribute, when present, eliminates the implicit
/// barrier at the end of the construct, so the parent operation can make
/// progress even if the child operation has not completed yet.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
///
/// The optional `ordered` attribute specifies how many loops are associated
/// with the worksharing-loop construct. The value of zero refers to the ordered
/// clause specified without parameter.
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
/// The optional `schedule_kind` attribute specifies the loop schedule for this
/// loop, determining how the loop is distributed across the parallel threads.
/// The optional `schedule_chunk` associated with this determines further
/// controls this distribution.
///
#[mlir::op(
    "omp.wsloop",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        HasRecursiveMemoryEffects,
        NoTerminator,
        SingleBlock
    ),
    ods(
        "nowait" = C::Unit,
        "order" = C::DialectCases(
            "omp.orderkind",
            Pick::OneOf(&["concurrent"])
        ),
        "order_mod" = C::DialectCases(
            "omp.order_mod",
            Pick::OneOf(&[
                "reproducible",
                "unconstrained"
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
        },
        "schedule_kind" = C::DialectCases(
            "omp.schedulekind",
            Pick::OneOf(&[
                "static",
                "dynamic",
                "guided",
                "auto",
                "runtime",
                "distribute"
            ])
        ),
        "schedule_mod" = C::DialectCases(
            "omp.sched_mod",
            Pick::OneOf(&[
                "none",
                "monotonic",
                "nonmonotonic",
                "simd"
            ])
        ),
        "schedule_simd" = C::Unit
    ),
    types(
        "allocate_vars" = Tp::Not(&Tp::Token),
        "allocator_vars" = Tp::Not(&Tp::Token),
        "linear_vars" = Tp::Not(&Tp::Token),
        "linear_step_vars" = Tp::Int(
            None,
            None
        ),
        "private_vars" = Tp::Not(&Tp::Token),
        "reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "schedule_chunk" = Tp::Not(&Tp::Token)
    )
)]
pub struct WsloopOp<'a> {
    #[slot(allocate_vars_ty)]
    pub allocate_vars: Vec<ValueId>,
    #[slot(allocator_vars_ty)]
    pub allocator_vars: Vec<ValueId>,
    #[slot(linear_vars_ty)]
    pub linear_vars: Vec<ValueId>,
    #[slot(linear_step_vars_ty)]
    pub linear_step_vars: Vec<ValueId>,
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    #[slot(schedule_chunk_ty)]
    pub schedule_chunk: Vec<ValueId>,
    pub linear_var_types: Option<Attribute<'a>>,
    pub linear_modifiers: Option<Attribute<'a>>,
    pub nowait: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub ordered: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    #[attr(dialect = "omp<schedulekind")]
    pub schedule_kind: Option<Attribute<'a>>,
    #[attr(dialect = "omp<sched_mod")]
    pub schedule_mod: Option<Attribute<'a>>,
    pub schedule_simd: bool,
    pub region: RegionId,
    pub allocate_vars_ty: Vec<Type<'a>>,
    pub allocator_vars_ty: Vec<Type<'a>>,
    pub linear_vars_ty: Vec<Type<'a>>,
    pub linear_step_vars_ty: Vec<Type<'a>>,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
    pub schedule_chunk_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for WsloopOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars", "reduction_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for WsloopOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (allocate_vars, allocate_vars_ty) = r.take("allocate_vars");
        let (allocator_vars, allocator_vars_ty) = r.take("allocator_vars");
        let (linear_vars, linear_vars_ty) = r.take("linear_vars");
        let (linear_step_vars, linear_step_vars_ty) = r.take("linear_step_vars");
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        let (schedule_chunk, schedule_chunk_ty) = r.take("schedule_chunk");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.wsloop` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = WsloopOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = WsloopOpParts { allocate_vars, allocator_vars, linear_vars, linear_step_vars, private_vars, reduction_vars, schedule_chunk, region, allocate_vars_ty, allocator_vars_ty, linear_vars_ty, linear_step_vars_ty, private_vars_ty, reduction_vars_ty, schedule_chunk_ty };
        Ok((op, WsloopOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for WsloopOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = WsloopOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("allocate_vars", &parts.allocate_vars[..]), ("allocator_vars", &parts.allocator_vars[..]), ("linear_vars", &parts.linear_vars[..]), ("linear_step_vars", &parts.linear_step_vars[..]), ("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..]), ("schedule_chunk", &parts.schedule_chunk[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept wsloop_accept_0 {
            input: r#"func.func @omp_ordered(%arg0 : index) -> () {
  omp.wsloop ordered(1) {
    omp.loop_nest (%iv) : index = (%arg0) to (%arg0) step (%arg0) {
      omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_accept_1 {
            input: r#"llvm.func @wsloop_linear(%lb : i32, %ub : i32, %step : i32, %x : !llvm.ptr) {







  omp.wsloop linear(%x : !llvm.ptr = %step : i32) {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  } {linear_var_types = [i32]}
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @wsloop_linear(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr) {
    omp.wsloop linear(%arg3 : !llvm.ptr = %arg2 : i32) {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    } {linear_var_types = [i32]}
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, ptr)>, linkage = #llvm.linkage<external>, sym_name = "wsloop_linear", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: !llvm.ptr):
    "omp.wsloop"(%arg3, %arg2) <{linear_modifiers = [unit], linear_var_types = [i32], operandSegmentSizes = array<i32: 0, 0, 1, 1, 0, 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (!llvm.ptr, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_accept_2 {
            input: r#"llvm.func @body(i64)

llvm.func @test_omp_wsloop_ordered(%lb : i64, %ub : i64, %step : i64) -> () {
  omp.wsloop ordered(0) {
    omp.loop_nest (%iv) : i64 = (%lb) to (%ub) step (%step) {
      llvm.call @body(%iv) : (i64) -> ()
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @body(i64)
  llvm.func @test_omp_wsloop_ordered(%arg0: i64, %arg1: i64, %arg2: i64) {
    omp.wsloop ordered(0) {
      omp.loop_nest (%arg3) : i64 = (%arg0) to (%arg1) step (%arg2) {
        llvm.call @body(%arg3) : (i64) -> ()
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "body", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_wsloop_ordered", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: i64):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 0 : i64}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: i64):
        "llvm.call"(%arg3) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @body, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i64, i64, i64) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_0 {
            input: r#"llvm.func @body(i64)
llvm.func @test_omp_wsloop_auto(%lb : i64, %ub : i64, %step : i64) -> () {
  omp.wsloop schedule(auto) {
    omp.loop_nest (%iv) : i64 = (%lb) to (%ub) step (%step) {
      llvm.call @body(%iv) : (i64) -> ()
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @body(i64)
  llvm.func @test_omp_wsloop_auto(%arg0: i64, %arg1: i64, %arg2: i64) {
    omp.wsloop schedule(auto) {
      omp.loop_nest (%arg3) : i64 = (%arg0) to (%arg1) step (%arg2) {
        llvm.call @body(%arg3) : (i64) -> ()
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "body", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_wsloop_auto", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: i64):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, schedule_kind = #omp<schedulekind auto>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: i64):
        "llvm.call"(%arg3) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @body, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i64, i64, i64) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_1 {
            input: r#"llvm.func @body(i64)
llvm.func @test_omp_wsloop_guided_simd(%lb : i64, %ub : i64, %step : i64) -> () {
  omp.wsloop schedule(guided, simd) {
    omp.loop_nest (%iv) : i64 = (%lb) to (%ub) step (%step) {
      llvm.call @body(%iv) : (i64) -> ()
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @body(i64)
  llvm.func @test_omp_wsloop_guided_simd(%arg0: i64, %arg1: i64, %arg2: i64) {
    omp.wsloop schedule(guided, none, simd) {
      omp.loop_nest (%arg3) : i64 = (%arg0) to (%arg1) step (%arg2) {
        llvm.call @body(%arg3) : (i64) -> ()
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64)>, linkage = #llvm.linkage<external>, sym_name = "body", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_wsloop_guided_simd", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i64, %arg1: i64, %arg2: i64):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, schedule_kind = #omp<schedulekind guided>, schedule_mod = #omp<sched_mod none>, schedule_simd}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: i64):
        "llvm.call"(%arg3) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @body, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i64) -> ()
        "omp.yield"() : () -> ()
      }) : (i64, i64, i64) -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_2 {
            input: r#"llvm.func @body(i32)
llvm.func @test_omp_wsloop_dynamic_chunk_var3(%lb : i32, %ub : i32, %step : i32, %chunk_size : i32) -> () {
  omp.wsloop schedule(dynamic = %chunk_size : i32) {
    omp.loop_nest (%iv) : i32 = (%lb) to (%ub) step (%step) {
      llvm.call @body(%iv) : (i32) -> ()
      omp.yield
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @body(i32)
  llvm.func @test_omp_wsloop_dynamic_chunk_var3(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32) {
    omp.wsloop schedule(dynamic = %arg3 : i32) {
      omp.loop_nest (%arg4) : i32 = (%arg0) to (%arg1) step (%arg2) {
        llvm.call @body(%arg4) : (i32) -> ()
        omp.yield
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "body", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32, i32, i32, i32)>, linkage = #llvm.linkage<external>, sym_name = "test_omp_wsloop_dynamic_chunk_var3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: i32):
    "omp.wsloop"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 1>, schedule_kind = #omp<schedulekind dynamic>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: i32):
        "llvm.call"(%arg4) <{CConv = #llvm.cconv<ccc>, TailCallKind = #llvm.tailcallkind<none>, callee = @body, fastmathFlags = #llvm.fastmath<none>, op_bundle_sizes = array<i32>, operandSegmentSizes = array<i32: 1, 0>}> : (i32) -> ()
        "omp.yield"() : () -> ()
      }) : (i32, i32, i32) -> ()
    }) : (i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, nowait = unit}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop nowait ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, private_needs_barrier = unit}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, private_needs_barrier}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_6 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, private_syms = []}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, private_syms = []}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_7 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop allocate(%arg0 : index -> %arg0 : index) ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 0, 0, 0, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_8 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, reduction_byref = array<i1: false>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, reduction_byref = array<i1: false>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept wsloop_cover_9 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_ordered(%arg0: index) {
    omp.wsloop ordered(1) {
      omp.loop_nest (%arg1) : index = (%arg0) to (%arg0) step (%arg0) {
        omp.ordered depend_vec(%arg0 : index) {doacross_num_loops = 1 : i64}
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0>, ordered = 1 : i64, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify wsloop_cover_10 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 1, 0, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.wsloop' op expected at least 1 entry block argument(s)"#,
        }
        reject_verify wsloop_cover_11 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "omp_ordered"}> ({
  ^bb0(%arg0: index):
    "omp.wsloop"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, ordered = 1 : i64}> ({
      "omp.loop_nest"(%arg0, %arg0, %arg0) ({
      ^bb0(%arg1: index):
        "omp.ordered"(%arg0) <{doacross_num_loops = 1 : i64}> : (index) -> ()
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.wsloop' op operand #0 must be variadic of OpenMP-compatible variable type, but got 'index'"#,
        }
        accept wsloop_variant_hand_cover_0 {
            input: r#"omp.declare_reduction @add_f32 : f32 init {
^bb0(%arg: f32):
  %0 = llvm.mlir.constant(0.0 : f32) : f32
  omp.yield (%0 : f32)
} combiner {
^bb1(%arg0: f32, %arg1: f32):
  %1 = llvm.fadd %arg0, %arg1 : f32
  omp.yield (%1 : f32)
}

func.func @f(%lb: index, %ub: index, %step: index, %p: !llvm.ptr) {
  omp.wsloop order(reproducible:concurrent) reduction(@add_f32 %p -> %prv : !llvm.ptr) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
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
  func.func @f(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    omp.wsloop order(reproducible:concurrent) reduction(@add_f32 %arg3 -> %arg4 : !llvm.ptr) {
      omp.loop_nest (%arg5) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_reduction"() <{sym_name = "add_f32", type = f32}> ({
  }, {
  ^bb0(%arg8: f32):
    %1 = "llvm.mlir.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    "omp.yield"(%1) : (f32) -> ()
  }, {
  ^bb0(%arg6: f32, %arg7: f32):
    %0 = "llvm.fadd"(%arg6, %arg7) <{fastmathFlags = #llvm.fastmath<none>}> : (f32, f32) -> f32
    "omp.yield"(%0) : (f32) -> ()
  }, {
  }, {
  }, {
  }) : () -> ()
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    "omp.wsloop"(%arg3) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod reproducible>, reduction_byref = array<i1: false>, reduction_syms = [@add_f32]}> ({
    ^bb0(%arg4: !llvm.ptr):
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (!llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
