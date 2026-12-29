//! index 方言自己的结构约束（`IndexOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::Type;

use crate::Constraint;

/// `index.casts` / `index.castu`：两边恰有一边是 `index`（`CastSOp::areCastCompatible`，经 `CastOpInterface` 校验）
pub struct IndexCastPair;

impl Constraint<(&Type<'_>, &Type<'static>)> for IndexCastPair {
    fn check((input, output): (&Type<'_>, &Type<'static>)) -> Result<(), String> {
        let src = input;
        if (*src == Type::Index) != (*output == Type::Index) {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{output}' are cast incompatible"))
    }
}
