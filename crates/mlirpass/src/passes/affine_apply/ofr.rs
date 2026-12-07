//! 常量或值（上游 `OpFoldResult`，这里的常量只有整数）。

use mlircontext::ValueId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ofr {
    C(i64),
    V(ValueId),
}
