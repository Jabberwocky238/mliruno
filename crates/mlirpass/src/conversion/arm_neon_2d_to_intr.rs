//! `arm-neon-2d-to-intr` (upstream `ArmNeon2dToIntr.cpp`): `arm_neon.2d.sdot` made
//! `arm_neon.intr.sdot` of its operands `b` and `c` shape-cast to 1-d vectors

use alloc::vec::Vec;
use mlircontext::{Contains, Error, OpId, Type, ValueId, SSA};
use mlirformat::{arm_neon, vector};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Selection};

/// upstream's `Sdot2dOp::kReductionSize`
const REDUCTION_SIZE: i64 = 4;

/// The ops the pass looks at or makes
pub(super) trait Neon2dRegistry<'a>: crate::rewrite::Rewrites<'a> + Contains<arm_neon::Sdot2dOp<'a>> + Contains<arm_neon::SdotOp<'a>> + Contains<vector::ShapeCastOp<'a>> {}

impl<'a, O> Neon2dRegistry<'a> for O where O: crate::rewrite::Rewrites<'a> + Contains<arm_neon::Sdot2dOp<'a>> + Contains<arm_neon::SdotOp<'a>> + Contains<vector::ShapeCastOp<'a>> {}

/// upstream's `Sdot2dLoweringPattern`
pub struct Sdot2dLowering;

impl<'a, O: Neon2dRegistry<'a>> Pattern<'a, O> for Sdot2dLowering {
    const NAME: &'static str = "Sdot2dLoweringPattern";

    fn matches(op: &O) -> bool {
        Contains::<arm_neon::Sdot2dOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (a, b, c) = (rw.ssa().operand(op, 0), rw.ssa().operand(op, 1), rw.ssa().operand(op, 2));
        let b_ty = rw.ssa().value_type(b).clone();
        let res = rw.ssa().value_type(rw.ssa().results(op)[0]).clone();
        let Type::Shaped(s) = &b_ty else { return false };
        let Some(&rows) = s.dims().as_ref().and_then(|d| d.first()) else { return false };
        let flat = Type::vector(&[rows * REDUCTION_SIZE], &[false], (*s.elem).clone());
        rw.set_before(op);
        let cast = |rw: &mut Rewriter<'_, 'a, O>, v: ValueId| rw.put(vector::ShapeCastOp::default(), vector::ShapeCastOp::state(vector::ShapeCastOpParts { source: v, source_ty: b_ty.clone(), result: flat.clone() }, Vec::new(), None));
        let (b1, c1) = (cast(rw, b), cast(rw, c));
        let parts = arm_neon::SdotOpParts { a, b: b1, c: c1, b_ty: flat.clone(), res };
        let r = rw.put(arm_neon::SdotOp::default(), arm_neon::SdotOp::state(parts, Vec::new(), None));
        rw.replace_op(op, &[r]);
        true
    }
}

/// `arm-neon-2d-to-intr`
pub struct ConvertArmNeon2dToIntr;

impl<'a, O: Neon2dRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArmNeon2dToIntr {
    const NAME: &'static str = "arm-neon-2d-to-intr";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (Sdot2dLowering, ())> = Selection::all();
        apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default()).map_err(|_| Error(alloc::string::String::from("arm-neon-2d-to-intr did not converge")))?;
        Ok(())
    }
}
