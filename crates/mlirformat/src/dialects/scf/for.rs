#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA, ApInt};

#[mlir::op(
    "scf.for",
    verifier,
    custom,
    results(results),
    traits(
        AutomaticAllocationScope,
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::scf::YieldOp
    ),
    ods("unsignedCmp" = C::Unit),
    types(
        "lowerBound" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ]),
        "upperBound" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ]),
        "step" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ]),
        "initArgs" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    ),
    matches("all of {lowerBound, upperBound, step} have same type" = Same(
        What::Type,
        &[
            "lowerBound",
            "upperBound",
            "step"
        ]
    ))
)]
pub struct For<'a> {
    #[slot(lower_bound_ty, name = "lowerBound")]
    pub lower_bound: ValueId,
    #[slot(lower_bound_ty, name = "upperBound")]
    pub upper_bound: ValueId,
    #[slot(lower_bound_ty)]
    pub step: ValueId,
    #[slot(results, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "unsignedCmp")]
    pub unsigned_cmp: bool,
    pub region: RegionId,
    #[dtype(name = "lowerBound_ty")]
    pub lower_bound_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for For<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = For::parts(p.ssa(), op);
        let args = p.blocks_of(parts.region).first().map(|b| p.args_of(*b));
        let Some(args) = args.filter(|a| a.len() == 1 + parts.init_args.len() && parts.results.len() == parts.init_args.len()) else {
            return p.generic(op);
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        if self.unsigned_cmp {
            p.write_str(" unsigned")?;
        }
        p.write_char(' ')?;
        bind(p, &args[..1], &[parts.lower_bound])?;
        p.write_str(" to ")?;
        p.value(parts.upper_bound)?;
        p.write_str(" step ")?;
        p.value(parts.step)?;
        if !parts.init_args.is_empty() {
            p.write_str(" iter_args(")?;
            bind(p, &args[1..], &parts.init_args)?;
            write!(p, ") -> ({})", Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        if parts.lower_bound_ty != Type::Index {
            write!(p, " : {} ", parts.lower_bound_ty)?;
        }
        p.region_body(parts.region, "scf.yield")?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for For<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let unsigned_cmp = p.eat_kw("unsigned");
        let iv = String::from(p.sigil('%')?);
        p.expect("=")?;
        let lower_bound = p.value()?;
        p.expect_lit("to")?;
        let upper_bound = p.value()?;
        p.expect_lit("step")?;
        let step = p.value()?;
        let (mut names, mut init_args) = (Vec::new(), Vec::new());
        if p.eat_kw("iter_args") {
            p.expect("(")?;
            while !p.eat(")") {
                names.push(String::from(p.sigil('%')?));
                p.expect("=")?;
                init_args.push(p.value()?);
                p.eat(",");
            }
        }
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let lower_bound_ty = match p.eat(":") {
            true => p.ty()?,
            false => Type::Index,
        };
        let mut args = alloc::vec![(Str::from(iv), lower_bound_ty.clone(), None)];
        for (name, ty) in names.into_iter().zip(&results) {
            args.push((Str::from(name), ty.clone(), None));
        }
        let region = p.region_with_entry(args)?;
        let attrs = p.opt_dict()?;
        p.close_region(region, "scf.yield")?;
        let (__lower_bound, __upper_bound, __step, __init_args, __unsigned_cmp, __region, __lower_bound_ty, __results, __attrs, __loc,) = (lower_bound, upper_bound, step, init_args, unsigned_cmp, region, lower_bound_ty, results, attrs, p.opt_loc()?,);
        let op = For { unsigned_cmp: __unsigned_cmp, ..Default::default() };
        let state = For::state(ForParts { lower_bound: __lower_bound, upper_bound: __upper_bound, step: __step, init_args: __init_args, region: __region, lower_bound_ty: __lower_bound_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for For<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            // as many inits as results
            if For::init_args(ssa, op).len() != ssa.results(op).len() {
                return Err("mismatch in number of loop-carried values and defined values".into());
            }
            Ok(())
        })
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for For<'a> {
    /// `ForOp::getSpeculatability` (SCF.cpp): a loop of constant step 1 terminates, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if crate::interfaces::constant_int(ssa, For::step(ssa, op)).is_some_and(|c| c.signed() == 1) { crate::Speculatability::RecursivelySpeculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept for_accept_0 {
            input: r#"func.func @nested_region(%arg0 : index, %arg1 : index, %arg2 : index) {
  scf.for %arg3 = %arg0 to %arg1 step %arg2 { }
  return
}
"#,
            custom: r#"module {
  func.func @nested_region(%arg0: index, %arg1: index, %arg2: index) {
    scf.for %arg3 = %arg0 to %arg1 step %arg2 {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "nested_region"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.for"(%arg0, %arg1, %arg2) ({
    ^bb0(%arg3: index):
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept for_accept_1 {
            input: r#"func.func @constant_lower_bound() {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  scf.for %j = %c0 to %c1 step %c1 {
    affine.for %i = %c0 to %c1 {
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @constant_lower_bound() {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    scf.for %arg0 = %c0 to %c1 step %c1 {
      affine.for %arg1 = %c0 to %c1 {
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<()[s0] -> (s0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "constant_lower_bound"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%0, %1, %1) ({
    ^bb0(%arg0: index):
      "affine.for"(%0, %1) <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 1, 1, 0>, step = 1 : index, upperBoundMap = #map}> ({
      ^bb0(%arg1: index):
        "affine.yield"() : () -> ()
      }) : (index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept for_accept_2 {
            input: r#"func.func @forward() {
  %c0 = arith.constant 0 : index
  %c32 = arith.constant 32 : index
  %c1 = arith.constant 1 : index

  scf.for %arg2 = %c0 to %c32 step %c1 {
      %1 = index.add %arg2, %arg2
  }
  return
}
"#,
            custom: r#"module {
  func.func @forward() {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c1 = arith.constant 1 : index
    scf.for %arg0 = %c0 to %c32 step %c1 {
      %0 = index.add %arg0, %arg0
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "forward"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "arith.constant"() <{value = 1 : index}> : () -> index
    "scf.for"(%0, %1, %2) ({
    ^bb0(%arg0: index):
      %3 = "index.add"(%arg0, %arg0) : (index, index) -> index
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept for_cover_0 {
            input: r#"func.func @unsigned_loop(%arg0 : index, %arg1 : index, %arg2 : index) {
  scf.for unsigned %i0 = %arg0 to %arg1 step %arg2 {
    %c1 = arith.constant 1 : index
  }
  return
}
"#,
            custom: r#"module {
  func.func @unsigned_loop(%arg0: index, %arg1: index, %arg2: index) {
    scf.for unsigned %arg3 = %arg0 to %arg1 step %arg2 {
      %c1 = arith.constant 1 : index
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "unsigned_loop"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.for"(%arg0, %arg1, %arg2) <{unsignedCmp}> ({
    ^bb0(%arg3: index):
      %0 = "arith.constant"() <{value = 1 : index}> : () -> index
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify for_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "nested_region"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    "scf.for"(%arg0, %arg1, %arg2, %arg0) ({
    ^bb0(%arg3: index):
      "scf.yield"() : () -> ()
    }) : (index, index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.for' op mismatch in number of loop-carried values and defined values"#,
        }
        reject_verify for_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index) -> (), sym_name = "nested_region"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index):
    %rx = "scf.for"(%arg0, %arg1, %arg2) ({
    ^bb0(%arg3: index):
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> (index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'scf.for' op mismatch in number of loop-carried values and defined values"#,
        }
    }
}

/// The operands the body's terminator yields
fn yielded<O: mlircontext::Registry>(ssa: &SSA<'_, O>, region: RegionId) -> Option<Vec<crate::Operand>> {
    let t = ssa.blocks(region).first().and_then(|b| ssa.last_op(*b))?;
    Some((0..ssa.operands(t).len()).map(|i| (t, i)).collect())
}

impl<'a> For<'a> {
    fn trip_count<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ApInt> {
        crate::interfaces::constant_trip_count(ssa, For::lower_bound(ssa, op), For::upper_bound(ssa, op), For::step(ssa, op), !self.unsigned_cmp)
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for For<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, _: crate::Succ) -> Vec<ValueId> {
        For::init_args(ssa, op).to_vec()
    }

    /// `ForOp::getSuccessorRegions`: of a known trip count, none skips the body and one leaves
    /// after it
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: crate::Point) -> Vec<crate::Succ> {
        use crate::{Point, Succ};
        match (self.trip_count(ssa, op), point) {
            (Some(n), Point::Parent) if n.is_zero() => alloc::vec![Succ::Parent],
            (Some(_), Point::Parent) => alloc::vec![Succ::Region(0)],
            (Some(n), Point::Terminator(_)) if n == ApInt::new(n.width, 1) => alloc::vec![Succ::Parent],
            _ => alloc::vec![Succ::Region(0), Succ::Parent],
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        crate::interfaces::region_inputs(ssa, op, successor, 1)
    }
}

impl<'a> crate::LoopLikeOpInterface<'a> for For<'a> {
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        alloc::vec![ssa.region(op, 0)]
    }

    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        let args = crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0);
        Some(args.into_iter().take(1).collect())
    }

    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::V(For::lower_bound(ssa, op))])
    }

    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::V(For::upper_bound(ssa, op))])
    }

    fn get_loop_steps<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::V(For::step(ssa, op))])
    }

    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 3).map(|i| (op, i)).collect()
    }

    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        crate::interfaces::entry_args(ssa, ssa.region(op, 0), 1)
    }

    fn get_yielded_values_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Operand>> {
        yielded(ssa, ssa.region(op, 0))
    }

    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(ssa.results(op).to_vec())
    }

    fn get_static_trip_count<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<ApInt> {
        self.trip_count(ssa, op)
    }
}
