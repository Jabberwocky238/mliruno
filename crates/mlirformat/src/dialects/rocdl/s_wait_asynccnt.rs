#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.s.wait.asynccnt`: Wait until ASYNCCNT is less than or equal to `count`
///
/// Wait for the counter specified to be less-than or equal-to the `count`
/// before continuing.
///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Wait for async counter to drain.
/// rocdl.s.wait.asynccnt 0
/// ```
#[mlir::op("rocdl.s.wait.asynccnt", format = "$count attr-dict", ods("count" = C::Int { width: 16, sign: Sign::Signless, min: None, cases: None }))]
pub struct WaitAsynccntOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}
