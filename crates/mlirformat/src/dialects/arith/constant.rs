use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use crate::{AsmNamed, Operation, asm_int, prop};

#[mlir::op(
    "arith.constant",
    asm_names = names,
    format = "attr-dict $value",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    types("result" = Tp::Not(&Tp::Token)),
    matches("all of {value, result} have same type" = Same(
        What::Type,
        &[
            "value",
            "result"
        ]
    ))
)]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value)]
    pub result: Type<'a>,
}

/// MLIR's `arith::ConstantOp::getAsmResultNames`: `%true` / `%false` for an `i1`, `%c<value>` for
/// another integer (`_<type>` after it for an integer type, none for `index`), `%cst` for the rest
fn names<'a, O: crate::Registry<'a>>(op: &Constant<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    let ty = ssa.results(id).first().map(|v| ssa.value_type(*v));
    let name = match (crate::Op::prop(op, "value").as_ref(), ty) {
        (Some(Attribute::Bool(b)), _) => String::from(if *b { "true" } else { "false" }),
        (Some(a @ Attribute::Int { .. }), Some(Type::Integer { width: 1, .. })) => String::from(if asm_int(a, 1).is_some_and(|v| v != "0") { "true" } else { "false" }),
        (Some(a @ Attribute::Int { .. }), Some(t @ Type::Integer { width, .. })) => format!("c{}_{t}", asm_int(a, *width).unwrap_or_default()),
        (Some(a @ Attribute::Int { .. }), Some(Type::Index)) => format!("c{}", asm_int(a, 64).unwrap_or_default()),
        _ => String::from("cst"),
    };
    vec![Some(name)]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
            input: r#"func.func @test() {
  %0 = arith.constant 1.5 : f32
  return
}
"#,
            custom: r#"module {
  func.func @test() {
    %cst = arith.constant 1.500000e+00 : f32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test"}> ({
    %0 = "arith.constant"() <{value = 1.500000e+00 : f32}> : () -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_1 {
            input: r#"func.func @test() {
  %c0 = arith.constant { always_fail } 0 : i32
  return
}
"#,
            custom: r#"module {
  func.func @test() {
    %c0_i32 = arith.constant {always_fail} 0 : i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test"}> ({
    %0 = "arith.constant"() <{value = 0 : i32}> {always_fail} : () -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_2 {
            input: r#"func.func @no_alloca() -> i32 {
  %0 = arith.constant 5 : i32
  return %0 : i32
}
"#,
            custom: r#"module {
  func.func @no_alloca() -> i32 {
    %c5_i32 = arith.constant 5 : i32
    return %c5_i32 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "no_alloca"}> ({
    %0 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
