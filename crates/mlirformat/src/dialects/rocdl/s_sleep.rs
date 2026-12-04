#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Sleep for a number of clock cycles.
///
/// Example:
/// ```mlir
/// // Sleep for a minimum duration.
/// rocdl.s.sleep 0
/// ```
#[mlir::op("rocdl.s.sleep", format = "attr-dict $count", ods("count" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: None }))]
pub struct SSleepOp<'a> {
    #[attr(int = "i32")]
    pub count: Attribute<'a>,
}
