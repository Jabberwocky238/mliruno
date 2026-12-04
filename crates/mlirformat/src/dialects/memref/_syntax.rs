#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// The rank of memref `t`
pub(super) fn rank(t: &Type<'_>) -> Option<usize> {
    t.shape().map(<[_]>::len)
}

/// `%v[%i, %j]`
pub(super) fn subscript<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(ValueId, Vec<ValueId>)> {
    let v = p.value()?;
    p.expect("[")?;
    let idx = p.list("]", Parser::value)?;
    Ok((v, idx))
}
