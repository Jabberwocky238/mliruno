use super::*;

#[mlir::op(
    "complex.sqrt",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(ty),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultType
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    types(
        "complex" = Tp::Complex,
        "result" = Tp::Complex
    )
)]
pub struct SqrtOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sqrt_accept_0 {
            input: r#"func.func @complex_sqrt(%arg: complex<f32>) -> complex<f32> {
  %sqrt = complex.sqrt %arg : complex<f32>
  return %sqrt : complex<f32>
}
"#,
            custom: r#"module {
  func.func @complex_sqrt(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.sqrt %arg0 : complex<f32>
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "complex_sqrt"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.sqrt"(%arg0) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sqrt_accept_1 {
            input: r#"func.func @complex_sqrt_nnan_ninf(%arg: complex<f32>) -> complex<f32> {
  %sqrt = complex.sqrt %arg fastmath<nnan,ninf> : complex<f32>
  return %sqrt : complex<f32>
}
"#,
            custom: r#"module {
  func.func @complex_sqrt_nnan_ninf(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.sqrt %arg0 fastmath<nnan,ninf> : complex<f32>
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "complex_sqrt_nnan_ninf"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.sqrt"(%arg0) <{fastmath = #arith.fastmath<nnan,ninf>}> : (complex<f32>) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sqrt_accept_2 {
            input: r#"func.func @complex_sqrt_with_fmf(%arg: complex<f32>) -> complex<f32> {
  %sqrt = complex.sqrt %arg fastmath<nnan,contract> : complex<f32>
  return %sqrt : complex<f32>
}
"#,
            custom: r#"module {
  func.func @complex_sqrt_with_fmf(%arg0: complex<f32>) -> complex<f32> {
    %0 = complex.sqrt %arg0 fastmath<nnan,contract> : complex<f32>
    return %0 : complex<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> complex<f32>, sym_name = "complex_sqrt_with_fmf"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.sqrt"(%arg0) <{fastmath = #arith.fastmath<nnan,contract>}> : (complex<f32>) -> complex<f32>
    "func.return"(%0) : (complex<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
