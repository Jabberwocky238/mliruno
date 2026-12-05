//! `bubble-down-memory-space-casts` (upstream `BubbleDownMemorySpaceCasts.cpp`): the greedy driver
//! with one pattern, an op of `MemorySpaceCastConsumerOpInterface` made to consume the sources of
//! the promotable memory space casts it uses (`bubbleDownCasts`)

use alloc::vec::Vec;
use mlircontext::{Error, OpId, SSA, ValueId};
use moremath::Executor;

use crate::interfaces::{visit_memory_space_cast_consumer_op_interface, which_memory_space_cast_consumer_op_interface, MemorySpaceCastConsumerOpInterface, MemorySpaceCastConsumerOpInterfaceDialects, MemorySpaceCastConsumerOpInterfaceRegistry, MemorySpaceCastConsumerOpInterfaceVisitor};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// `bubble-down-memory-space-casts`
pub struct BubbleDownMemorySpaceCasts;

impl<'a, O: Rewrites<'a> + MemorySpaceCastConsumerOpInterfaceRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for BubbleDownMemorySpaceCasts {
    const NAME: &'static str = "bubble-down-memory-space-casts";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (BubbleDownCasts, ())> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}

/// `BubbleDownCastsPattern`: what `bubbleDownCasts` makes of an op of the interface, changed in
/// place or replaced by the values it returns
pub struct BubbleDownCasts;

impl<'a, O: MemorySpaceCastConsumerOpInterfaceRegistry<'a>> Pattern<'a, O> for BubbleDownCasts {
    const NAME: &'static str = "BubbleDownCastsPattern";

    fn matches(op: &O) -> bool {
        <O as MemorySpaceCastConsumerOpInterfaceRegistry<'a>>::Dialects::which(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(w) = which_memory_space_cast_consumer_op_interface(rw.ssa(), op) else { return false };
        match visit_memory_space_cast_consumer_op_interface(w, Call(rw, op)) {
            Some(Some(values)) => {
                rw.replace_op(op, &values);
                true
            }
            Some(None) => true,
            None => false,
        }
    }
}

/// `bubbleDownCasts` of the op
struct Call<'r, 's, 'a, O>(&'r mut Rewriter<'s, 'a, O>, OpId);

impl<'a, O: mlircontext::Registry> MemorySpaceCastConsumerOpInterfaceVisitor<'a, O> for Call<'_, '_, 'a, O> {
    type Out = Option<Option<Vec<ValueId>>>;

    fn visit<T: MemorySpaceCastConsumerOpInterface<'a, O>>(self) -> Self::Out {
        T::bubble_down_casts(self.0, self.1)
    }
}
