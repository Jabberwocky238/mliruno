//! index 方言自己的结构约束（`IndexOps.cpp`），写在各 op 的 `traits(..)` 里（SPEC 6.4、12.17.3）。报错同上游。

use alloc::format;
use alloc::string::String;

use mlircontext::{Interners, Ty};

use crate::{Constraint, Printer};

/// `index.casts` / `index.castu`：两边恰有一边是 `index`（`CastSOp::areCastCompatible`，经 `CastOpInterface` 校验）
pub struct IndexCastPair;

impl Constraint<(Ty, Ty)> for IndexCastPair {
    fn check(itn: &Interners, (input, output): (Ty, Ty)) -> Result<(), String> {
        let src = input;
        if (src == Ty::INDEX) != (output == Ty::INDEX) {
            return Ok(());
        }
        Err(format!("operand type '{src}' and result type '{output}' are cast incompatible", src = Printer::type_text(itn, src), output = Printer::type_text(itn, output)))
    }
}
