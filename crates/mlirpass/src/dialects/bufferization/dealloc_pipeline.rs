//! `buffer-deallocation-pipeline` (upstream `buildBufferDeallocationPipeline`): expand-realloc
//! (no deallocs), canonicalize, ownership-based-buffer-deallocation, canonicalize,
//! buffer-deallocation-simplification, bufferization-lower-deallocations, cse, canonicalize

use mlircontext::{Error, OpId, SSA};
use moremath::Executor;

use crate::pass::{Options, Pass};

/// `buffer-deallocation-pipeline` (option `private-function-dynamic-ownership`)
pub struct BufferDeallocationPipeline;

impl<'a, O, X: Executor + Sync> Pass<'a, O, X> for BufferDeallocationPipeline
where
    crate::ExpandRealloc: Pass<'a, O, X>,
    crate::Canonicalizer: Pass<'a, O, X>,
    crate::OwnershipBasedBufferDeallocation: Pass<'a, O, X>,
    crate::BufferDeallocationSimplification: Pass<'a, O, X>,
    crate::LowerDeallocations: Pass<'a, O, X>,
    crate::Cse: Pass<'a, O, X>,
{
    const NAME: &'static str = "buffer-deallocation-pipeline";
    const OPTIONS: &'static [&'static str] = &["private-function-dynamic-ownership"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, x: &X) -> Result<(), Error> {
        let none = Options::default();
        let private_dynamic = options.flag("private-function-dynamic-ownership", false)?;
        let ownership = Options::try_from(if private_dynamic { "private-function-dynamic-ownership=true" } else { "" })?;
        <crate::ExpandRealloc as Pass<'a, O, X>>::run(ssa, op, &Options::try_from("emit-deallocs=false")?, x)?;
        <crate::Canonicalizer as Pass<'a, O, X>>::run(ssa, op, &none, x)?;
        <crate::OwnershipBasedBufferDeallocation as Pass<'a, O, X>>::run(ssa, op, &ownership, x)?;
        <crate::Canonicalizer as Pass<'a, O, X>>::run(ssa, op, &none, x)?;
        <crate::BufferDeallocationSimplification as Pass<'a, O, X>>::run(ssa, op, &none, x)?;
        <crate::LowerDeallocations as Pass<'a, O, X>>::run(ssa, op, &none, x)?;
        <crate::Cse as Pass<'a, O, X>>::run(ssa, op, &none, x)?;
        <crate::Canonicalizer as Pass<'a, O, X>>::run(ssa, op, &none, x)
    }
}
