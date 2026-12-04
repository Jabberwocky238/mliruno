#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `scf.reduce`: reduce operation for scf.parallel
///
/// The `scf.reduce` operation is the terminator for `scf.parallel` operations. It can model
/// an arbitrary number of reductions. It has one region per reduction. Each
/// region has one block with two arguments which have the same type as the
/// corresponding operand of `scf.reduce`. The operands of the op are the values
/// that should be reduce; one value per reduction.
///
/// The i-th reduction (i.e., the i-th region and the i-th operand) corresponds
/// the i-th initial value and the i-th result of the enclosing `scf.parallel`
/// op.
///
/// The `scf.reduce` operation contains regions whose entry blocks expect two
/// arguments of the same type as the corresponding operand. As the iteration
/// order of the enclosing parallel loop and hence reduction order is
/// unspecified, the results of the reductions may be non-deterministic unless
/// the reductions are associative and commutative.
///
/// The result of a reduction region (`scf.reduce.return` operand) must have the
/// same type as the corresponding `scf.reduce` operand and the corresponding
/// `scf.parallel` initial value.
///
/// Example:
///
/// ```mlir
/// %operand = arith.constant 1.0 : f32
/// scf.reduce(%operand : f32) {
///   ^bb0(%lhs : f32, %rhs: f32):
///     %res = arith.addf %lhs, %rhs : f32
///     scf.reduce.return %res : f32
/// }
/// ```
#[mlir::op("scf.reduce", format = "(`(` $operands^ `:` type($operands) `)`)? $reductions attr-dict", traits(HasParent = [ParallelOp], HasRecursiveMemoryEffects, IsTerminator))]
pub struct ReduceOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub reductions: Vec<RegionId>,
    pub operands_ty: Vec<Type<'a>>,
}
