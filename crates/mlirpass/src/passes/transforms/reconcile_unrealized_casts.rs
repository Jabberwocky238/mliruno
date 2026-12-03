use alloc::vec::Vec;

use mlirformat::Error;

use crate::{pass, Body, OpId};
use mlirformat::builtin;

#[pass("reconcile-unrealized-casts")]
pub fn reconcile_unrealized_casts<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let casts: Vec<OpId> = body.ops_in(op).into_iter().filter(|o| body[*o].is::<builtin::UnrealizedConversionCast>()).collect();
    body.reconcile_casts(&casts);
    Ok(())
}
