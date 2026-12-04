#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.predicate_region`: Groups operations at intermediate loop-nest points
///
/// Groups statements within an `acc.compute_region` that sit at an
/// intermediate point in a loop nest (outside a partitioned loop body,
/// between or around nested loops). This grouping marks code whose execution
/// scope differs from that of surrounding partitioned loops, so predication
/// and synchronization can be applied correctly during lowering. Corresponds
/// to OpenACC single or redundant execution at nest transitions.
///
/// Example:
/// ```mlir
/// // !$acc parallel num_gangs(NG) vector_length(VL)
/// // !$acc loop gang
/// //   !$acc atomic update
/// //   !$acc loop vector
/// //     !$acc atomic update
/// %w_gang = acc.par_width %cNG {par_dim = #acc.par_dim<block_x>}
/// %w_vector = acc.par_width %cVL {par_dim = #acc.par_dim<thread_x>}
/// acc.compute_region launch(%ng = %w_gang, %vl = %w_vector)
///     ins(%arg_c1 = %c1, %arg_c2 = %c2) : (memref<i32>, memref<i32>) {
///   scf.parallel (%i) = (%c1) to (%cN) step (%c1) {
///     acc.predicate_region {
///       acc.atomic.update %arg_c1 : memref<i32> {
///       ^bb0(%old: i32):
///         %one = arith.constant 1 : i32
///         %sum = arith.addi %old, %one : i32
///         acc.yield %sum : i32
///       }
///     }
///     scf.parallel (%j) = (%c1) to (%cN) step (%c1) {
///       acc.atomic.update %arg_c2 : memref<i32> {
///       ^bb0(%old: i32):
///         %one = arith.constant 1 : i32
///         %sum = arith.addi %old, %one : i32
///         acc.yield %sum : i32
///       }
///       scf.reduce
///     } {acc.par_dims = #acc<par_dims[thread_x]>}
///     scf.reduce
///   } {acc.par_dims = #acc<par_dims[block_x]>}
///   acc.yield
/// } {origin = "acc.parallel"}
/// ```
#[mlir::op(
    "acc.predicate_region",
    format = "$region attr-dict",
    traits(
        HasRecursiveMemoryEffects,
        NoTerminator
    ),
    verifier
)]
pub struct PredicateRegionOp<'a> {
    pub region: RegionId,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for PredicateRegionOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first()) {
                match ir.blocks(*r).first() {
                    None => return Err("region needs to have at least one block".into()),
                    Some(b) if !ir.args(*b).is_empty() => return Err("region cannot have any arguments".into()),
                    _ => {}
                }
            }
            if !v.parents().iter().any(|p| v.ssa().name(*p) == "acc.compute_region") {
                return Err("must be nested within an acc.compute_region operation".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify predicate_region_reject_verify_0 {
            input: r#"func.func @predicate_region_outside_compute_region() {
  acc.predicate_region {
    %c0 = arith.constant 0 : i32
  }
  return
}
"#,
            error: r#"'acc.predicate_region' op must be nested within an acc.compute_region operation"#,
        }
        reject_verify predicate_region_reject_verify_1 {
            input: r#"func.func @predicate_region_empty() {
  acc.compute_region {
    acc.predicate_region {
    }
    acc.yield
  } {origin = "acc.parallel"}
  return
}
"#,
            error: r#"'acc.predicate_region' op region needs to have at least one block"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for PredicateRegionOp<'a> {}
