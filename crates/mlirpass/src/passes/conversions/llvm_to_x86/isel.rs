//! x86-64 的 [`IselTarget`]：公共选指令规则（`isel/`，如 `i128` 拆分）要的基本指令。
//!
//! 标志不进寄存器分配：读标志的 `cmov` / `setcc` 与产生它的 `cmp` / `test` 之间只放 `mov`（不改标志）。

use mlircontext::{OpId, Type};

use super::super::isel::IselTarget;
use super::emit::{Class, Emit};
use crate::Rewriter;


/// x86-64
pub(super) struct X86;

impl IselTarget for X86 {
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
