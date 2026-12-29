//! arm 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod combining_kind;
mod tile_slice_layout;
mod type_size;

pub use combining_kind::CombiningKind;
pub use tile_slice_layout::TileSliceLayout;
pub use type_size::TypeSize;
