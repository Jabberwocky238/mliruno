//! `amdgpu.memory_counter_wait`: its canonicalization pattern (upstream
//! `FuseMemoryCounterWaitOp`): two waits in a row are one, each counter the least of the two

use mlircontext::{Attribute, Contains, OpId};
use mlirformat::amdgpu::MemoryCounterWaitOp;

use super::_canonicalize::{attr_int, AmdgpuRegistry};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `FuseMemoryCounterWait`
pub struct FuseMemoryCounterWait;

impl<'a, O: AmdgpuRegistry<'a> + Contains<MemoryCounterWaitOp<'a>>> Pattern<'a, O> for FuseMemoryCounterWait {
    const NAME: &'static str = "FuseMemoryCounterWait";

    fn matches(op: &O) -> bool {
        Contains::<MemoryCounterWaitOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(next) = b.next_op(op) else { return false };
        let (Some(w), Some(n)) = (b.get::<MemoryCounterWaitOp<'a>>(op), b.get::<MemoryCounterWaitOp<'a>>(next)) else { return false };
        let min = |l: &Option<Attribute<'_>>, r: &Option<Attribute<'_>>| match (attr_int(l), attr_int(r)) {
            (Some(l), Some(r)) => Some(l.min(r)),
            (l, r) => l.or(r),
        };
        let merged = [min(&w.load, &n.load), min(&w.store, &n.store), min(&w.ds, &n.ds), min(&w.exp, &n.exp), min(&w.tensor, &n.tensor)];
        rw.update::<MemoryCounterWaitOp<'a>>(op, |w| {
            for (field, v) in [&mut w.load, &mut w.store, &mut w.ds, &mut w.exp, &mut w.tensor].into_iter().zip(merged) {
                if let Some(v) = v {
                    *field = Some(Attribute::i32(v));
                }
            }
        });
        rw.erase_op(next);
        true
    }
}

impl<'a, O: AmdgpuRegistry<'a> + Contains<MemoryCounterWaitOp<'a>>> Canonicalize<'a, O> for MemoryCounterWaitOp<'a> {
    type Patterns = (FuseMemoryCounterWait, ());
}
