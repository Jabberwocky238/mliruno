#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

/// `scf.parallel`: parallel for operation
///
/// The `scf.parallel` operation represents a loop nest taking 4 groups of SSA
/// values as operands that represent the lower bounds, upper bounds, steps and
/// initial values, respectively. The operation defines a variadic number of
/// SSA values for its induction variables. It has one region capturing the
/// loop body. The induction variables are represented as an argument of this
/// region. These SSA values always have type index, which is the size of the
/// machine word. The steps are values of type index, required to be positive.
/// The lower and upper bounds specify a half-open range: the range includes
/// the lower bound but does not include the upper bound. The initial values
/// have the same types as results of `scf.parallel`. If there are no results,
/// the keyword `init` can be omitted.
///
/// Semantically we require that the iteration space can be iterated in any
/// order, and the loop body can be executed in parallel. If there are data
/// races, the behavior is undefined.
///
/// The parallel loop operation supports reduction of values produced by
/// individual iterations into a single result. This is modeled using the
/// `scf.reduce` terminator operation (see `scf.reduce` for details). The i-th
/// result of an `scf.parallel` operation is associated with the i-th initial
/// value operand, the i-th operand of the `scf.reduce` operation (the value to
/// be reduced) and the i-th region of the `scf.reduce` operation (the reduction
/// function). Consequently, we require that the number of results of an
/// `scf.parallel` op matches the number of initial values and the the number of
/// reductions in the `scf.reduce` terminator.
///
/// The body region must contain exactly one block that terminates with a
/// `scf.reduce` operation. If an `scf.parallel` op has no reductions, the
/// terminator has no operands and no regions. The `scf.parallel` parser will
/// automatically insert the terminator for ops that have no reductions if it is
/// absent.
///
/// Example:
///
/// ```mlir
/// %init = arith.constant 0.0 : f32
/// %r:2 = scf.parallel (%iv) = (%lb) to (%ub) step (%step) init (%init, %init)
///     -> f32, f32 {
///   %elem_to_reduce1 = load %buffer1[%iv] : memref<100xf32>
///   %elem_to_reduce2 = load %buffer2[%iv] : memref<100xf32>
///   scf.reduce(%elem_to_reduce1, %elem_to_reduce2 : f32, f32) {
///     ^bb0(%lhs : f32, %rhs: f32):
///       %res = arith.addf %lhs, %rhs : f32
///       scf.reduce.return %res : f32
///   }, {
///     ^bb0(%lhs : f32, %rhs: f32):
///       %res = arith.mulf %lhs, %rhs : f32
///       scf.reduce.return %res : f32
///   }
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "scf.parallel",
    verifier,
    custom,
    results(results),
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasParallelRegion,
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = ReduceOp
    ),
    types(
        "lowerBound" = Tp::Index,
        "upperBound" = Tp::Index,
        "step" = Tp::Index,
        "initVals" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct ParallelOp<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: Vec<ValueId>,
    #[slot(upper_bound_ty, name = "upperBound")]
    pub upper_bound: Vec<ValueId>,
    #[slot(step_ty)]
    pub step: Vec<ValueId>,
    #[slot(init_vals_ty, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    pub region: RegionId,
    #[dtype(is = index)]
    pub lower_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub upper_bound_ty: Type<'a>,
    #[dtype(is = index)]
    pub step_ty: Type<'a>,
    pub init_vals_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `scf.parallel (%i) = (lbs) to (ubs) step (steps) [init (inits) -> types] { .. } {..}`
impl<'a> Parse<'a> for ParallelOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let names = ivs(p)?;
        p.expect("=")?;
        p.expect("(")?;
        let lbs = p.list(")", |p| p.value())?;
        p.expect_lit("to")?;
        p.expect("(")?;
        let ubs = p.list(")", |p| p.value())?;
        p.expect_lit("step")?;
        p.expect("(")?;
        let steps = p.list(")", |p| p.value())?;
        let inits = if p.eat_kw("init") {
            p.expect("(")?;
            p.list(")", |p| p.value())?
        } else {
            Vec::new()
        };
        let results = if p.eat("->") { crate::op::result_types(p)? } else { Vec::new() };
        if results.len() != inits.len() {
            return p.err("expects the same number of results as initial values");
        }
        let args = names.into_iter().map(|n| (Str::from(n), Type::Index, None)).collect();
        let region = p.region_with_entry(args)?;
        let dict = p.opt_dict()?;
        p.close_region(region, "scf.reduce")?;
        let mut op = ParallelOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = ParallelOpParts { lower_bound: lbs, upper_bound: ubs, step: steps, init_vals: inits, region, lower_bound_ty: Type::Index, upper_bound_ty: Type::Index, step_ty: Type::Index, init_vals_ty: results.clone(), results };
        let state = ParallelOp::state(parts.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for ParallelOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // one step or more (`ParallelOp::verify`)
            if ParallelOp::step(ssa, op).is_empty() {
                return Err("needs at least one tuple element for lowerBound, upperBound and step".into());
            }
            // as many results as reductions (its `scf.reduce`'s regions) and inits
            let results = ssa.results(op).len();
            if let Some(&r) = ssa.regions(op).first()
                && let Some(reduce) = ssa.blocks(r).first().and_then(|b| ssa.last_op(*b)).filter(|o| ssa.name(*o) == "scf.reduce")
                && ssa.regions(reduce).len() != results
            {
                return Err(alloc::format!("expects number of results: {results} to be the same as number of reductions: {}", ssa.regions(reduce).len()));
            }
            let inits = ParallelOp::init_vals(ssa, op).len();
            if inits != results {
                return Err(alloc::format!("expects number of results: {results} to be the same as number of initial values: {inits}"));
            }
            Ok(())
        })
    }
}

impl<'a> crate::Print<'a> for ParallelOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ParallelOp::parts(p.ssa(), op);
        let nl = parts.lower_bound.len();
        let args = p.entry_args(parts.region).map(<[_]>::to_vec).unwrap_or_default();
        if parts.upper_bound.len() != nl || parts.step.len() != nl || parts.results.len() != parts.init_vals.len() || args.len() != nl {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &["operandSegmentSizes"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_str(" (")?;
        p.values(&args, ", ")?;
        p.write_str(") = (")?;
        p.values(&parts.lower_bound, ", ")?;
        p.write_str(") to (")?;
        p.values(&parts.upper_bound, ", ")?;
        p.write_str(") step (")?;
        p.values(&parts.step, ", ")?;
        p.write_char(')')?;
        if !parts.init_vals.is_empty() {
            p.write_str(" init (")?;
            p.values(&parts.init_vals, ", ")?;
            p.write_str(") -> ")?;
            crate::op::write_results(p, &parts.results)?;
        }
        p.write_char(' ')?;
        p.region(parts.region, false)?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parallel_accept_0 {
            input: r#"func.func @parallel_loop(%arg0 : index, %arg1 : index, %arg2 : index) {
  scf.parallel (%i) = (%arg0) to (%arg1) step (%arg2) {}
  return
}
"#,
            custom: r#"module {
  func.func @parallel_loop(%arg0: index, %arg1: index, %arg2: index) {
    scf.parallel (%arg3) = (%arg0) to (%arg1) step (%arg2) {
      scf.reduce 
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "parallel_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg3: index):
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_1 {
            input: r#"func.func @no_hoist_parallel(
    %lb: index,
    %ub: index,
    %step: index) {
  scf.parallel (%i) = (%lb) to (%ub) step (%step) {
      %0 = memref.alloc() : memref<2xf32>
      scf.reduce
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_hoist_parallel(%arg0: index, %arg1: index, %arg2: index) {
    scf.parallel (%arg3) = (%arg0) to (%arg1) step (%arg2) {
      %alloc = memref.alloc() : memref<2xf32>
      scf.reduce 
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "no_hoist_parallel"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg3: index):
      %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2xf32>
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_2 {
            input: r#"func.func @clone_constant(%arg0: memref<?xf32>, %lb: index, %ub: index, %st: index) {
  %one = arith.constant 1.0 : f32

  scf.parallel (%i) = (%lb) to (%ub) step (%st) {
    memref.store %one, %arg0[%i] : memref<?xf32>
  }

  return
}
"#,
            custom: r#"module {
  func.func @clone_constant(%arg0: memref<?xf32>, %arg1: index, %arg2: index, %arg3: index) {
    %cst = arith.constant 1.000000e+00 : f32
    scf.parallel (%arg4) = (%arg1) to (%arg2) step (%arg3) {
      memref.store %cst, %arg0[%arg4] : memref<?xf32>
      scf.reduce 
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, index, index, index) -> (), sym_name = "clone_constant"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: index, %arg2: index, %arg3: index):
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    "scf.parallel"(%arg1, %arg2, %arg3) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg4: index):
      "memref.store"(%0, %arg0, %arg4) : (f32, memref<?xf32>, index) -> ()
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify parallel_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "parallel_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.parallel"(%arg0, %arg1, %arg2, %arg0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1>}> ({
    ^bb0(%arg3: index):
      "scf.reduce"() : () -> ()
    }) : (index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.parallel' op expects number of results: 0 to be the same as number of initial values: 1"#,
        }
        reject_verify parallel_cover_3 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "parallel_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.parallel"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0, 0>}> ({
    ^bb0(%arg3: index):
      "scf.reduce"() : () -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.parallel' op needs at least one tuple element for lowerBound, upperBound and step"#,
        }
        reject_verify parallel_cover_4 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "parallel_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    %rx = "scf.parallel"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1, 0>}> ({
    ^bb0(%arg3: index):
      "scf.reduce"() : () -> ()
    }) : (index, index, index) -> (index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.parallel' op expects number of results: 1 to be the same as number of reductions: 0"#,
        }
        reject_verify parallel_cover_0 {
            input: r#"func.func @f() {
  scf.parallel () = () to () step () {
    scf.reduce
  }
  return
}
"#,
            error: r#"'scf.parallel' op needs at least one tuple element for lowerBound, upperBound and step"#,
        }
    }
}

impl<'a> crate::LoopLikeOpInterface<'a> for ParallelOp<'a> {
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        alloc::vec![ssa.region(op, 0)]
    }

    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0))
    }

    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(ParallelOp::lower_bound(ssa, op).iter().map(|v| crate::Ofr::V(*v)).collect())
    }

    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(ParallelOp::upper_bound(ssa, op).iter().map(|v| crate::Ofr::V(*v)).collect())
    }

    fn get_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(ParallelOp::step(ssa, op).iter().map(|v| crate::Ofr::V(*v)).collect())
    }
}
