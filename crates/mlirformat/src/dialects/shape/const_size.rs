#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `shape.const_size`: Creates a constant of type `shape.size`
///
/// Creates a `shape.size` type representing the constant size given by `value`.
///
/// ```mlir
/// %x = shape.const_size 10
/// ```
#[mlir::op(
    "shape.const_size",
    asm_names = names,
    format = "$value attr-dict",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("value" = C::Index),
    types("result" = Tp::Dialect("shape.size"))
)]
pub struct ConstSizeOp<'a> {
    #[attr(int = "index")]
    pub value: Attribute<'a>,
    #[dtype(is = "!shape.size")]
    pub result: Type<'a>,
}

/// MLIR's `shape::ConstSizeOp::getAsmResultNames`: `%c<value>`
fn names<'a, O: crate::Registry<'a>>(op: &ConstSizeOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(format!("c{}", crate::Op::prop(op, "value").as_ref().and_then(|v| crate::asm_int(v, 64)).unwrap_or_default()))]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_size_accept_0 {
            input: r#"func.func @const_size_to_index() -> index {
  %cs = shape.const_size 123
  %ci = shape.size_to_index %cs : !shape.size
  return %ci : index
}
"#,
            custom: r#"module {
  func.func @const_size_to_index() -> index {
    %c123 = shape.const_size 123
    %0 = shape.size_to_index %c123 : !shape.size
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "const_size_to_index"}> ({
    %0 = "shape.const_size"() <{value = 123 : index}> : () -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_size_accept_1 {
            input: r#"func.func @const_size() -> index {
  %size = shape.const_size 42
  %result = shape.size_to_index %size : !shape.size
  return %result : index
}
"#,
            custom: r#"module {
  func.func @const_size() -> index {
    %c42 = shape.const_size 42
    %0 = shape.size_to_index %c42 : !shape.size
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> index, sym_name = "const_size"}> ({
    %0 = "shape.const_size"() <{value = 42 : index}> : () -> !shape.size
    %1 = "shape.size_to_index"(%0) : (!shape.size) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_size_accept_2 {
            input: r#"func.func @not_const(%arg0 : !shape.shape) -> !shape.size {
  %c3 = shape.const_size 3
  %0 = shape.get_extent %arg0, %c3 : !shape.shape, !shape.size -> !shape.size
  return %0 : !shape.size
}
"#,
            custom: r#"module {
  func.func @not_const(%arg0: !shape.shape) -> !shape.size {
    %c3 = shape.const_size 3
    %0 = shape.get_extent %arg0, %c3 : !shape.shape, !shape.size -> !shape.size
    return %0 : !shape.size
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> !shape.size, sym_name = "not_const"}> ({
  ^bb0(%arg0: !shape.shape):
    %0 = "shape.const_size"() <{value = 3 : index}> : () -> !shape.size
    %1 = "shape.get_extent"(%arg0, %0) : (!shape.shape, !shape.size) -> !shape.size
    "func.return"(%1) : (!shape.size) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
