//! IR 文字：解析游标与打印器。

mod cursor;
mod printer;

pub use cursor::{parse, parse_attr, parse_type, Cursor};
pub use printer::{print, Printer};
