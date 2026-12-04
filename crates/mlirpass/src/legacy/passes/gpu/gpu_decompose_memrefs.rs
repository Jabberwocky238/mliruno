use mlirformat::Error;

use crate::{Body, GreedyConfig, OpId, Run};

/// GpuDecomposeMemrefsPass (DecomposeMemrefs.cpp): `populateGpuDecomposeMemrefsPatterns` applied
/// greedily
#[crate::pass("gpu-decompose-memrefs")]
pub struct GpuDecomposeMemrefsPass;

impl Run for GpuDecomposeMemrefsPass {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let patterns = crate::GpuDecomposeMemrefs::patterns();
        for r in body[op].regions() {
            body.apply_greedily(r, &patterns, &GreedyConfig::default());
        }
        Ok(())
    }
}
