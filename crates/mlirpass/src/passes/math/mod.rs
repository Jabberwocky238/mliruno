mod convert_math_to_funcs;
mod convert_math_to_libm;

pub use convert_math_to_funcs::{ConvertMathToFuncs};
pub use convert_math_to_libm::{ConvertMathToLibm};

#[cfg(all(feature = "dialect.arith", feature = "dialect.func", feature = "dialect.vector"))]
mod convert_to_apfloat;
#[cfg(all(feature = "dialect.arith", feature = "dialect.func", feature = "dialect.vector"))]
pub use convert_to_apfloat::{ConvertArithToApFloat, ConvertMathToApFloat};
