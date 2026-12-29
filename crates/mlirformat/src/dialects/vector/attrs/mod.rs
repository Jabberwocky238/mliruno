//! vector 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod combining_kind;
mod iterator_type;
mod print_punctuation;

pub use combining_kind::CombiningKind;
pub use iterator_type::IteratorType;
pub use print_punctuation::PrintPunctuation;
