#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.atomic.write`: performs an atomic write
///
/// This operation performs an atomic write.
///
/// The operand `x` is the address to where the `expr` is atomically
/// written w.r.t. multiple threads. The evaluation of `expr` need not be
/// atomic w.r.t. the write to address. In general, the type(x) must
/// dereference to type(expr).
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// `memory_order` indicates the memory ordering behavior of the construct. It
/// can be one of `seq_cst`, `acq_rel`, `release`, `acquire` or `relaxed`.
///
/// Generic form only (directive `custom<SynchronizationHint>`).
#[mlir::op("omp.atomic.write", ods("hint" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "memory_order" = C::DialectCases("omp.memoryorderkind", Pick::OneOf(&["seq_cst", "acq_rel", "acquire", "release", "relaxed"]))))]
pub struct AtomicWriteOp<'a> {
    #[slot(x_ty)]
    pub x: ValueId,
    #[slot(expr_ty)]
    pub expr: ValueId,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
    #[attr(dialect = "omp<memoryorderkind")]
    pub memory_order: Option<Attribute<'a>>,
    pub x_ty: Type<'a>,
    pub expr_ty: Type<'a>,
}
