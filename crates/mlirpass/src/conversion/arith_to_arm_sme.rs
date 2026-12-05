//! `convert-arith-to-arm-sme` (upstream `ArithToArmSME.cpp`): an `arith.constant` splat of an SME
//! tile type made `arm_sme.zero` (zero), or a loop inserting the 1-d splat into each tile slice

use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Const, Contains, Error, OpId, Scalar, SSA};
use mlirformat::{arith, arm_sme};
use moremath::Executor;

use super::_arm_sme::{is_tile, loop_over_tile_slices, slice_type, TileLoopRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the pass looks at or makes
pub(super) trait ArithToSmeRegistry<'a>: TileLoopRegistry<'a> + Rewrites<'a> + Contains<arm_sme::ZeroOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> {}

impl<'a, O> ArithToSmeRegistry<'a> for O where O: TileLoopRegistry<'a> + Rewrites<'a> + Contains<arm_sme::ZeroOp<'a>> + Contains<arm_sme::GetTileOp<'a>> + Contains<arm_sme::InsertTileSliceOp<'a>> {}

fn is_zero(s: Scalar) -> bool {
    s.int().is_some_and(|i| i.is_zero()) || s.float().is_some_and(|f| f.is_zero())
}

/// upstream's `ConstantOpToArmSMELowering`
pub struct ConstantToArmSme;

impl<'a, O: ArithToSmeRegistry<'a>> Pattern<'a, O> for ConstantToArmSme {
    const NAME: &'static str = "ConstantOpToArmSMELowering";

    fn matches(op: &O) -> bool {
        Contains::<arith::Constant<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tile_ty = rw.ssa().value_type(rw.ssa().results(op)[0]).clone();
        if !is_tile(&tile_ty) {
            return false;
        }
        let Some(c) = rw.ssa().get::<arith::Constant<'a>>(op) else { return false };
        let Ok(dense) = Const::try_from(&c.value) else { return false };
        let Some(splat) = dense.splat_value() else { return false };
        rw.set_before(op);
        if is_zero(splat) {
            let z = rw.put(arm_sme::ZeroOp::default(), arm_sme::ZeroOp::state(arm_sme::ZeroOpParts { res: tile_ty }, Vec::new(), None));
            rw.replace_op(op, &[z]);
            return true;
        }
        let slice_ty = slice_type(&tile_ty);
        let value = Const::splat(splat, slice_ty.clone()).into();
        let c1 = rw.put(arith::Constant { value }, arith::Constant::state(arith::ConstantParts { result: slice_ty.clone() }, Vec::new(), None));
        let init = rw.put(arm_sme::GetTileOp::default(), arm_sme::GetTileOp::state(arm_sme::GetTileOpParts { tile: tile_ty.clone() }, Vec::new(), None));
        let for_op = loop_over_tile_slices(rw, op, init, |rw, i, cur| {
            let parts = arm_sme::InsertTileSliceOpParts { vector: c1, tile: cur, tile_slice_index: i, vector_ty: slice_ty.clone(), tile_slice_index_ty: mlircontext::Type::Index, result: tile_ty.clone() };
            rw.put(arm_sme::InsertTileSliceOp::default(), arm_sme::InsertTileSliceOp::state(parts, Vec::new(), None))
        });
        let r = rw.ssa().results(for_op)[0];
        rw.replace_op(op, &[r]);
        true
    }
}

/// `convert-arith-to-arm-sme`
pub struct ConvertArithToArmSme;

impl<'a, O: ArithToSmeRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertArithToArmSme {
    const NAME: &'static str = "convert-arith-to-arm-sme";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (ConstantToArmSme, ())> = Selection::all();
        apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default()).map_err(|_| Error(String::from("convert-arith-to-arm-sme did not converge")))?;
        Ok(())
    }
}
