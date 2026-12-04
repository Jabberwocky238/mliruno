use alloc::format;
use alloc::string::{String, ToString};

use crate::{Invalid, Type, VerifyCx};
use crate::Attribute;

/// The checks of MLIR's `async.func` verifier (`FuncOp::verify`, `ReturnOp::verify`)
pub(crate) struct Async;

impl Async {
    /// `T` of `!async.value<T>`, as written
    pub(super) fn value_of(t: &Type<'_>) -> Option<String> {
        let Type::Extended(e) = t else { return None };
        (e.name == "async.value").then(|| e.body.as_deref().unwrap_or("").trim().trim_start_matches('<').trim_end_matches('>').trim().to_string())
    }

    pub(super) fn token(t: &Type<'_>) -> bool {
        matches!(t, Type::Extended(e) if e.name == "async.token")
    }

    
}

