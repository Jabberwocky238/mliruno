//! `linalg.broadcast`: its canonicalization patterns (upstream `LinalgOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId};
use mlirformat::linalg;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: LinalgRegistry<'a>> Canonicalize<'a, O> for linalg::Broadcast<'a> {
    type Patterns = (EraseIdentityBroadcastOp, (FoldBroadcasts, (FoldBroadcastSplatConstant, ())));
}

/// `EraseIdentityBroadcastOp` (upstream's canonicalization pattern of the name)
/// (`EraseIdentityLinalgOp` of a broadcast)
pub struct EraseIdentityBroadcastOp;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for EraseIdentityBroadcastOp {
    const NAME: &'static str = "EraseIdentityBroadcastOp";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Broadcast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        erase_identity(rw, op)
    }
}

/// `FoldBroadcasts` (upstream's canonicalization pattern of the name)
pub struct FoldBroadcasts;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldBroadcasts {
    const NAME: &'static str = "FoldBroadcasts";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Broadcast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let (input, init) = (b.operand(op, 0), b.operand(op, 1));
        let Some(d) = def_of::<O, linalg::Broadcast<'a>>(b, input) else { return false };
        let dims = dense_i64(b, op, "dimensions");
        let rank = Lg::dims(b.value_type(init)).map_or(0, |d| d.len()) as i64;
        let map: Vec<i64> = (0..rank).filter(|x| !dims.contains(x)).collect();
        let mut folded = dims.clone();
        folded.extend(dense_i64(b, d, "dimensions").into_iter().map(|x| map[x as usize]));
        folded.sort_unstable();
        let src = b.operand(d, 0);
        rw.set_before(op);
        let r = broadcast(rw, src, init, &folded);
        rw.replace_op(op, &r);
        true
    }
}

/// `FoldBroadcastSplatConstant` (upstream's canonicalization pattern of the name)
pub struct FoldBroadcastSplatConstant;

impl<'a, O: LinalgRegistry<'a>> Pattern<'a, O> for FoldBroadcastSplatConstant {
    const NAME: &'static str = "FoldBroadcastSplatConstant";

    fn matches(op: &O) -> bool {
        Contains::<linalg::Broadcast<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        splat_through(rw, op, true)
    }
}
