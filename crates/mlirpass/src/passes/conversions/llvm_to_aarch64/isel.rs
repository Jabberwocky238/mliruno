//! AArch64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。

use mlircontext::{OpId, Type};

use super::super::isel::IselTarget;
use super::emit::{Class, Emit};
use crate::Rewriter;


/// AArch64
pub(super) struct Aarch64;

impl IselTarget for Aarch64 {
    type E<'r, 's, 'a>
        = Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's;

    fn emit<'r, 's, 'a>(rw: &'r mut Rewriter<'s, 'a>, at: OpId) -> Emit<'r, 's, 'a>
    where
        's: 'r,
        'a: 's,
    {
        Emit::new(rw, at)
    }

    fn width_of(t: &Type<'_>) -> Option<u32> {
        Class::of(t).and_then(Class::width)
    }
}
