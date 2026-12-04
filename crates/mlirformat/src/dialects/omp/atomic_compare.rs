#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.compare`: performs an atomic compare
///
/// This operation performs an atomic compare-and-swap.
///
/// The `atomic compare` construct implements atomic conditional update
/// semantics. The operand `x` is the address of the variable that is being
/// compared and potentially updated. The region describes the comparison
/// and update logic.
///
/// The region has the following structure:
/// ```text
///   omp.atomic.compare {
///     if (x == d) x = e
///     omp.yield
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
#[mlir::op("omp.atomic.compare", traits(HasRecursiveMemoryEffects, SingleBlock, SingleBlockImplicitTerminator = YieldOp), effects(read(operand = 0), write(operand = 0)), ods("weak" = C::Unit, "hint" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "memory_order" = C::DialectCases("omp.memoryorderkind", Pick::OneOf(&["seq_cst", "acq_rel", "acquire", "release", "relaxed"]))))]
pub struct AtomicCompareOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    pub weak: bool,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub region: RegionId,
    pub x_ty: Type<'a>,
}
