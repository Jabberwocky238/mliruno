#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.literal`: Literal operation
///
/// The `emitc.literal` operation produces an SSA value equal to some constant
/// specified by an attribute.
///
/// Example:
///
/// ```mlir
/// %p0 = emitc.literal "M_PI" : f32
/// %1 = "emitc.add" (%arg0, %p0) : (f32, f32) -> f32
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// float v2 = v1 + M_PI;
/// ```
#[mlir::op(
    "emitc.literal",
    format = "$value attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("value" = C::Str)
)]
pub struct LiteralOp<'a> {
    pub value: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept literal_accept_0 {
            input: r#"func.func @emitc_literal(%arg0: f32) {
  %p0 = emitc.literal "M_PI" : f32
  %1 = "emitc.add" (%arg0, %p0) : (f32, f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @emitc_literal(%arg0: f32) {
    %0 = emitc.literal "M_PI" : f32
    %1 = emitc.add %arg0, %0 : (f32, f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "emitc_literal"}> ({
  ^bb0(%arg0: f32):
    %0 = "emitc.literal"() <{value = "M_PI"}> : () -> f32
    %1 = "emitc.add"(%arg0, %0) : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept literal_accept_1 {
            input: r#"func.func @emitc_call_operand() {
  %p0 = emitc.literal "M_PI" : f32
  %1 = emitc.call_opaque "foo"(%p0) : (f32) -> f32
  return
}


func.func @emitc_call_operand_arg() {
  %p0 = emitc.literal "M_PI" : f32
  %1 = emitc.call_opaque "bar"(%p0) {args = [42 : i32, 0 : index]} : (f32) -> f32
  return
}
"#,
            custom: r#"module {
  func.func @emitc_call_operand() {
    %0 = emitc.literal "M_PI" : f32
    %1 = emitc.call_opaque "foo"(%0)  : (f32) -> f32
    return
  }
  func.func @emitc_call_operand_arg() {
    %0 = emitc.literal "M_PI" : f32
    %1 = emitc.call_opaque "bar"(%0) <{args = [42 : i32, 0 : index]}> : (f32) -> f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "emitc_call_operand"}> ({
    %2 = "emitc.literal"() <{value = "M_PI"}> : () -> f32
    %3 = "emitc.call_opaque"(%2) <{callee = "foo"}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "emitc_call_operand_arg"}> ({
    %0 = "emitc.literal"() <{value = "M_PI"}> : () -> f32
    %1 = "emitc.call_opaque"(%0) <{args = [42 : i32, 0 : index], callee = "bar"}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
