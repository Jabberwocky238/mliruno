#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Rewrite the targeted ops such that their index-typed operands no longer
/// depend on any loop induction variable of the `num_loop` enclosing `scf.for`
/// loops. I.e., compute an upper bound that is independent of any such loop IV
/// for every tensor dimension. The transformed op could then be hoisted from
/// the `num_loop` enclosing loops. To preserve the original semantics, place a
/// `memref.subview` inside the loop.
///
/// Currently supported operations are:
/// - memref.alloca: Replaced with a new memref.alloca with upper bound sizes,
///   followed by a memref.subview.
///
/// #### Return modes
///
/// This operation fails if at least one induction variable could not be
/// eliminated. In case the targeted op is already independent of induction
/// variables, this transform succeeds and returns the unmodified target op.
///
/// Otherwise, the returned handle points to a subset of the produced ops:
/// - memref.alloca: The returned handle points to the memref.subview op.
///
/// This transform op consumes the target handle and produces a result handle.
#[mlir::op(
    "transform.memref.make_loop_independent",
    format = "$target attr-dict `:` functional-type($target, $transformed)",
    results(transformed)
)]
pub struct MemRefMakeLoopIndependentOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(int = "i64")]
    pub num_loops: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub transformed: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept memref_make_loop_independent_accept_0 {
            input: r#"func.func @make_alloca_loop_independent_static(%step: index) {
  %cst = arith.constant 5.5 : f32
  %c0 = arith.constant 0 : index
  %ub = arith.constant 128 : index
  scf.for %i = %c0 to %ub step %step {
    %sz = affine.apply affine_map<(d0)[s0] -> (-d0 + s0)>(%i)[%ub]

    %alloc = memref.alloca(%sz) : memref<?xf32>

    memref.store %cst, %alloc[%c0] : memref<?xf32>

    %dim = memref.dim %alloc, %c0 : memref<?xf32>
    vector.print %dim : index
  }
  return
}
module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg1: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["memref.alloca"]} in %arg1 : (!transform.any_op) -> !transform.any_op
    %1 = transform.memref.make_loop_independent %0 {num_loops = 1} : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0)[s0] -> (-d0 + s0)>
module {
  func.func @make_alloca_loop_independent_static(%arg0: index) {
    %cst = arith.constant 5.500000e+00 : f32
    %c0 = arith.constant 0 : index
    %c128 = arith.constant 128 : index
    scf.for %arg1 = %c0 to %c128 step %arg0 {
      %0 = affine.apply #map(%arg1)[%c128]
      %alloca = memref.alloca(%0) : memref<?xf32>
      memref.store %cst, %alloca[%c0] : memref<?xf32>
      %dim = memref.dim %alloca, %c0 : memref<?xf32>
      vector.print %dim : index
    }
    return
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match ops{["memref.alloca"]} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.memref.make_loop_independent %0 {num_loops = 1 : i64} : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0)[s0] -> (-d0 + s0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "make_alloca_loop_independent_static"}> ({
  ^bb0(%arg1: index):
    %2 = "arith.constant"() <{value = 5.500000e+00 : f32}> : () -> f32
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 128 : index}> : () -> index
    "scf.for"(%3, %4, %arg1) ({
    ^bb0(%arg2: index):
      %5 = "affine.apply"(%arg2, %4) <{map = #map}> : (index, index) -> index
      %6 = "memref.alloca"(%5) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xf32>
      "memref.store"(%2, %6, %3) : (f32, memref<?xf32>, index) -> ()
      %7 = "memref.dim"(%6, %3) : (memref<?xf32>, index) -> index
      "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{ops = ["memref.alloca"]}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.memref.make_loop_independent"(%0) <{num_loops = 1 : i64}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
    }
}
