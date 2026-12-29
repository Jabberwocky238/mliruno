//! 父 op 的约束（上游 `OpDefinition.h` 的 `HasParent`、`ParentOneOf`）：写在 `verify(..)` 里，参数是 op 类型。

use alloc::string::String;
use alloc::vec::Vec;
use alloc::format;

use mlircontext::{OpId, StaticSingleAssignment};

use crate::VerifyMsg;

/// `HasParent(A)` / `ParentOneOf(A, B, ..)`：直接的父 op 是所列之一
pub struct HasParent;

impl HasParent {
    /// `is`：是不是所列的 op；`names`：各 op 的（方言，名字），报错用
    pub fn check(ssa: &StaticSingleAssignment<'_>, op: OpId, is: impl Fn(OpId) -> bool, names: &[(&str, &str)]) -> Result<(), VerifyMsg> {
        if ssa.op(op).parent_op().is_some_and(is) {
            return Ok(());
        }
        let names: Vec<String> = names.iter().map(|(d, n)| format!("{d}.{n}")).collect();
        Err(match &names[..] {
            [one] => format!("expects parent op '{one}'"),
            all => format!("expects parent op to be one of '{}'", all.join(", ")),
        }
        .into())
    }
}
