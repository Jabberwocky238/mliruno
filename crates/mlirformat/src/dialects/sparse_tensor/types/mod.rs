//! sparse_tensor 方言的类型（上游 `SparseTensorTypes.td`）。

use alloc::format;
use alloc::string::String;

use mlircontext::Context;

use crate::{Cursor, ParseError, Printer};

mod iter_space_type;
mod iterator_type;
mod storage_specifier_type;

pub use iter_space_type::IterSpaceType;
pub use iterator_type::IteratorType;
pub use storage_specifier_type::StorageSpecifierType;

/// 指令 `levels`：层 `lo to hi`（不含 `hi`）；只有一层时只写它
impl Cursor<'_, '_> {
    pub(crate) fn levels(&mut self) -> Result<(u64, u64), ParseError> {
        let lo = self.number()?;
        Ok((lo, if self.eat_kw("to") { self.number()? } else { lo + 1 }))
    }
}

impl Printer<'_> {
    pub(crate) fn levels(_: &Context, lo: &u64, hi: &u64) -> String {
        if lo + 1 == *hi { format!("{lo}") } else { format!("{lo} to {hi}") }
    }
}
