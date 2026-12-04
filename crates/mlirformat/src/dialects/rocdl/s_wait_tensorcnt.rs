#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.s.wait.tensorcnt`: Wait until TENSORCNT is less than or equal to `count`
///
/// Wait for the counter specified to be less-than or equal-to the `count`
/// before continuing.
///
/// Available on gfx1250+.
///
/// Example:
/// ```mlir
/// // Wait for tensor counter to drain.
/// rocdl.s.wait.tensorcnt 0
/// ```
#[mlir::op("rocdl.s.wait.tensorcnt", format = "$count attr-dict", ods("count" = C::Int { width: 16, sign: Sign::Signless, min: None, cases: None }))]
pub struct WaitTensorcntOp<'a> {
    #[attr(int = "i16")]
    pub count: Attribute<'a>,
}
