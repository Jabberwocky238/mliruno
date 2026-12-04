use super::*;

#[mlir::op(
    "math.sincos",
    format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($operand)",
    results(
        sin,
        cos
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        Elementwise,
        SameOperandsAndResultType,
        Scalarizable,
        Tensorizable,
        Vectorizable
    ),
    effects(),
    ods("fastmath" = C::Dialect("arith.fastmath")),
    types(
        "operand" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "sin" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ]),
        "cos" = Tp::Or(&[
            Tp::AnyFloat,
            Tp::Elem(&Tp::AnyFloat)
        ])
    )
)]
pub struct SincosOp<'a> {
    #[slot(sin)]
    pub operand: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub sin: Type<'a>,
    #[dtype(eq = sin)]
    pub cos: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sincos_accept_0 {
            input: r#"func.func @sincos(%arg0: f32) {
  %0:2 = math.sincos %arg0 : f32
  func.return
}
"#,
            custom: r#"module {
  func.func @sincos(%arg0: f32) {
    %sin, %cos = math.sincos %arg0 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "sincos"}> ({
  ^bb0(%arg0: f32):
    %0:2 = "math.sincos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sincos_accept_1 {
            input: r#"module attributes { spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>> } {

func.func @sincos_scalar(%arg0: f32) {
  %sin, %cos = math.sincos %arg0 : f32
  return
}

func.func @sincos_vector(%arg0: vector<3xf32>) {
  %sin, %cos = math.sincos %arg0 : vector<3xf32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>>} {
  func.func @sincos_scalar(%arg0: f32) {
    %sin, %cos = math.sincos %arg0 : f32
    return
  }
  func.func @sincos_vector(%arg0: vector<3xf32>) {
    %sin, %cos = math.sincos %arg0 : vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "sincos_scalar"}> ({
  ^bb0(%arg1: f32):
    %1:2 = "math.sincos"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "sincos_vector"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0:2 = "math.sincos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> (vector<3xf32>, vector<3xf32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Kernel], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept sincos_accept_2 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>
} {

func.func @sincos_scalar(%arg0: f32) {
  %sin, %cos = math.sincos %arg0 : f32
  return
}

func.func @sincos_vector(%arg0: vector<3xf32>) {
  %sin, %cos = math.sincos %arg0 : vector<3xf32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} {
  func.func @sincos_scalar(%arg0: f32) {
    %sin, %cos = math.sincos %arg0 : f32
    return
  }
  func.func @sincos_vector(%arg0: vector<3xf32>) {
    %sin, %cos = math.sincos %arg0 : vector<3xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "sincos_scalar"}> ({
  ^bb0(%arg1: f32):
    %1:2 = "math.sincos"(%arg1) <{fastmath = #arith.fastmath<none>}> : (f32) -> (f32, f32)
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf32>) -> (), sym_name = "sincos_vector"}> ({
  ^bb0(%arg0: vector<3xf32>):
    %0:2 = "math.sincos"(%arg0) <{fastmath = #arith.fastmath<none>}> : (vector<3xf32>) -> (vector<3xf32>, vector<3xf32>)
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
