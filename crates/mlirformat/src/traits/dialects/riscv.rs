//! riscv 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）：字段放得进编码。

use alloc::format;

use mlircontext::Interners;

use crate::{Constraint, VerifyMsg};

/// `bcond` 的条件：funct3 里不保留的那几个
pub(crate) struct BranchCond;

impl BranchCond {
    /// funct3 `c` 是条件（2、3 保留）
    pub(crate) fn valid(c: i64) -> Option<u8> {
        u8::try_from(c).ok().filter(|c| matches!(c, 0 | 1 | 4..=7))
    }
}

impl Constraint<(&u8,)> for BranchCond {
    fn check(_: &Interners, (cond,): (&u8,)) -> Result<(), VerifyMsg> {
        if Self::valid((*cond).into()).is_some() { Ok(()) } else { Err(format!("条件 {cond} 无效").into()) }
    }
}

/// `c_bcond` 的条件：只有 eq / ne
pub(crate) struct ZeroCond;

impl Constraint<(&u8,)> for ZeroCond {
    fn check(_: &Interners, (cond,): (&u8,)) -> Result<(), VerifyMsg> {
        if *cond < 2 { Ok(()) } else { Err(format!("条件 {cond} 无效").into()) }
    }
}
