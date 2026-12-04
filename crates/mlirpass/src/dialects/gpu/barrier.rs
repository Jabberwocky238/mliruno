//! `gpu.barrier`: its canonicalization pattern (upstream `EraseRedundantBarrier`): two barriers in
//! a row of the same scope are one, fencing the union of their address spaces

use mlircontext::{Attribute, Contains, OpId};
use mlirformat::gpu::BarrierOp;

use super::_canonicalize::{spaces, GpuRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `EraseRedundantBarrier`
pub struct EraseRedundantBarrier;

impl<'a, O: GpuRegistry<'a>> Pattern<'a, O> for EraseRedundantBarrier {
    const NAME: &'static str = "EraseRedundantBarrier";

    fn matches(op: &O) -> bool {
        Contains::<BarrierOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(next) = b.next_op(op) else { return false };
        let (Some(this), Some(other)) = (b.get::<BarrierOp<'a>>(op), b.get::<BarrierOp<'a>>(next)) else { return false };
        if this.scope != other.scope || BarrierOp::named_barrier(b, op) != BarrierOp::named_barrier(b, next) {
            return false;
        }
        if let Some(mut mine) = spaces(&this.address_spaces) {
            let merged = match spaces(&other.address_spaces) {
                None => Some(None),
                Some(theirs) if theirs != mine => {
                    for a in theirs {
                        if !mine.contains(&a) {
                            mine.push(a);
                        }
                    }
                    Some(Some(Attribute::Array(mine)))
                }
                Some(_) => None,
            };
            if let Some(spaces) = merged {
                rw.update::<BarrierOp<'a>>(op, |bar| bar.address_spaces = spaces);
            }
        }
        rw.erase_op(next);
        true
    }
}

impl<'a, O: GpuRegistry<'a>> Canonicalize<'a, O> for BarrierOp<'a> {
    type Patterns = (EraseRedundantBarrier, ());
}
