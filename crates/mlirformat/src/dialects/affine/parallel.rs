#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Affine as Rules;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "affine.parallel",
    custom,
    results(results),
    traits(
        AutomaticAllocationScope,
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        MemRefsNormalizable,
        RecursivelySpeculatableImplTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::affine::AffineYieldOp
    ),
    ods(
        "lowerBoundsGroups" = C::Elements {
            elem: Elem::Int(32),
            shape: None
        },
        "upperBoundsGroups" = C::Elements {
            elem: Elem::Int(32),
            shape: None
        }
    ),
    types(
        "mapOperands" = Tp::Index,
        "results" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
pub struct Parallel<'a> {
    #[slot(map_operands_ty, name = "mapOperands")]
    pub map_operands: Vec<ValueId>,
    pub reductions: Attribute<'a>,
    #[attr(name = "lowerBoundsMap")]
    pub lower_bounds_map: Attribute<'a>,
    #[attr(name = "lowerBoundsGroups")]
    pub lower_bounds_groups: Attribute<'a>,
    #[attr(name = "upperBoundsMap")]
    pub upper_bounds_map: Attribute<'a>,
    #[attr(name = "upperBoundsGroups")]
    pub upper_bounds_groups: Attribute<'a>,
    pub steps: Attribute<'a>,
    pub region: RegionId,
    #[dtype(name = "mapOperands_ty", is = index)]
    pub map_operands_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for Parallel<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = Parallel::parts(p.ssa(), op);
        let (lo, hi) = {
            let alias = |n: &str| p.alias(n).map(String::from);
            (map_body(&self.lower_bounds_map, &alias), map_body(&self.upper_bounds_map, &alias))
        };
        let entry = p.blocks_of(parts.region).first().map(|b| p.args_of(*b));
        let (Some(lo_text), Some(hi_text), Some(steps), Some(entry)) = (lo, hi, self.steps.int_values(), entry) else {
            return p.generic(op);
        };
        let (Some(lm), Some(hm)) = (AffineMap::parse(&lo_text), AffineMap::parse(&hi_text)) else {
            return p.generic(op);
        };
        let ivs = entry.len();
        let inputs = |m: &AffineMap| (m.dims as usize) + (m.syms as usize);
        let split = inputs(&lm);
        let (Some(lg), Some(ug)) = (groups_of(&self.lower_bounds_groups, ivs), groups_of(&self.upper_bounds_groups, ivs)) else {
            return p.generic(op);
        };
        let shaped = lm.results.len() == lg.iter().sum::<usize>()
            && hm.results.len() == ug.iter().sum::<usize>()
            && steps.len() == ivs
            && split + inputs(&hm) == parts.map_operands.len();
        let kinds: Option<Vec<&str>> = match &self.reductions {
            Attribute::Array(xs) => xs.iter().map(|x| ATOMIC_RMW_KINDS.get(usize::try_from(x.int().ok()?).ok()?).copied()).collect(),
            _ => None,
        };
        let Some(kinds) = kinds.filter(|k| k.len() == parts.results.len()) else {
            return p.generic(op);
        };
        if !shaped {
            return p.generic(op);
        }
        let (lt, ht) = (indices_texts(p, &parts.map_operands[..split]), indices_texts(p, &parts.map_operands[split..]));
        if indices_read(&indices_write(&lm, &lt)) != Some((lo_text.clone(), lt.clone())) || indices_read(&indices_write(&hm, &ht)) != Some((hi_text.clone(), ht.clone())) {
            return p.generic(op);
        }
        let (lows, highs) = (grouped(&lm, &lt, &lg, "max"), grouped(&hm, &ht, &ug, "min"));
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        let names = entry.iter().map(|x| p.value_text(*x)).collect::<Vec<_>>().join(", ");
        write!(p, " ({names}) = ({lows}) to ({highs})")?;
        if steps.iter().any(|s| *s != 1) {
            write!(p, " step ({})", steps.iter().map(|s| format!("{s}")).collect::<Vec<_>>().join(", "))?;
        }
        if !kinds.is_empty() {
            write!(p, " reduce ({}) -> ({})", kinds.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(", "), Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        p.region_body(parts.region, "affine.yield")?;
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for Parallel<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let ivs = read_names(p)?;
        p.expect("=")?;
        let (lower_bounds_map, lower_ops, lower_groups) = read_bounds(p)?;
        p.expect_lit("to")?;
        let (upper_bounds_map, upper_ops, upper_groups) = read_bounds(p)?;
        let steps = match p.eat_kw("step") {
            true => read_names(p)?.iter().map(|s| s.parse::<i64>().unwrap_or(1)).collect(),
            false => alloc::vec![1; ivs.len()],
        };
        let (mut reductions, mut results) = (Vec::new(), Vec::new());
        if p.eat_kw("reduce") {
            p.expect("(")?;
            while !p.eat(")") {
                let Attribute::Str { lit, .. } = p.attr()? else { return p.err("affine.parallel: a reduction is a string") };
                let Some(k) = ATOMIC_RMW_KINDS.iter().position(|k| *k == &*lit) else { return p.err(format!("invalid reduction value: \"{lit}\"")) };
                reductions.push(Attribute::Int { lit: Str::Owned(format!("{k}")), ty: None });
                p.eat(",");
            }
            p.expect("->")?;
            results = p.results_ty()?;
        }
        let args = ivs.into_iter().map(|n| (Str::from(n), Type::Index, None)).collect();
        let region = p.region_with_entry(args)?;
        p.close_region(region, "affine.yield")?;
        let mut map_operands = lower_ops;
        map_operands.extend(upper_ops);
        let (__map_operands, __reductions, __lower_bounds_map, __lower_bounds_groups, __upper_bounds_map, __upper_bounds_groups, __steps, __region, __map_operands_ty, __results, __attrs, __loc,) = (map_operands, Attribute::Array(reductions), lower_bounds_map, groups_attr(&lower_groups), upper_bounds_map, groups_attr(&upper_groups), Attribute::int_array(&steps), region, Type::Index, results, p.opt_dict()?, p.opt_loc()?,);
        let op = Parallel { reductions: __reductions, lower_bounds_map: __lower_bounds_map, lower_bounds_groups: __lower_bounds_groups, upper_bounds_map: __upper_bounds_map, upper_bounds_groups: __upper_bounds_groups, steps: __steps, ..Default::default() };
        let state = Parallel::state(ParallelParts { map_operands: __map_operands, region: __region, map_operands_ty: __map_operands_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for Parallel<'a> {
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept parallel_accept_0 {
            input: r#"func.func @affine_parallel_assign_reduction_no_crash(%n: index) -> i32 {
  %0 = affine.parallel (%i) = (0) to (%n) reduce ("assign") -> i32 {
    %c0 = arith.constant 0 : i32
    affine.yield %c0 : i32
  }
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @affine_parallel_assign_reduction_no_crash(%arg0: index) -> i32 {
    %0 = affine.parallel (%arg1) = (0) to (%arg0) reduce ("assign") -> (i32) {
      %c0_i32 = arith.constant 0 : i32
      affine.yield %c0_i32 : i32
    }
    return %0 : i32
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> i32, sym_name = "affine_parallel_assign_reduction_no_crash"}> ({
  ^bb0(%arg0: index):
    %0 = "affine.parallel"(%arg0) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map, reductions = [3], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map1}> ({
    ^bb0(%arg1: index):
      %1 = "arith.constant"() <{value = 0 : i32}> : () -> i32
      "affine.yield"(%1) : (i32) -> ()
    }) : (index) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_1 {
            input: r#"func.func @normalize_parallel() {
  %cst = arith.constant 1.0 : f32
  %0 = memref.alloc() : memref<2x4xf32>
  affine.parallel (%i, %j) = (0, 1) to (10, 5) step (3, 2) {
    affine.parallel (%k) = (%i) to (%j) {
      affine.store %cst, %0[%i, %k] : memref<2x4xf32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @normalize_parallel() {
    %cst = arith.constant 1.000000e+00 : f32
    %alloc = memref.alloc() : memref<2x4xf32>
    affine.parallel (%arg0, %arg1) = (0, 1) to (10, 5) step (3, 2) {
      affine.parallel (%arg2) = (%arg0) to (%arg1) {
        affine.store %cst, %alloc[%arg0, %arg2] : memref<2x4xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0, 1)>
#map3 = affine_map<() -> (10, 5)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "normalize_parallel"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x4xf32>
    "affine.parallel"() <{lowerBoundsGroups = dense<1> : tensor<2xi32>, lowerBoundsMap = #map2, reductions = [], steps = [3, 2], upperBoundsGroups = dense<1> : tensor<2xi32>, upperBoundsMap = #map3}> ({
    ^bb0(%arg0: index, %arg1: index):
      "affine.parallel"(%arg0, %arg1) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map1, reductions = [], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map1}> ({
      ^bb0(%arg2: index):
        "affine.store"(%0, %1, %arg0, %arg2) <{map = #map}> : (f32, memref<2x4xf32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : (index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept parallel_accept_2 {
            input: r#"#map3 = affine_map<(d0) -> (d0 * 5)>

func.func @affine_parallel_const_bounds() {
  %cst = arith.constant 1.0 : f32
  %c0 = arith.constant 0 : index
  %c4 = arith.constant 4 : index
  %0 = memref.alloc() : memref<4xf32>
  affine.parallel (%i) = (%c0) to (%c0 + %c4) {
    %1 = affine.apply #map3(%i)
    affine.parallel (%j) = (%c0) to (%1) {
      affine.store %cst, %0[%j] : memref<4xf32>
    }
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * 5)>
module {
  func.func @affine_parallel_const_bounds() {
    %cst = arith.constant 1.000000e+00 : f32
    %c0 = arith.constant 0 : index
    %c4 = arith.constant 4 : index
    %alloc = memref.alloc() : memref<4xf32>
    affine.parallel (%arg0) = (%c0) to (%c0 + %c4) {
      %0 = affine.apply #map(%arg0)
      affine.parallel (%arg1) = (%c0) to (%0) {
        affine.store %cst, %alloc[%arg1] : memref<4xf32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 * 5)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<(d0, d1) -> (d0 + d1)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "affine_parallel_const_bounds"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "arith.constant"() <{value = 4 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xf32>
    "affine.parallel"(%1, %1, %2) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map1, reductions = [], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map2}> ({
    ^bb0(%arg0: index):
      %4 = "affine.apply"(%arg0) <{map = #map}> : (index) -> index
      "affine.parallel"(%1, %4) <{lowerBoundsGroups = dense<1> : tensor<1xi32>, lowerBoundsMap = #map1, reductions = [], steps = [1], upperBoundsGroups = dense<1> : tensor<1xi32>, upperBoundsMap = #map1}> ({
      ^bb0(%arg1: index):
        "affine.store"(%0, %3, %arg1) <{map = #map1}> : (f32, memref<4xf32>, index) -> ()
        "affine.yield"() : () -> ()
      }) : (index, index) -> ()
      "affine.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify parallel_reject_verify_3 {
            input: r#"func.func @no_upper_bound_affine_parallel() {
  affine.parallel (%arg2) = (max()) to (1) {
  }
  return
}
"#,
            error: r#"'affine.parallel' op expected lower bound map to have at least one result"#,
        }
        reject_verify parallel_reject_verify_4 {
            input: r#"func.func @no_upper_bound_affine_parallel() {
  affine.parallel (%arg3) = (0) to (min()) {
  }
  return
}
"#,
            error: r#"'affine.parallel' op expected upper bound map to have at least one result"#,
        }
    }
}

impl<'a> crate::LoopLikeOpInterface<'a> for Parallel<'a> {
    fn get_loop_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Vec<RegionId> {
        alloc::vec![ssa.region(op, 0)]
    }

    fn get_loop_induction_vars<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<ValueId>> {
        Some(crate::interfaces::entry_args(ssa, ssa.region(op, 0), 0))
    }
}
