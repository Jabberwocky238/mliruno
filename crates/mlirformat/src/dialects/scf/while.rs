#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "scf.while",
    custom,
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock
    ),
    types(
        "inits" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct While<'a> {
    #[slot(inits_ty)]
    pub inits: Vec<ValueId>,
    pub before: RegionId,
    pub after: RegionId,
    pub inits_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for While<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = While::parts(p.ssa(), op);
        let args = p.blocks_of(parts.before).first().map(|b| p.args_of(*b));
        let Some(args) = args.filter(|a| a.len() == parts.inits.len()) else {
            return p.generic(op);
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if !parts.inits.is_empty() {
            p.write_str(" (")?;
            bind(p, &args, &parts.inits)?;
            p.write_char(')')?;
        }
        write!(p, " : {} ", Signature(&parts.inits_ty, &parts.results))?;
        p.region(parts.before, false)?;
        p.write_str(" do ")?;
        let after_args = p.blocks_of(parts.after).first().is_some_and(|b| !p.args_of(*b).is_empty());
        p.region(parts.after, after_args)?;
        p.attr_dict("attributes ", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for While<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (mut names, mut inits) = (Vec::new(), Vec::new());
        if p.eat("(") {
            while !p.eat(")") {
                names.push(String::from(p.sigil('%')?));
                p.expect("=")?;
                inits.push(p.value()?);
                p.eat(",");
            }
        }
        p.expect(":")?;
        let FunctionType { inputs: inits_ty, results } = p.fn_ty()?;
        if inits_ty.len() != inits.len() {
            return p.err(alloc::format!("expected as many input types as operands (expected {} got {})", inits.len(), inits_ty.len()));
        }
        let args = names.into_iter().zip(&inits_ty).map(|(name, ty)| (Str::from(name), ty.clone(), None)).collect();
        let before = p.region_with_entry(args)?;
        p.expect_lit("do")?;
        let after = p.region()?;
        let attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let (__inits, __before, __after, __inits_ty, __results, __attrs, __loc,) = (inits, before, after, inits_ty, results, attrs, p.opt_loc()?,);
        let op = While { ..Default::default() };
        let state = While::state(WhileParts { inits: __inits, before: __before, after: __after, inits_ty: __inits_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept while_accept_0 {
            input: r#"#no_unroll = #llvm.loop_annotation<unroll = <disable = true>>
func.func @simple_while_loops_annotation(%arg0 : i1) {
  scf.while : () -> () {
    scf.condition(%arg0)
  } do {
    scf.yield
  } attributes {llvm.loop_annotation = #no_unroll}
  return
}
"#,
            custom: r#"#loop_unroll = #llvm.loop_unroll<disable = true>
#loop_annotation = #llvm.loop_annotation<unroll = #loop_unroll>
module {
  func.func @simple_while_loops_annotation(%arg0: i1) {
    scf.while : () -> () {
      scf.condition(%arg0)
    } do {
      scf.yield
    } attributes {llvm.loop_annotation = #loop_annotation}
    return
  }
}

"#,
            generic: r#"#loop_unroll = #llvm.loop_unroll<disable = true>
#loop_annotation = #llvm.loop_annotation<unroll = #loop_unroll>
"builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "simple_while_loops_annotation"}> ({
  ^bb0(%arg0: i1):
    "scf.while"() ({
      "scf.condition"(%arg0) : (i1) -> ()
    }, {
      "scf.yield"() : () -> ()
    }) {llvm.loop_annotation = #loop_annotation} : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept while_accept_1 {
            input: r#"func.func @different_before_after_args() -> tensor<f32> {
  %true = arith.constant true
  %cst = arith.constant dense<0.0> : tensor<f32>
  %0 = scf.while (%arg4 = %true) : (i1) -> (tensor<f32>) {
    scf.condition(%true) %cst : tensor<f32>
  } do {
  ^bb0(%arg4: tensor<f32>):
    scf.yield %true : i1
  }
  return %0 : tensor<f32>
}
"#,
            custom: r#"module {
  func.func @different_before_after_args() -> tensor<f32> {
    %true = arith.constant true
    %cst = arith.constant dense<0.000000e+00> : tensor<f32>
    %0 = scf.while (%arg0 = %true) : (i1) -> tensor<f32> {
      scf.condition(%true) %cst : tensor<f32>
    } do {
    ^bb0(%arg0: tensor<f32>):
      scf.yield %true : i1
    }
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> tensor<f32>, sym_name = "different_before_after_args"}> ({
    %0 = "arith.constant"() <{value = true}> : () -> i1
    %1 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<f32>}> : () -> tensor<f32>
    %2 = "scf.while"(%0) ({
    ^bb0(%arg1: i1):
      "scf.condition"(%0, %1) : (i1, tensor<f32>) -> ()
    }, {
    ^bb0(%arg0: tensor<f32>):
      "scf.yield"(%0) : (i1) -> ()
    }) : (i1) -> tensor<f32>
    "func.return"(%2) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept while_accept_2 {
            input: r#"func.func private @use(i32)

func.func @while_load_after(%cond: i1) {
  %c5 = arith.constant 5 : i32
  %alloca = memref.alloca() : memref<i32>
  memref.store %c5, %alloca[] : memref<i32>
  scf.while : () -> () {
    scf.condition(%cond)
  } do {
    %load = memref.load %alloca[] : memref<i32>
    func.call @use(%load) : (i32) -> ()
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func private @use(i32)
  func.func @while_load_after(%arg0: i1) {
    %c5_i32 = arith.constant 5 : i32
    %alloca = memref.alloca() : memref<i32>
    memref.store %c5_i32, %alloca[] : memref<i32>
    scf.while : () -> () {
      scf.condition(%arg0)
    } do {
      %0 = memref.load %alloca[] : memref<i32>
      func.call @use(%0) : (i32) -> ()
      scf.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (), sym_name = "use", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (i1) -> (), sym_name = "while_load_after"}> ({
  ^bb0(%arg0: i1):
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i32>
    "memref.store"(%0, %1) : (i32, memref<i32>) -> ()
    "scf.while"() ({
      "scf.condition"(%arg0) : (i1) -> ()
    }, {
      %2 = "memref.load"(%1) : (memref<i32>) -> i32
      "func.call"(%2) <{callee = @use}> : (i32) -> ()
      "scf.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for While<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, _: crate::Succ) -> Vec<ValueId> {
        ssa.operands(op).to_vec()
    }

    /// `WhileOp::getSuccessorRegions`: the `before` region's `scf.condition` goes to `after` or
    /// out, everything else to `before`
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: crate::Point) -> Vec<crate::Succ> {
        use crate::{Point, Succ};
        let in_before = |t: OpId| ssa.parent_block(t).and_then(|b| ssa.block_parent(b)) == Some(ssa.region(op, 0));
        match point {
            Point::Terminator(t) if in_before(t) => alloc::vec![Succ::Region(1), Succ::Parent],
            _ => alloc::vec![Succ::Region(0)],
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        crate::interfaces::region_inputs(ssa, op, successor, 0)
    }
}

impl<'a> crate::LoopLikeOpInterface<'a> for While<'a> {
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        ssa.regions(op).to_vec()
    }

    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<crate::Operand> {
        (0..ssa.operands(op).len()).map(|i| (op, i)).collect()
    }

    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0)
    }

    /// What the `after` region's `scf.yield` passes back to `before`
    fn get_yielded_values_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Operand>> {
        let t = ssa.blocks(ssa.region(op, 1)).first().and_then(|b| ssa.last_op(*b))?;
        Some((0..ssa.operands(t).len()).map(|i| (t, i)).collect())
    }

    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(ssa.results(op).to_vec())
    }
}
