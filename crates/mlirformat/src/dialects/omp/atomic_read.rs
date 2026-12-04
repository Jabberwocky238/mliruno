#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.read`: performs an atomic read
///
/// This operation performs an atomic read.
///
/// The operand `x` is the address from where the value is atomically read.
/// The operand `v` is the address where the value is stored after reading.
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
/// Generic form only (directive `custom<SynchronizationHint>`).
#[mlir::op("omp.atomic.read", ods("element_type" = C::Type(None), "hint" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "memory_order" = C::DialectCases("omp.memoryorderkind", Pick::OneOf(&["seq_cst", "acq_rel", "acquire", "release", "relaxed"]))))]
pub struct AtomicReadOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(v_ty)]
    pub v: ValueId,
    pub element_type: Attribute<'a>,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub x_ty: Type<'a>,
    pub v_ty: Type<'a>,
}
