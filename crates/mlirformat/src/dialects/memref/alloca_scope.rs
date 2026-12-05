#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use mlircontext::{OpId, SSA};

// ---- from memref_ops.rs ----

/// `memref.alloca_scope -> (types) { .. } {attrs}` (MemRefOps.cpp): the terminator left out
/// where nothing is returned
#[mlir::op(
    "memref.alloca_scope",
    custom,
    results(results),
    traits(
        AutomaticAllocationScope,
        HasRecursiveMemoryEffects,
        NoRegionArguments,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::memref::AllocaScopeReturnOp
    ),
    types("results" = Tp::Not(&Tp::Token))
)]
pub struct AllocaScopeOp<'a> {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::Print<'a> for AllocaScopeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AllocaScopeOp::parts(p.ssa(), op);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        if !parts.results.is_empty() {
            write!(p, " -> ({})", Sep(&parts.results, ", "))?;
        }
        p.write_char(' ')?;
        if parts.results.is_empty() {
            p.region_body(parts.body_region, "memref.alloca_scope.return")?;
        } else {
            p.region(parts.body_region, false)?;
        }
        p.attr_dict("", &p.attributes(op), &[])?;
        p.loc(&None)
    }
}

impl<'a> Parse<'a> for AllocaScopeOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let results = if p.eat("->") { p.results_ty()? } else { Vec::new() };
        let body_region = p.region()?;
        p.close_region(body_region, "memref.alloca_scope.return")?;
        let (__body_region, __results, __attrs, __loc,) = (body_region, results, p.opt_dict()?, p.opt_loc()?,);
        let op = AllocaScopeOp { ..Default::default() };
        let state = AllocaScopeOp::state(AllocaScopeOpParts { body_region: __body_region, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloca_scope_accept_0 {
            input: r#"llvm.func @generic_atomic_rmw_in_alloca_scope() {
  %c1 = arith.constant 1 : index
  %alloc = memref.alloc() : memref<2x3xi32>
  memref.alloca_scope  {
    %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
    ^bb0(%arg0: i32):
      memref.atomic_yield %arg0 : i32
    }
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @generic_atomic_rmw_in_alloca_scope() {
    %c1 = arith.constant 1 : index
    %alloc = memref.alloc() : memref<2x3xi32>
    memref.alloca_scope  {
      %0 = memref.generic_atomic_rmw %alloc[%c1, %c1] : memref<2x3xi32> {
      ^bb0(%arg0: i32):
        memref.atomic_yield %arg0 : i32
      }
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "generic_atomic_rmw_in_alloca_scope", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<2x3xi32>
    "memref.alloca_scope"() ({
      %2 = "memref.generic_atomic_rmw"(%1, %0, %0) ({
      ^bb0(%arg0: i32):
        "memref.atomic_yield"(%arg0) : (i32) -> ()
      }) : (memref<2x3xi32>, index, index) -> i32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_scope_accept_1 {
            input: r#"module {
  func.func @test_zero_operands(%I: memref<10xindex>, %I2: memref<10xf32>) {
    %v0 = arith.constant 0 : index
    %result = memref.alloca_scope -> index {
      %c = arith.addi %v0, %v0 : index
      memref.store %c, %I[%v0] : memref<10xindex>
      memref.alloca_scope.return %c: index
    }
    func.return
  }
}
"#,
            custom: r#"module {
  func.func @test_zero_operands(%arg0: memref<10xindex>, %arg1: memref<10xf32>) {
    %c0 = arith.constant 0 : index
    %0 = memref.alloca_scope  -> (index) {
      %1 = arith.addi %c0, %c0 : index
      memref.store %1, %arg0[%c0] : memref<10xindex>
      memref.alloca_scope.return %1 : index
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<10xindex>, memref<10xf32>) -> (), sym_name = "test_zero_operands"}> ({
  ^bb0(%arg0: memref<10xindex>, %arg1: memref<10xf32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloca_scope"() ({
      %2 = "arith.addi"(%0, %0) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "memref.store"(%2, %arg0, %0) : (index, memref<10xindex>, index) -> ()
      "memref.alloca_scope.return"(%2) : (index) -> ()
    }) : () -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloca_scope_accept_2 {
            input: r#"func.func @empty() {
  memref.alloca_scope {
    memref.alloca_scope.return
  }
  return
}

func.func @returns_nothing(%b: f32) {
  %a = arith.constant 10.0 : f32
  memref.alloca_scope {
    %c = arith.addf %a, %b : f32
    memref.alloca_scope.return
  }
  return
}

func.func @returns_one_value(%b: f32) -> f32 {
  %a = arith.constant 10.0 : f32
  %result = memref.alloca_scope -> f32 {
    %c = arith.addf %a, %b : f32
    memref.alloca_scope.return %c: f32
  }
  return %result : f32
}

func.func @returns_multiple_values(%b: f32) -> f32 {
  %a = arith.constant 10.0 : f32
  %result1, %result2 = memref.alloca_scope -> (f32, f32) {
    %c = arith.addf %a, %b : f32
    %d = arith.subf %a, %b : f32
    memref.alloca_scope.return %c, %d: f32, f32
  }
  %result = arith.addf %result1, %result2 : f32
  return %result : f32
}
"#,
            custom: r#"module {
  func.func @empty() {
    memref.alloca_scope  {
    }
    return
  }
  func.func @returns_nothing(%arg0: f32) {
    %cst = arith.constant 1.000000e+01 : f32
    memref.alloca_scope  {
      %0 = arith.addf %cst, %arg0 : f32
    }
    return
  }
  func.func @returns_one_value(%arg0: f32) -> f32 {
    %cst = arith.constant 1.000000e+01 : f32
    %0 = memref.alloca_scope  -> (f32) {
      %1 = arith.addf %cst, %arg0 : f32
      memref.alloca_scope.return %1 : f32
    }
    return %0 : f32
  }
  func.func @returns_multiple_values(%arg0: f32) -> f32 {
    %cst = arith.constant 1.000000e+01 : f32
    %0:2 = memref.alloca_scope  -> (f32, f32) {
      %2 = arith.addf %cst, %arg0 : f32
      %3 = arith.subf %cst, %arg0 : f32
      memref.alloca_scope.return %2, %3 : f32, f32
    }
    %1 = arith.addf %0#0, %0#1 : f32
    return %1 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty"}> ({
    "memref.alloca_scope"() ({
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "returns_nothing"}> ({
  ^bb0(%arg2: f32):
    %8 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    "memref.alloca_scope"() ({
      %9 = "arith.addf"(%8, %arg2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "returns_one_value"}> ({
  ^bb0(%arg1: f32):
    %5 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    %6 = "memref.alloca_scope"() ({
      %7 = "arith.addf"(%5, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"(%7) : (f32) -> ()
    }) : () -> f32
    "func.return"(%6) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> f32, sym_name = "returns_multiple_values"}> ({
  ^bb0(%arg0: f32):
    %0 = "arith.constant"() <{value = 1.000000e+01 : f32}> : () -> f32
    %1:2 = "memref.alloca_scope"() ({
      %3 = "arith.addf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %4 = "arith.subf"(%0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "memref.alloca_scope.return"(%3, %4) : (f32, f32) -> ()
    }) : () -> (f32, f32)
    %2 = "arith.addf"(%1#0, %1#1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::RegionBranchOpInterface<'a> for AllocaScopeOp<'a> {
    fn get_entry_successor_operands<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, _: crate::Succ) -> Vec<ValueId> {
        Vec::new()
    }

    /// `AllocaScopeOp::getSuccessorRegions`: in, its region; from it, out
    fn get_successor_regions<O: crate::Registry<'a>>(&self, _: &SSA<'a, O>, _: OpId, point: crate::Point) -> Vec<crate::Succ> {
        match point {
            crate::Point::Parent => alloc::vec![crate::Succ::Region(0)],
            crate::Point::Terminator(_) => alloc::vec![crate::Succ::Parent],
        }
    }

    fn get_successor_inputs<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId, successor: crate::Succ) -> Vec<ValueId> {
        match successor {
            crate::Succ::Region(_) => Vec::new(),
            crate::Succ::Parent => ssa.results(op).to_vec(),
        }
    }
}
