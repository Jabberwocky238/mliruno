#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.capture`: performs an atomic capture
///
/// This operation performs an atomic capture.
///
/// The region has the following allowed forms:
/// ```text
///   omp.atomic.capture {
///     omp.atomic.update ...
///     omp.atomic.read ...
///     omp.terminator
///   }
///
///   omp.atomic.capture {
///     omp.atomic.read ...
///     omp.atomic.update ...
///     omp.terminator
///   }
///
///   omp.atomic.capture {
///     omp.atomic.read ...
///     omp.atomic.write ...
///     omp.terminator
///   }
/// ```
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
/// Generic form only (directive `custom<SynchronizationHint>`).
#[mlir::op("omp.atomic.capture", traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = TerminatorOp), ods("hint" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "memory_order" = C::DialectCases("omp.memoryorderkind", Pick::OneOf(&["seq_cst", "acq_rel", "acquire", "release", "relaxed"]))))]
pub struct AtomicCaptureOp<'a> {
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub region: RegionId,
}
