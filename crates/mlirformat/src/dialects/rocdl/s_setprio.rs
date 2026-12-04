#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Set the wavefront scheduling priority.
///
/// Example:
/// ```mlir
/// // Set priority to 0.
/// rocdl.s.setprio 0
/// ```
#[mlir::op("rocdl.s.setprio", format = "$priority attr-dict", ods("priority" = C::Int { width: 16, sign: Sign::Signless, min: None, cases: None }))]
pub struct SetPrioOp<'a> {
    #[attr(int = "i16")]
    pub priority: Attribute<'a>,
}
