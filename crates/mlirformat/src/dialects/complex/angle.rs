use super::*;

#[mlir::op(
    "complex.angle",
    format = "$complex (`fastmath` `` $fastmath^)? attr-dict `:` type($complex)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    kinds(results = [K::Float]),
    types(
        "complex" = Tp::Complex,
        "result" = Tp::AnyFloat
    ),
    matches("complex element type matches result type" = With(
        "complex",
        "result",
        Xf::Elem
    ))
)]
pub struct AngleOp<'a> {
    #[slot(ty)]
    pub complex: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(el = ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept angle_accept_0 {
            input: r#"func.func @complex_angle(%arg: complex<f32>) -> f32 {
  %angle = complex.angle %arg : complex<f32>
  return %angle : f32
}
"#,
            custom: r#"module {
  func.func @complex_angle(%arg0: complex<f32>) -> f32 {
    %0 = complex.angle %arg0 : complex<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "complex_angle"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.angle"(%arg0) <{fastmath = #arith.fastmath<none>}> : (complex<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept angle_accept_1 {
            input: r#"func.func @complex_angle_with_fmf(%arg: complex<f32>) -> f32 {
  %angle = complex.angle %arg fastmath<nnan,contract> : complex<f32>
  return %angle : f32
}
"#,
            custom: r#"module {
  func.func @complex_angle_with_fmf(%arg0: complex<f32>) -> f32 {
    %0 = complex.angle %arg0 fastmath<nnan,contract> : complex<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (complex<f32>) -> f32, sym_name = "complex_angle_with_fmf"}> ({
  ^bb0(%arg0: complex<f32>):
    %0 = "complex.angle"(%arg0) <{fastmath = #arith.fastmath<nnan,contract>}> : (complex<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
