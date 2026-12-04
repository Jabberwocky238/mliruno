use mlirformat::interfaces::mem_op_interfaces::MemorySpaceCastConsumerOpInterface;
use mlirformat::Error;

use crate::{Body, BodyCx, GreedyConfig, OpId, Pattern, PatternSet, Rewriter, Run};

/// BubbleDownMemorySpaceCasts (BubbleDownMemorySpaceCasts.cpp): the memory space casts the ops
/// consuming them can see through bubbled down past them, greedily
#[crate::pass("bubble-down-memory-space-casts")]
pub struct BubbleDownMemorySpaceCasts;

impl Run for BubbleDownMemorySpaceCasts {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let mut set = PatternSet::default();
        set.add(BubbleDownCasts);
        for r in body[op].regions() {
            body.apply_greedily(r, &set, &GreedyConfig::default());
        }
        Ok(())
    }
}

/// `BubbleDownCastsPattern`: of any op consuming memory space casts, what its
/// `bubbleDownCasts` makes of it (in place, or its replacements)
pub struct BubbleDownCasts;

impl Pattern for BubbleDownCasts {
    fn name(&self) -> &str {
        "BubbleDownCastsPattern"
    }

    fn root(&self) -> Option<core::any::TypeId> {
        None
    }

    fn rewrite(&self, rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
        let made = rw.with_iface::<dyn MemorySpaceCastConsumerOpInterface<'static, BodyCx>, _>(op, |i, rw| i.bubble_down_casts(rw, op));
        match made {
            Some(Ok(Some(values))) => {
                rw.replace_op(op, &values);
                true
            }
            Some(Ok(None)) => true,
            _ => false,
        }
    }
}
