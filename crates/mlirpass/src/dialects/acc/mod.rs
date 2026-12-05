//! mlirpass's side of MLIR 23.1.5's `acc` dialect: the canonicalization patterns of its ops (one
//! file each, sharing `_canonicalize.rs`); no folds, no constants made

use mlircontext::Contains;
use mlirformat::acc::{EnterDataOp, ExitDataOp, UpdateOp, HostDataOp, KernelEnvironmentOp, AtomicUpdateOp, AtomicWriteOp, YieldOp, WaitOp};

use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, NoConstants};

mod _canonicalize;
mod atomic_update;
mod enter_data;
mod exit_data;
mod host_data;
mod kernel_environment;
mod update;

use _canonicalize::AccRegistry;

impl<'a, O: AccRegistry<'a> + Contains<EnterDataOp<'a>> + Contains<ExitDataOp<'a>> + Contains<UpdateOp<'a>> + Contains<HostDataOp<'a>> + Contains<KernelEnvironmentOp<'a>> + Contains<AtomicUpdateOp<'a>> + Contains<AtomicWriteOp<'a>> + Contains<YieldOp<'a>> + Contains<WaitOp<'a>>> DialectRewrites<'a, O> for mlirformat::acc::AccDialect<'a> {
    type Folds = ();
    type Canonicalizations = BothPatterns<<EnterDataOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<ExitDataOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<UpdateOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<HostDataOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<KernelEnvironmentOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<AtomicUpdateOp<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>;
    type Constants = NoConstants;
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::acc::AccDialect {});
