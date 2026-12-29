//! linalg 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod binary_fn;
mod elementwise_kind;
mod iterator_type;
mod ternary_fn;
mod type_fn;
mod unary_fn;

pub use binary_fn::BinaryFn;
pub use elementwise_kind::ElementwiseKind;
pub use iterator_type::IteratorType;
pub use ternary_fn::TernaryFn;
pub use type_fn::TypeFn;
pub use unary_fn::UnaryFn;
