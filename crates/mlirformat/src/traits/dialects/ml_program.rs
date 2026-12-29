//! ml_program 方言的静态约束，写在 op 的 `traits(..)` 里（SPEC 6.4）；上游 `MLProgramOps.cpp`、`MLProgramTypes.td`。报错同上游。
//!
//! 引用全局量的检查（`undefined global`、类型 / 可变性对不上）跨 op，归全局校验。

use alloc::string::String;

use mlircontext::{Attr, Context, TypeTrait};

use crate::{Constraint, VerifyMsg};
use crate::traits::type_constraint;
use crate::dialects::ml_program::TokenType;

type_constraint!(
    #[doc = "`MLProgram_TokenType`：`!ml_program.token`"]
    MLProgram_TokenType,
    "Token for establishing execution ordering in a graph",
    |ctx, ty| TokenType::of(ty, ctx).is_some()
);

/// `ml_program.global`：不可变的全局量要有初值（`GlobalOp::verify`）
pub struct ImmutableHasValue;

impl Constraint<(&bool, &Option<Attr>)> for ImmutableHasValue {
    fn check(_: &Context, (mutable, value): (&bool, &Option<Attr>)) -> Result<(), VerifyMsg> {
        if !*mutable && value.is_none() {
            return Err(String::from("immutable global must have an initial value").into());
        }
        Ok(())
    }
}
