#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `scf.forall.in_parallel`: terminates a `forall` block
///
/// The `scf.forall.in_parallel` is a designated terminator for
/// the `scf.forall` operation.
///
/// It has a single region with a single block that contains a flat list of ops.
/// Each such op participates in the aggregate formation of a single result of
/// the enclosing `scf.forall`.
/// The result number corresponds to the position of the op in the terminator.
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "scf.forall.in_parallel",
    custom,
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasOnlyGraphRegion,
        HasParent = [ForallOp],
        IsTerminator,
        NoTerminator,
        ReturnLike,
        SingleBlock
    ),
    effects()
)]
pub struct InParallelOp<'a> {
    pub region: RegionId,
}

/// `scf.forall.in_parallel { .. }`
impl<'a> Parse<'a> for InParallelOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let region = p.region()?;
        p.ensure_block(region);
        let dict = p.opt_dict()?;
        let mut op = InParallelOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let state = InParallelOp::state(InParallelOpParts { region, __lifetime: core::marker::PhantomData }.typed(p), attrs, loc);
        Ok((op, state))
    }
}

impl<'a> crate::Print<'a> for InParallelOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = InParallelOp::parts(p.ssa(), op);
        if p.entry_has_args(parts.region) {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &[]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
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
        accept forall_in_parallel_accept_0 {
            input: r#"func.func @scf_for_all_step_size_0()  {
  %x = arith.constant 0 : index
  scf.forall (%i, %j) = (0, 4) to (1, 5) step (%x, 8) {
    vector.print %i : index
    scf.forall.in_parallel {}
  }
  return
}
"#,
            custom: r#"module {
  func.func @scf_for_all_step_size_0() {
    %c0 = arith.constant 0 : index
    scf.forall (%arg0, %arg1) = (0, 4) to (1, 5) step (%c0, 8) {
      vector.print %arg0 : index
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "scf_for_all_step_size_0"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    "scf.forall"(%0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>, staticLowerBound = array<i64: 0, 4>, staticStep = array<i64: -9223372036854775808, 8>, staticUpperBound = array<i64: 1, 5>}> ({
    ^bb0(%arg0: index, %arg1: index):
      "vector.print"(%arg0) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_in_parallel_accept_1 {
            input: r#"func.func @mapping_attr() -> () {

  %num_threads = arith.constant 100 : index

  scf.forall (%thread_idx) in (%num_threads) {
    scf.forall.in_parallel {
    }
  } {mapping = [#gpu.thread<x>]}
  return

}
"#,
            custom: r#"module {
  func.func @mapping_attr() {
    %c100 = arith.constant 100 : index
    scf.forall (%arg0) in (%c100) {
    } {mapping = [#gpu.thread<x>]}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "mapping_attr"}> ({
    %0 = "arith.constant"() <{value = 100 : index}> : () -> index
    "scf.forall"(%0) <{mapping = [#gpu.thread<x>], operandSegmentSizes = array<i32: 0, 1, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: -9223372036854775808>}> ({
    ^bb0(%arg0: index):
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept forall_in_parallel_accept_2 {
            input: r#"func.func @forall_static_bounds_affine_min_simplify(%A : memref<128xi32>) {
  scf.forall (%i) = (0) to (2) step (1) {
    %tile = affine.min affine_map<(d0) -> (d0 * -64 + 128, 64)>(%i)
    %cast = arith.index_cast %tile : index to i32
    %c0 = arith.constant 0 : index
    memref.store %cast, %A[%c0] : memref<128xi32>
    scf.forall.in_parallel {}
  }
  return
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0 * -64 + 128, 64)>
module {
  func.func @forall_static_bounds_affine_min_simplify(%arg0: memref<128xi32>) {
    scf.forall (%arg1) in (2) {
      %0 = affine.min #map(%arg1)
      %1 = arith.index_cast %0 : index to i32
      %c0 = arith.constant 0 : index
      memref.store %1, %arg0[%c0] : memref<128xi32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0 * -64 + 128, 64)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<128xi32>) -> (), sym_name = "forall_static_bounds_affine_min_simplify"}> ({
  ^bb0(%arg0: memref<128xi32>):
    "scf.forall"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0>, staticLowerBound = array<i64: 0>, staticStep = array<i64: 1>, staticUpperBound = array<i64: 2>}> ({
    ^bb0(%arg1: index):
      %0 = "affine.min"(%arg1) <{map = #map}> : (index) -> index
      %1 = "arith.index_cast"(%0) : (index) -> i32
      %2 = "arith.constant"() <{value = 0 : index}> : () -> index
      "memref.store"(%1, %arg0, %2) : (i32, memref<128xi32>, index) -> ()
      "scf.forall.in_parallel"() ({
      ^bb0:
      }) : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
