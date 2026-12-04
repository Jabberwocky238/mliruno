use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, Invalid, VerifyCx};

/// The checks of MLIR's irdl op verifiers that compare their operands with their names
pub(crate) struct Irdl;

impl Irdl {
    /// The elements of an array attribute, or of `#irdl<variadicity_array[..]>`
    pub(super) fn count(a: Option<&Attribute<'_>>) -> usize {
        match a {
            None => 0,
            Some(Attribute::Array(xs)) => xs.len(),
            Some(a) => {
                let text = a.to_string();
                let inner = text.split_once('[').and_then(|(_, r)| r.rsplit_once(']')).map_or("", |(i, _)| i);
                inner.split(',').filter(|x| !x.trim().is_empty()).count()
            }
        }
    }

    
}

