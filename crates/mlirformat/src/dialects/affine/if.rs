#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

#[mlir::op(
    "affine.if",
    custom,
    results(results),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        NoRegionArguments,
        RecursivelySpeculatableImplTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::affine::AffineYieldOp
    ),
    types("results" = Tp::Not(&Tp::Token)),
    verifier
)]
pub struct If<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    pub condition: Attribute<'a>,
    #[region(name = "thenRegion")]
    pub then_region: RegionId,
    #[region(name = "elseRegion")]
    pub else_region: RegionId,
    #[dtype(is = index)]
    pub args_ty: Type<'a>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for If<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = If::parts(p.ssa(), op);
        let body = {
            let alias = |n: &str| p.alias(n).map(String::from);
            body_of(&self.condition, "affine_set", &alias)
        };
        let shaped = body
            .as_deref()
            .and_then(|b| IntegerSet::parse(b))
            .filter(|s| (s.dims as usize) + (s.syms as usize) == parts.args.len());
        let Some(set) = shaped else {
            return p.generic(op);
        };
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write_call(p, &self.condition, &parts.args, set.dims as usize)?;
        match &*parts.results {
            [] => {}
            [t] => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.write_char(' ')?;
        p.region_body(parts.then_region, "affine.yield")?;
        if !p.region_empty(parts.else_region) {
            p.write_str(" else ")?;
            p.region_body(parts.else_region, "affine.yield")?;
        }
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for If<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let condition = p.attr()?;
        let args = read_call(p)?;
        let results = match p.eat("->") {
            true => p.results_ty()?,
            false => Vec::new(),
        };
        let then_region = p.region()?;
        p.close_region(then_region, "affine.yield")?;
        let else_region = match p.eat_kw("else") {
            true => {
                let r = p.region()?;
                p.close_region(r, "affine.yield")?;
                r
            }
            false => p.empty_region(),
        };
        let (__args, __condition, __then_region, __else_region, __args_ty, __results, __attrs, __loc,) = (args, condition, then_region, else_region, Type::Index, results, p.opt_dict()?, p.opt_loc()?,);
        let op = If { condition: __condition, ..Default::default() };
        let state = If::state(IfParts { args: __args, then_region: __then_region, else_region: __else_region, args_ty: __args_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for If<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first())
                && ir.blocks(*r).first().is_some_and(|b| !ir.args(*b).is_empty())
            {
                return Err("region #0 should have no arguments".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept if_accept_0 {
            input: r#"func.func @invariant_affine_if() {
  %m = memref.alloc() : memref<10xf32>
  %cf8 = arith.constant 8.0 : f32
  affine.for %arg0 = 0 to 10 {
    affine.for %arg1 = 0 to 20 {
      affine.if affine_set<(d0, d1) : (d1 - d0 >= 0)> (%arg0, %arg0) {
          %cf9 = arith.addf %cf8, %cf8 : f32
      }
    }
  }


  return
}
"#,
            custom: r#"#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
module {
  func.func @invariant_affine_if() {
    %alloc = memref.alloc() : memref<10xf32>
    %cst = arith.constant 8.000000e+00 : f32
    affine.for %arg0 = 0 to 10 {
      affine.for %arg1 = 0 to 20 {
        affine.if #set(%arg0, %arg0) {
          %0 = arith.addf %cst, %cst : f32
        }
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (20)>
#map2 = affine_map<() -> (10)>
#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "invariant_affine_if"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    %1 = "arith.constant"() <{value = 8.000000e+00 : f32}> : () -> f32
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
      ^bb0(%arg1: index):
        "affine.if"(%arg0, %arg0) <{condition = #set}> ({
          %2 = "arith.addf"(%1, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
          "affine.yield"() : () -> ()
        }, {
        }) : (index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_accept_1 {
            input: r#"func.func @invariant_affine_if2() {
  %m = memref.alloc() : memref<10xf32>
  %cf8 = arith.constant 8.0 : f32
  affine.for %arg0 = 0 to 10 {
    affine.for %arg1 = 0 to 10 {
      affine.if affine_set<(d0, d1) : (d1 - d0 >= 0)> (%arg0, %arg0) {
          %cf9 = arith.addf %cf8, %cf8 : f32
          affine.store %cf9, %m[%arg1] : memref<10xf32>
      }
    }
  }


  return
}
"#,
            custom: r#"#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
module {
  func.func @invariant_affine_if2() {
    %alloc = memref.alloc() : memref<10xf32>
    %cst = arith.constant 8.000000e+00 : f32
    affine.for %arg0 = 0 to 10 {
      affine.for %arg1 = 0 to 10 {
        affine.if #set(%arg0, %arg0) {
          %0 = arith.addf %cst, %cst : f32
          affine.store %0, %alloc[%arg1] : memref<10xf32>
        }
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (10)>
#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "invariant_affine_if2"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    %1 = "arith.constant"() <{value = 8.000000e+00 : f32}> : () -> f32
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg1: index):
        "affine.if"(%arg0, %arg0) <{condition = #set}> ({
          %2 = "arith.addf"(%1, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
          "affine.store"(%2, %0, %arg1) <{map = #map}> : (f32, memref<10xf32>, index) -> ()
          "affine.yield"() : () -> ()
        }, {
        }) : (index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept if_accept_2 {
            input: r#"func.func @invariant_affine_if() {
  %m = memref.alloc() : memref<10xf32>
  %cf8 = arith.constant 8.0 : f32
  affine.for %arg0 = 0 to 10 {
    affine.for %arg1 = 0 to 10 {
      affine.if affine_set<(d0, d1) : (d1 - d0 >= 0)> (%arg0, %arg0) {
          %cf9 = arith.addf %cf8, %cf8 : f32
          affine.store %cf9, %m[%arg0] : memref<10xf32>

      }
    }
  }



  return
}
"#,
            custom: r#"#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
module {
  func.func @invariant_affine_if() {
    %alloc = memref.alloc() : memref<10xf32>
    %cst = arith.constant 8.000000e+00 : f32
    affine.for %arg0 = 0 to 10 {
      affine.for %arg1 = 0 to 10 {
        affine.if #set(%arg0, %arg0) {
          %0 = arith.addf %cst, %cst : f32
          affine.store %0, %alloc[%arg0] : memref<10xf32>
        }
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (10)>
#set = affine_set<(d0, d1) : (d1 - d0 >= 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "invariant_affine_if"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<10xf32>
    %1 = "arith.constant"() <{value = 8.000000e+00 : f32}> : () -> f32
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg0: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg1: index):
        "affine.if"(%arg0, %arg0) <{condition = #set}> ({
          %2 = "arith.addf"(%1, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
          "affine.store"(%2, %0, %arg0) <{map = #map}> : (f32, memref<10xf32>, index) -> ()
          "affine.yield"() : () -> ()
        }, {
        }) : (index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify if_reject_verify_3 {
            input: r#"#set0 = affine_set<(i)[N] : (i >= 0, N - i >= 0)>

func.func @affine_if_invalid_sym() {
  affine.for %i0 = 0 to 7 {
    affine.if #set0(%i0)[%i0] {}
  }
  return
}
"#,
            error: r#"'affine.if' op operand cannot be used as a symbol"#,
        }
        reject_verify if_reject_verify_4 {
            input: r#"func.func @affine_if_with_then_region_args(%N: index) {
  %c = arith.constant 200 : index
  %i = arith.constant 20: index
  affine.if affine_set<(i)[N] : (i - 2 >= 0, 4 - i >= 0)>(%i)[%c]  {
    ^bb0(%arg:i32):
      %w = affine.apply affine_map<(d0,d1)[s0] -> (d0+d1+s0)> (%i, %i) [%N]
  }
  return
}
"#,
            error: r#"'affine.if' op region #0 should have no arguments"#,
        }
        accept if_cover_0 {
            input: r#"func.func @affine_if() -> f32 {
  %zero = arith.constant 0.0 : f32
  %0 = affine.if affine_set<() : ()> () -> f32 {
    affine.yield %zero : f32
  } else {
    affine.yield %zero : f32
  }
  return %0 : f32
}
"#,
            custom: r#"#set = affine_set<() : (0 == 0)>
module {
  func.func @affine_if() -> f32 {
    %cst = arith.constant 0.000000e+00 : f32
    %0 = affine.if #set() -> f32 {
      affine.yield %cst : f32
    } else {
      affine.yield %cst : f32
    }
    return %0 : f32
  }
}

"#,
            generic: r#"#set = affine_set<() : (0 == 0)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "affine_if"}> ({
    %0 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
    %1 = "affine.if"() <{condition = #set}> ({
      "affine.yield"(%0) : (f32) -> ()
    }, {
      "affine.yield"(%0) : (f32) -> ()
    }) : () -> f32
    "func.return"(%1) : (f32) -> ()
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

    /// `AffineIfOp::getSuccessorRegions`: in, the `then` region and the `else` one (out when
    /// it is empty); from either, out
    fn get_successor_regions<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, point: crate::Point) -> Vec<crate::Succ> {
        use crate::{Point, Succ};
        match point {
            Point::Parent => alloc::vec![Succ::Region(0), if ssa.blocks(ssa.region(op, 1)).is_empty() { Succ::Parent } else { Succ::Region(1) }],
            Point::Terminator(_) => alloc::vec![Succ::Parent],
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        match successor {
            crate::Succ::Region(_) => Vec::new(),
            crate::Succ::Parent => ssa.results(op).to_vec(),
        }
    }
}
