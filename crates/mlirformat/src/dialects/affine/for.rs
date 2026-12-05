#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Affine as Rules;
use mlircontext::{OpId, SSA, ApInt};

#[mlir::op(
    "affine.for",
    custom,
    results(results),
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::affine::AffineYieldOp
    ),
    ods("step" = C::Index),
    types(
        "lowerBoundOperands" = Tp::Index,
        "upperBoundOperands" = Tp::Index,
        "inits" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
pub struct For<'a> {
    #[slot(lower_bound_operands_ty, name = "lowerBoundOperands")]
    pub lower_bound_operands: Vec<ValueId>,
    #[slot(upper_bound_operands_ty, name = "upperBoundOperands")]
    pub upper_bound_operands: Vec<ValueId>,
    #[slot(results)]
    pub inits: Vec<ValueId>,
    #[attr(name = "lowerBoundMap")]
    pub lower_bound_map: Attribute<'a>,
    #[attr(name = "upperBoundMap")]
    pub upper_bound_map: Attribute<'a>,
    pub step: Attribute<'a>,
    pub region: RegionId,
    #[dtype(name = "lowerBoundOperands_ty", is = index)]
    pub lower_bound_operands_ty: Type<'a>,
    #[dtype(name = "upperBoundOperands_ty", is = index)]
    pub upper_bound_operands_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl For<'_> {
    pub(super) fn step_of(&self) -> Option<i64> {
        match &self.step {
            Attribute::Int { lit, .. } => lit.parse().ok(),
            _ => None,
        }
    }
}

impl<'a> crate::Print<'a> for For<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = For::parts(p.ssa(), op);
        let bounds = {
            let alias = |n: &str| p.alias(n).map(String::from);
            let lo = bound_write(p, &self.lower_bound_map, &parts.lower_bound_operands, "max", &alias);
            let hi = bound_write(p, &self.upper_bound_map, &parts.upper_bound_operands, "min", &alias);
            lo.zip(hi)
        };
        let args = p.blocks_of(parts.region).first().map(|b| p.args_of(*b));
        let shaped = args.filter(|a| a.len() == 1 + parts.inits.len() && parts.results.len() == parts.inits.len());
        let (Some((lo, hi)), Some(args), Some(step)) = (bounds, shaped, self.step_of()) else {
            return p.generic(op);
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(args[0])?;
        p.loc(&None)?;
        p.write_str(" = ")?;
        bound_put(p, &lo)?;
        p.write_str(" to ")?;
        bound_put(p, &hi)?;
        if step != 1 {
            write!(p, " step {step}")?;
        }
        if !parts.inits.is_empty() {
            p.write_str(" iter_args(")?;
            for (i, (a, v)) in args[1..].iter().zip(&parts.inits).enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(*a)?;
                p.write_str(" = ")?;
                p.value(*v)?;
            }
            write!(p, ") -> ({})", Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        p.region_body(parts.region, "affine.yield")?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for For<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let iv = String::from(p.sigil('%')?);
        let iv_loc = p.opt_loc()?.map(|l| Str::Owned(String::from(&*l)));
        p.expect("=")?;
        let (lower_bound_map, lower_bound_operands) = read_bound(p, "max")?;
        p.expect_lit("to")?;
        let (upper_bound_map, upper_bound_operands) = read_bound(p, "min")?;
        let step = match p.eat_kw("step") {
            true => {
                let n = p.attr()?.int().or_else(|e| p.err(e.0))?;
                if n <= 0 {
                    return p.err("affine.for: expected step to be representable as a positive signed integer");
                }
                Attribute::Int { lit: Str::Owned(format!("{n}")), ty: Some(Type::Index) }
            }
            false => Attribute::Int { lit: Str::Borrowed("1"), ty: Some(Type::Index) },
        };
        let (mut names, mut inits) = (Vec::new(), Vec::new());
        if p.eat_kw("iter_args") {
            p.expect("(")?;
            while !p.eat(")") {
                names.push(String::from(p.sigil('%')?));
                p.expect("=")?;
                inits.push(p.value()?);
                p.eat(",");
            }
        }
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let mut args = alloc::vec![(Str::from(iv), Type::Index, iv_loc)];
        for (name, ty) in names.into_iter().zip(&results) {
            args.push((Str::from(name), ty.clone(), None));
        }
        let region = p.region_with_entry(args)?;
        let attrs = p.opt_dict()?;
        p.close_region(region, "affine.yield")?;
        let (__lower_bound_operands, __upper_bound_operands, __inits, __lower_bound_map, __upper_bound_map, __step, __region, __lower_bound_operands_ty, __upper_bound_operands_ty, __results, __attrs, __loc,) = (lower_bound_operands, upper_bound_operands, inits, lower_bound_map, upper_bound_map, step, region, Type::Index, Type::Index, results, attrs, p.opt_loc()?,);
        let op = For { lower_bound_map: __lower_bound_map, upper_bound_map: __upper_bound_map, step: __step, ..Default::default() };
        let state = For::state(ForParts { lower_bound_operands: __lower_bound_operands, upper_bound_operands: __upper_bound_operands, inits: __inits, region: __region, lower_bound_operands_ty: __lower_bound_operands_ty, upper_bound_operands_ty: __upper_bound_operands_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for For<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let (lb, ub) = if v.ssa().name(op) == "affine.for" { ("lowerBoundMap", "upperBoundMap") } else { ("lowerBoundsMap", "upperBoundsMap") };
            if Rules::map(v, op, lb).is_some_and(|m| m.results == 0) {
                return Err("expected lower bound map to have at least one result".into());
            }
            if Rules::map(v, op, ub).is_some_and(|m| m.results == 0) {
                return Err("expected upper bound map to have at least one result".into());
            }
            Ok(())
        })
    }
}


impl<'a> crate::ConditionallySpeculatable<'a> for For<'a> {
    /// `AffineForOp::getSpeculatability` (AffineOps.cpp): a loop of step 1 terminates, its body speculatable as its ops are
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        if self.step_of() == Some(1) { crate::Speculatability::RecursivelySpeculatable } else { crate::Speculatability::NotSpeculatable }
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept for_accept_0 {
            input: r#"func.func @affine_loop_no_use_iv() {
  affine.for %arg0 = 0 to 79 {
  } {tag = "for"}
  return
}
"#,
            custom: r#"module {
  func.func @affine_loop_no_use_iv() {
    affine.for %arg0 = 0 to 79 {
    } {tag = "for"}
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (79)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "affine_loop_no_use_iv"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "affine.yield"() : () -> ()
    }) {tag = "for"} : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept for_accept_1 {
            input: r#"func.func @relative_bounds(%arg: index) {
  affine.for %i = affine_map<(d0) -> (d0)>(%arg) to affine_map<(d0) -> (d0 + 4)>(%arg) {
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> (d0 + 4)>
module {
  func.func @relative_bounds(%arg0: index) {
    affine.for %arg1 = #map(%arg0) to #map1(%arg0) {
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> (d0 + 4)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "relative_bounds"}> ({
  ^bb0(%arg0: index):
    "affine.for"(%arg0, %arg0) <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 1, 1, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg1: index):
      "affine.yield"() : () -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept for_accept_2 {
            input: r#"func.func @func_noop() {
  return
}

func.func @inline_into_affine_ops() {
  affine.for %i = 1 to 10 {
    func.call @func_noop() : () -> ()
  }
  return
}
"#,
            custom: r#"module {
  func.func @func_noop() {
    return
  }
  func.func @inline_into_affine_ops() {
    affine.for %arg0 = 1 to 10 {
      func.call @func_noop() : () -> ()
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify for_reject_verify_3 {
            input: r#"#map = affine_map<() -> ()>
#map1 = affine_map<() -> (1)>
func.func @no_lower_bound() {
  affine.for %i = max #map() to min #map1() {
  }
  return
}
"#,
            error: r#"'affine.for' op expected lower bound map to have at least one result"#,
        }
        reject_verify for_reject_verify_4 {
            input: r#"#map = affine_map<() -> ()>
#map1 = affine_map<() -> (1)>
func.func @no_upper_bound() {
  affine.for %i = max #map1() to min #map() {
  }
  return
}
"#,
            error: r#"'affine.for' op expected upper bound map to have at least one result"#,
        }
        accept for_cover_0 {
            input: r#"func.func @for_empty_body_folder_iv_yield() -> index {
  %c18 = arith.constant 18 : index
  %10 = affine.for %arg3 = 0 to 114 iter_args(%arg4 = %c18) -> (index) {
    affine.yield %arg3 : index
  }
  return %10 : index
}
"#,
            custom: r#"module {
  func.func @for_empty_body_folder_iv_yield() -> index {
    %c18 = arith.constant 18 : index
    %0 = affine.for %arg0 = 0 to 114 iter_args(%arg1 = %c18) -> (index) {
      affine.yield %arg0 : index
    }
    return %0 : index
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (114)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "for_empty_body_folder_iv_yield"}> ({
    %0 = "arith.constant"() <{value = 18 : index}> : () -> index
    %1 = "affine.for"(%0) <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 1>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index, %arg1: index):
      "affine.yield"(%arg0) : (index) -> ()
    }) : (index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> For<'a> {
    /// The constant of a bound map of one constant result
    fn constant_bound(map: &Attribute<'a>) -> Option<i64> {
        let m = AffineMap::try_from(map).ok()?;
        match m.results.as_slice() {
            [AffineExpr::Const(c)] => Some(*c),
            _ => None,
        }
    }

    fn step_value(&self) -> Option<i64> {
        self.step.int().ok().and_then(|s| i64::try_from(s).ok())
    }

    /// Its trip count where its bounds are constants
    fn trip_count(&self) -> Option<i64> {
        let (lb, ub, step) = (Self::constant_bound(&self.lower_bound_map)?, Self::constant_bound(&self.upper_bound_map)?, self.step_value()?);
        (step > 0).then(|| if ub <= lb { 0 } else { (ub - lb + step - 1) / step })
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for For<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, _: crate::Succ) -> Vec<ValueId> {
        For::inits(ssa, op).to_vec()
    }

    /// `AffineForOp::getSuccessorRegions`: of a known trip count, none skips the body and one
    /// leaves after it
    fn get_successor_regions<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, point: crate::Point) -> Vec<crate::Succ> {
        use crate::{Point, Succ};
        match (self.trip_count(), point) {
            (Some(1), Point::Terminator(_)) | (Some(0), Point::Parent) => alloc::vec![Succ::Parent],
            (Some(0), Point::Terminator(_)) => Vec::new(),
            (Some(_), Point::Parent) => alloc::vec![Succ::Region(0)],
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
        Some(crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0).into_iter().take(1).collect())
    }

    /// Its lower bound where it is a constant (upstream: `std::nullopt` otherwise)
    fn get_loop_lower_bounds<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::C(Self::constant_bound(&self.lower_bound_map)?)])
    }

    fn get_loop_upper_bounds<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::C(Self::constant_bound(&self.upper_bound_map)?)])
    }

    fn get_loop_steps<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId) -> Option<Vec<crate::Ofr>> {
        Some(alloc::vec![crate::Ofr::C(self.step_value()?)])
    }

    fn get_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 2).map(|i| (op, i)).collect()
    }

    fn get_region_iter_args<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<ValueId> {
        crate::interfaces::entry_args(ssa, ssa.region(op, 0), 1)
    }

    fn get_yielded_values_mutable<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<crate::Operand>> {
        let t = ssa.blocks(ssa.region(op, 0)).first().and_then(|b| ssa.last_op(*b))?;
        Some((0..ssa.operands(t).len()).map(|i| (t, i)).collect())
    }

    fn get_loop_results<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(ssa.results(op).to_vec())
    }

    fn get_static_trip_count<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId) -> Option<ApInt> {
        Some(ApInt::new(64, i128::from(self.trip_count()?)))
    }
}
