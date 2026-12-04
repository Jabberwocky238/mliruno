use alloc::format;
use alloc::string::{String, ToString};

use crate::{Attribute, Invalid, Operation, VerifyCx};

/// The checks of `func.func`'s symbol and function interfaces, and of `func.call`'s callee
pub(crate) struct Func;

impl Func {
    pub(super) fn function_type<'t>(f: &'t Operation<'_>) -> Option<&'t crate::FunctionType<'t>> {
        match crate::op::prop(f, "function_type")? {
            Attribute::Type(crate::Type::Function(ft)) => Some(&**ft),
            _ => None,
        }
    }


}

