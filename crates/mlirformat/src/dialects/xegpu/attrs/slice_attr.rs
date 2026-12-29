use alloc::vec::Vec;

use mlircontext::Attr;

use crate::mlir;

/// `#xegpu.slice<父布局, dims = [..]>`：切掉若干维的布局
#[mlir::attr(
    "xegpu.slice",
    format = "`<` $parent `,` `dims` `=` `[` $dims `]` `>`"
)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SliceAttr {
    /// [`LayoutAttr`] 或 [`SliceAttr`]
    pub parent: Attr,
    pub dims: Vec<i64>,
}
