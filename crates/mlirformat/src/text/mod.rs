//! IR 文字：解析游标与打印器。

mod cursor;
mod printer;
mod scan;
mod types;

pub use cursor::{parse_attr, parse_type, Cursor};
pub(crate) use cursor::{fastmath_body, split_top};
pub use printer::{PrintFlags, Printer};
