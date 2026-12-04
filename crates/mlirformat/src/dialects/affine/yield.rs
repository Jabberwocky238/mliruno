#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.yield`: Yield values to parent operation
///
/// The `affine.yield` yields zero or more SSA values from an affine op region and
/// terminates the region. The semantics of how the values yielded are used
/// is defined by the parent operation.
/// If `affine.yield` has any operands, the operands must match the parent
/// operation's results.
/// If the parent operation defines no values, then the `affine.yield` may be
/// left out in the custom syntax and the builders will insert one implicitly.
/// Otherwise, it has to be present in the syntax to indicate which values are
/// yielded.
#[mlir::op(
    "affine.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        MemRefsNormalizable,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token)),
    verifier
)]
pub struct AffineYieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for AffineYieldOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len();
            let Some(p) = v.parents().last().filter(|p| matches!(&*p.name, "affine.for" | "affine.if" | "affine.parallel")) else { return Ok(()) };
            if p.ty.results.len() == p.results.len() && typed {
                if p.results.len() != v.ssa().operands(op).len() {
                    return Err("parent of yield must have same number of results as the yield operands".into());
                }
                if p.ty.results.iter().zip(&__inputs).any(|(a, b)| a != b) {
                    return Err("types mismatch between yield op and its parent".into());
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @affine_constant_loops() {
  affine.for %i = 0 to 10 {
    affine.yield
  }
  affine.for %i = 0 to 10 step 2 {
    affine.yield
  }
  affine.for %i = 10 to 0 {
    affine.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @affine_constant_loops() {
    affine.for %arg0 = 0 to 10 {
    }
    affine.for %arg0 = 0 to 10 step 2 {
    }
    affine.for %arg0 = 10 to 0 {
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "affine_constant_loops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg2: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 2 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg1: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map}> ({
    ^bb0(%arg0: index):
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @affine_symbolic_loops(%N : index) {
  affine.for %i = 0 to %N {
    affine.yield
  }

  affine.for %i = max affine_map<(d0) -> (d0)>(%N) to min affine_map<(d0) -> (d0 + 4)>(%N) {
    affine.yield
  }

  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<(d0) -> (d0 + 4)>
module {
  func.func @affine_symbolic_loops(%arg0: index) {
    affine.for %arg1 = 0 to %arg0 {
    }
    affine.for %arg1 = #map(%arg0) to #map1(%arg0) {
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<()[s0] -> (s0)>
#map2 = affine_map<(d0) -> (d0)>
#map3 = affine_map<(d0) -> (d0 + 4)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "affine_symbolic_loops"}> ({
  ^bb0(%arg0: index):
    "affine.for"(%arg0) <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 1, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg2: index):
      "affine.yield"() : () -> ()
    }) : (index) -> ()
    "affine.for"(%arg0, %arg0) <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 1, 1, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg1: index):
      "affine.yield"() : () -> ()
    }) : (index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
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
        reject_verify yield_reject_verify_3 {
            input: r#"func.func @affine_parallel(%arg0 : index, %arg1 : index, %arg2 : index) {
  %0 = memref.alloc() : memref<100x100xi32>
  %1 = affine.parallel (%i, %j) = (0, 0) to (100, 100) step (10, 10) reduce ("minimumf") -> (f32) {
    %2 = affine.load %0[%i, %j] : memref<100x100xi32>
    affine.yield %2 : i32
  }
  return
}
"#,
            error: r#"'affine.yield' op types mismatch between yield op and its parent"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for AffineYieldOp<'a> {}
