#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.runtime.create_group`: creates an async runtime group
///
/// The `async.runtime.create_group` operation creates an async dialect group
/// of the given size. Group created in the empty state.
#[mlir::op(
    "async.runtime.create_group",
    format = "$size `:` type($result) attr-dict",
    results(result),
    kinds(operands = [K::Index]),
    types(
        "size" = Tp::Index,
        "result" = Tp::Dialect("async.group")
    )
)]
pub struct RuntimeCreateGroupOp<'a> {
    #[slot(size_ty)]
    pub size: ValueId,
    #[dtype(is = index)]
    pub size_ty: Type<'a>,
    #[dtype(is = "!async.group")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept runtime_create_group_upstream {
            input: r#"func.func @create_group() {
  %c = arith.constant 1 : index
  %0 = async.runtime.create_group  %c: !async.group
  return
}
"#,
            custom: r#"module {
  func.func @create_group() {
    %c1 = arith.constant 1 : index
    %0 = async.runtime.create_group %c1 : !async.group
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "create_group"}> ({
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "async.runtime.create_group"(%0) : (index) -> !async.group
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
