#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "scf.if",
    custom,
    results(results),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        NoRegionArguments,
        RecursivelySpeculatableImplTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp
    ),
    kinds(operands = [K::Integer]),
    types(
        "condition" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct If<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = i1)]
    pub condition_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for If<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = If::parts(p.ssa(), op);
        if !plain(p, parts.then_region, 1) || p.region_empty(parts.then_region) || !plain(p, parts.else_region, 1) {
            return p.generic(op);
        }
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.condition)?;
        if !parts.results.is_empty() {
            write!(p, " -> ({})", Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        p.region_body(parts.then_region, "scf.yield")?;
        if !p.region_empty(parts.else_region) {
            p.write_str(" else ")?;
            p.region_body(parts.else_region, "scf.yield")?;
        }
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for If<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let condition = p.value()?;
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let then_region = p.region()?;
        p.close_region(then_region, "scf.yield")?;
        let else_region = match p.eat_kw("else") {
            true => {
                let r = p.region()?;
                p.close_region(r, "scf.yield")?;
                r
            }
            false => p.empty_region(),
        };
        let (__condition, __then_region, __else_region, __condition_ty, __results, __attrs, __loc,) = (condition, then_region, else_region, Type::I1, results, p.opt_dict()?, p.opt_loc()?,);
        let op = If { ..Default::default() };
        let state = If::state(IfParts { condition: __condition, then_region: __then_region, else_region: __else_region, condition_ty: __condition_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept if_accept_0 {
            input: r#"func.func @empty_if1(%cond: i1) {
  scf.if %cond {
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_if1(%arg0: i1) {
    scf.if %arg0 {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "empty_if1"}> ({
  ^bb0(%arg0: i1):
    "scf.if"(%arg0) ({
      "scf.yield"() : () -> ()
    }, {
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_accept_1 {
            input: r#"func.func @empty_if2(%cond: i1) {
  scf.if %cond {
    scf.yield
  } else {
    scf.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_if2(%arg0: i1) {
    scf.if %arg0 {
    } else {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "empty_if2"}> ({
  ^bb0(%arg0: i1):
    "scf.if"(%arg0) ({
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_accept_2 {
            input: r#"func.func @empty_else(%cond: i1, %v : memref<i1>) {
  scf.if %cond {
    memref.store %cond, %v[] : memref<i1>
  } else {
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_else(%arg0: i1, %arg1: memref<i1>) {
    scf.if %arg0 {
      memref.store %arg0, %arg1[] : memref<i1>
    } else {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, memref<i1>) -> (), sym_name = "empty_else"}> ({
  ^bb0(%arg0: i1, %arg1: memref<i1>):
    "scf.if"(%arg0) ({
      "memref.store"(%arg0, %arg1) : (i1, memref<i1>) -> ()
      "scf.yield"() : () -> ()
    }, {
      "scf.yield"() : () -> ()
    }) : (i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_cover_0 {
            input: r#"func.func @ite(%pred: i1, %then: f32, %else: f32) -> f32 {
  %0 = scf.if %pred -> f32 {
    scf.yield %then : f32
  } else {
    scf.yield %else : f32
  }
  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @ite(%arg0: i1, %arg1: f32, %arg2: f32) -> f32 {
    %0 = scf.if %arg0 -> (f32) {
      scf.yield %arg1 : f32
    } else {
      scf.yield %arg2 : f32
    }
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, f32, f32) -> f32, sym_name = "ite"}> ({
  ^bb0(%arg0: i1, %arg1: f32, %arg2: f32):
    %0 = "scf.if"(%arg0) ({
      "scf.yield"(%arg1) : (f32) -> ()
    }, {
      "scf.yield"(%arg2) : (f32) -> ()
    }) : (i1) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for If<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: crate::Succ) -> Vec<ValueId> {
        Vec::new()
    }

    /// `IfOp::getSuccessorRegions`: in, the `then` region and the `else` one (out when it is
    /// empty); from either, out
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: crate::Point) -> Vec<crate::Succ> {
        use crate::{Point, Succ};
        match point {
            Point::Parent => alloc::vec![Succ::Region(0), if ssa.blocks(ssa.region(op, 1)).is_empty() { Succ::Parent } else { Succ::Region(1) }],
            Point::Terminator(_) => alloc::vec![Succ::Parent],
        }
    }

    /// Of a constant condition, the one region it picks
    fn get_entry_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<crate::Succ> {
        let all = self.get_successor_regions(ssa, op, crate::Point::Parent);
        match operands.first().and_then(crate::selector_of) {
            Some(1) => alloc::vec![all[0]],
            Some(_) => alloc::vec![all[1]],
            None => all,
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        match successor {
            crate::Succ::Region(_) => Vec::new(),
            crate::Succ::Parent => ssa.results(op).to_vec(),
        }
    }

    /// `IfOp::getRegionInvocationBounds`: of a constant condition the region it picks runs once
    /// and the other never, else each at most once
    fn get_region_invocation_bounds<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, operands: &[Option<Attribute<'a>>]) -> Vec<crate::InvocationBounds> {
        use crate::InvocationBounds;
        match operands.first().and_then(crate::selector_of) {
            Some(c) => {
                let t = u32::from(c == 1);
                alloc::vec![InvocationBounds { lower: 0, upper: Some(t) }, InvocationBounds { lower: 0, upper: Some(1 - t) }]
            }
            None => alloc::vec![InvocationBounds { lower: 0, upper: Some(1) }; 2],
        }
    }
}
