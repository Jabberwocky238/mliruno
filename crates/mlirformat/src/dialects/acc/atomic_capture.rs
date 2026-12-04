#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The acc ops of a custom form of MLIR's C++ (`OpenACCCG.cpp`)


// ---- from acc.gen.rs ----

/// `acc.atomic.capture`: performs an atomic capture
///
/// This operation performs an atomic capture.
///
/// The region has the following allowed forms:
///
/// ```text
///   acc.atomic.capture {
///     acc.atomic.update ...
///     acc.atomic.read ...
///     acc.terminator
///   }
///
///   acc.atomic.capture {
///     acc.atomic.read ...
///     acc.atomic.update ...
///     acc.terminator
///   }
///
///   acc.atomic.capture {
///     acc.atomic.read ...
///     acc.atomic.write ...
///     acc.terminator
///   }
/// ```
#[mlir::op("acc.atomic.capture", format = "oilist( `if` `(` $ifCond `)` ) $region attr-dict", traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = TerminatorOp))]
pub struct AtomicCaptureOp<'a> {
    #[slot(if_cond_ty, name = "ifCond")]
    pub if_cond: Vec<ValueId>,
    pub region: RegionId,
    #[dtype(is = i1)]
    pub if_cond_ty: Type<'a>,
}
