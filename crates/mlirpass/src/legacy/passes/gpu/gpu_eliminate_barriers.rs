use mlirformat::Error;

use crate::{Body, GpuBarrierElimination, GreedyConfig, OpId, PatternSet};

/// `gpu-eliminate-barriers` (EliminateBarriers.cpp): the barrier elimination pattern, applied
/// greedily in the function
#[crate::pass("gpu-eliminate-barriers")]
pub fn gpu_eliminate_barriers<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut set = PatternSet::default();
    GpuBarrierElimination::patterns(&mut set);
    for r in body[op].regions() {
        body.apply_greedily(r, &set, &GreedyConfig::default());
    }
    Ok(())
}
