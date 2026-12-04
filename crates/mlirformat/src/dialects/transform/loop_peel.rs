#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.loop.peel`: Peels the first or last iteration of the loop
///
/// Rewrite the given loop with a main loop and a partial (first or last) loop.
/// When the `peelFront` option is set to true, the first iteration is peeled off.
/// Otherwise, updates the given loop so that its step evenly divides its range and puts
/// the remaining iteration into a separate loop or a conditional.
///
/// In the absence of sufficient static information, this op may peel a loop,
/// even if the step always divides the range evenly at runtime.
///
/// #### Return modes
///
/// This operation ignores non-scf::ForOp ops and drops them in the return.
/// The op returns two loops, the peeled loop which has trip count divisible
/// by the step, and the remainder loop.
///
/// When `peelFront` is true, the first result (remainder loop) executes all
/// but the first iteration of the target loop. The second result (peeled
/// loop) corresponds to the first iteration of the loop which can be
/// canonicalized away in the following optimizations.
///
/// When `peelFront` is false, the first result (peeled loop) is the portion
/// of the target loop with the highest upper bound that is divisible by the
/// step. The second result (remainder loop) contains the remaining iterations.
///
/// Note that even though the Payload IR modification may be performed
/// in-place, this operation consumes the operand handle and produces a new one.
///
/// #### Return Modes
///
/// Produces a definite failure if peeling fails.
#[mlir::op("transform.loop.peel", format = "$target attr-dict `:` functional-type($target, $peeled_loop $remainder_loop)", results(peeled_loop, remainder_loop))]
pub struct LoopPeelOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[attr(default = "false")]
    pub peel_front: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub fail_if_already_divisible: Option<Attribute<'a>>,
    #[dtype(strip = "transform.op")]
    pub target_ty: Type<'a>,
    pub peeled_loop: Type<'a>,
    pub remainder_loop: Type<'a>,
}
