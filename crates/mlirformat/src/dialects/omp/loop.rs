#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.loop`: loop construct
///
/// A loop construct specifies that the logical iterations of the associated loops
/// may execute concurrently and permits the encountering threads to execute the
/// loop accordingly. A loop construct can have 3 different types of binding:
///   1. teams: in which case the binding region is the innermost enclosing `teams`
///      region.
///   2. parallel: in which case the binding region is the innermost enclosing `parallel`
///      region.
///   3. thread: in which case the binding region is not defined.
///
/// The body region can only contain a single block which must contain a single
/// operation, this operation must be an `omp.loop_nest`.
///
/// ```text
/// omp.loop <clauses> {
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
/// The `bind` clause specifies the binding region of the construct on which it
/// appears.
///
/// The optional `order` attribute specifies which order the iterations of the
/// associated loops are executed in. Currently the only option for this
/// attribute is "concurrent".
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
/// Generic form only (directive `custom<OrderClause>`).
#[mlir::op(
    "omp.loop",
    custom,
    verifier,
    traits(
        AttrSizedOperandSegments,
        NoTerminator,
        SingleBlock
    ),
    ods(
        "bind_kind" = C::DialectCases(
            "omp.bindkind",
            Pick::OneOf(&[
                "parallel",
                "teams",
                "thread"
            ])
        ),
        "private_needs_barrier" = C::Unit,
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
        "private_vars" = Tp::Not(&Tp::Token),
        "reduction_vars" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct LoopOp<'a> {
    #[slot(private_vars_ty)]
    pub private_vars: Vec<ValueId>,
    #[slot(reduction_vars_ty)]
    pub reduction_vars: Vec<ValueId>,
    #[attr(dialect = "omp<bindkind")]
    pub bind_kind: Option<Attribute<'a>>,
    pub private_syms: Option<Attribute<'a>>,
    pub private_needs_barrier: bool,
    #[attr(dialect = "omp<orderkind")]
    pub order: Option<Attribute<'a>>,
    #[attr(dialect = "omp<order_mod")]
    pub order_mod: Option<Attribute<'a>>,
    #[attr(dialect = "omp<reduction_modifier")]
    pub reduction_mod: Option<Attribute<'a>>,
    #[attr(dense = "i1")]
    pub reduction_byref: Option<Attribute<'a>>,
    pub reduction_syms: Option<Attribute<'a>>,
    pub region: RegionId,
    pub private_vars_ty: Vec<Type<'a>>,
    pub reduction_vars_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for LoopOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            super::Rules::block_args(ssa, op, &["private_vars", "reduction_vars"])?;
            Ok(())
        })
    }
}

impl<'a> crate::Parse<'a> for LoopOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (mut r, region) = super::parse_construct(p, <Self as mlircontext::Op>::SPEC.name)?;
        let (private_vars, private_vars_ty) = r.take("private_vars");
        let (reduction_vars, reduction_vars_ty) = r.take("reduction_vars");
        if let Some(g) = r.left() {
            return p.err(alloc::format!("`omp.loop` has no operands `{g}`"));
        }
        let Some(region) = region else { return p.err("expected a region") };
        let mut props = core::mem::take(&mut r.props);
        props.extend(p.opt_dict()?);
        let mut op = LoopOp::default();
        let attrs = op.take_inherent(props);
        let loc = p.opt_loc()?;
        let parts = LoopOpParts { private_vars, reduction_vars, region, private_vars_ty, reduction_vars_ty };
        Ok((op, LoopOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for LoopOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = LoopOp::parts(p.ssa(), op);
        let v = super::View::new(p, op, &[("private_vars", &parts.private_vars[..]), ("reduction_vars", &parts.reduction_vars[..])]);
        super::print_construct(&v, op, p, <Self as mlircontext::Op>::SPEC.name, Some(parts.region))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept loop_upstream {
            input: r#"func.func @omp_loop(%lb : index, %ub : index, %step : index) {
  omp.loop {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }

  omp.loop bind(teams) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }

  omp.loop bind(parallel) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }

  omp.loop bind(thread) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }

  return
}
"#,
            custom: r#"module {
  func.func @omp_loop(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(teams) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(parallel) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(thread) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, private_needs_barrier = unit}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_loop(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(teams) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(parallel) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(thread) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, private_needs_barrier}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, private_syms = []}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_loop(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(teams) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(parallel) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(thread) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, private_syms = []}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify loop_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.loop' op expected at least 1 entry block argument(s)"#,
        }
        reject_verify loop_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"(%arg0) <{operandSegmentSizes = array<i32: 0, 1>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : (index) -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'omp.loop' op operand #0 must be variadic of OpenMP-compatible variable type, but got 'index'"#,
        }
        accept loop_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, reduction_byref = array<i1: false>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_loop(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(teams) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(parallel) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(thread) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, reduction_byref = array<i1: false>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_cover_5 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @omp_loop(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(teams) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(parallel) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    omp.loop bind(thread) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "omp_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, reduction_mod = #omp<reduction_modifier(task)>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg6: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind teams>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg5: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind parallel>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg4: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "omp.loop"() <{bind_kind = #omp<bindkind thread>, operandSegmentSizes = array<i32: 0, 0>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_variant_hand_cover_0 {
            input: r#"func.func @f(%lb: index, %ub: index, %step: index) {
  omp.loop order(reproducible:concurrent) {
    omp.loop_nest (%iv) : index = (%lb) to (%ub) step (%step) {
      omp.yield
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: index, %arg1: index, %arg2: index) {
    omp.loop order(reproducible:concurrent) {
      omp.loop_nest (%arg3) : index = (%arg0) to (%arg1) step (%arg2) {
        omp.yield
      }
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "omp.loop"() <{operandSegmentSizes = array<i32: 0, 0>, order = #omp<orderkind concurrent>, order_mod = #omp<order_mod reproducible>}> ({
      "omp.loop_nest"(%arg0, %arg1, %arg2) ({
      ^bb0(%arg3: index):
        "omp.yield"() : () -> ()
      }) : (index, index, index) -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_variant2_hand_cover_0 {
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
  omp.loop reduction(@add_f32 %p -> %prv : !llvm.ptr) {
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
    omp.loop reduction(@add_f32 %arg3 -> %arg4 : !llvm.ptr) {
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
    "omp.loop"(%arg3) <{operandSegmentSizes = array<i32: 0, 1>, reduction_byref = array<i1: false>, reduction_syms = [@add_f32]}> ({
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
