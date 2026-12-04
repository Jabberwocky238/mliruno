//! `tosa.tile`: its canonicalization patterns (upstream `TosaCanonicalizations.cpp`)

use mlircontext::{Contains, OpId};
use crate::analysis::Broadcast;
use mlirformat::tosa;

use super::_canonicalize::*;
use mlircontext::SSA;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: TosaRegistry<'a>> Canonicalize<'a, O> for tosa::TileOp<'a> {
    type Patterns = (RemoveBroadcastTileFromBinaryElementwise, ());
}

impl<'a, O: TosaRegistry<'a>> Fold<'a, O> for tosa::TileOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, c: Operands<'_, 'a>) -> FoldResult<'a> {
        Tf { b: ssa, op, c }.fold(TosaFold::Tile)
    }
}

// ---- canonicalization patterns ----

/// `RemoveBroadcastTileFromBinaryElementwise` (upstream's canonicalization pattern of the name)
pub struct RemoveBroadcastTileFromBinaryElementwise;

impl<'a, O: TosaRegistry<'a>> Pattern<'a, O> for RemoveBroadcastTileFromBinaryElementwise {
    const NAME: &'static str = "RemoveBroadcastTileFromBinaryElementwise";

    fn matches(op: &O) -> bool {
        Contains::<tosa::TileOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let out = b.result(op, 0);
        if b.uses(out).len() != 1 {
            return false;
        }
        let Some(user) = b.uses(out).first().map(|u| u.op) else { return false };
        let binary = b.operands(user).to_vec().len() == 2 && b.spec(user).traits.set.tosa_elementwise_operator;
        if !binary && !b.is::<tosa::MulOp<'a>>(user) {
            return false;
        }
        let input = b.operand(op, 0);
        let (Some(id), Some(od)) = (dims_of(b, input), dims_of(b, out)) else { return false };
        let Some(multiples) = Tf::<O>::ints_of(b, b.operand(op, 1)) else { return false };
        let broadcast = multiples.iter().enumerate().all(|(i, m)| *m == 1 || (od.get(i).copied().flatten().is_some() && id.get(i) == Some(&Some(1))));
        if !broadcast {
            return false;
        }
        let (l, r) = (b.operand(user, 0), b.operand(user, 1));
        let other = if l == out { r } else { l };
        let (Some(other_dims), Some(tile_dims), Some(user_dims)) = (Tf::<O>::dims64(b.value_type(other)), Tf::<O>::dims64(b.value_type(input)), Tf::<O>::dims64(b.value_type(b.result(user, 0)))) else { return false };
        if Broadcast::shape(&other_dims, &tile_dims).is_none_or(|s| s != user_dims) {
            return false;
        }
        // the tile's input in place of the tile in the user (the tile then goes, dead)
        let at = if l == out { 0 } else { 1 };
        rw.set_operand(user, at, input);
        true
    }
}
