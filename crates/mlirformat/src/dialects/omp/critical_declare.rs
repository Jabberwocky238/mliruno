#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.critical.declare`: declares a named critical section.
///
/// Declares a named critical section.
///
/// The `sym_name` can be used in `omp.critical` constructs in the dialect.
///
/// `hint` is the value of hint (as specified in the hint clause). It is a
/// compile time constant. As the name suggests, this is just a hint for
/// optimization.
///
/// Generic form only (directive `custom<SynchronizationHint>`).
#[mlir::op("omp.critical.declare", ods("sym_name" = C::Str, "hint" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct CriticalDeclareOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(int = "i64", default = "0", optional)]
    pub hint: Option<Attribute<'a>>,
}
