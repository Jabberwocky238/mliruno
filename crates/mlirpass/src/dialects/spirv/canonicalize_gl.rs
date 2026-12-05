//! `spirv-canonicalize-gl` (upstream's test pass `TestSPIRVGLCanonicalization`): the greedy driver
//! with every op's fold and spirv's GL canonicalization patterns, on the regions of the op

use mlircontext::{Error, OpId, SSA};
use moremath::Executor;

use super::_canonicalize::SpirvRegistry;
use super::r#select::ConvertComparisonIntoClamp;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Rewrites, Selection};

/// `spirv-canonicalize-gl`
pub struct SpirvCanonicalizeGl;

impl<'a, O: Rewrites<'a> + SpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for SpirvCanonicalizeGl {
    const NAME: &'static str = "spirv-canonicalize-gl";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, (ConvertComparisonIntoClamp, ())> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
