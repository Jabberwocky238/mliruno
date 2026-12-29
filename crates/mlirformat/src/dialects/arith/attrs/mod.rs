//! arith 方言的枚举属性；取值的名字、数值与次序同上游 ODS。

mod fast_math_flags;
mod integer_overflow_flags;

pub use fast_math_flags::FastMathFlags;
pub use integer_overflow_flags::IntegerOverflowFlags;
