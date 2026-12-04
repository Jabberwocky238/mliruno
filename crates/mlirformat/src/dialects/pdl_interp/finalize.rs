#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.finalize`: Finalize a pattern match or rewrite sequence
///
/// `pdl_interp.finalize` is used to denote the termination of a match or
/// rewrite sequence.
///
/// Example:
///
/// ```mlir
/// pdl_interp.finalize
/// ```
#[mlir::op(
    "pdl_interp.finalize",
    format = "attr-dict",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator
    ),
    effects()
)]
pub struct FinalizeOp<'a> {
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept finalize_accept_0 {
            input: r#"func.func @users(%value: !pdl.value, %values: !pdl.range<value>) {
  %ops1 = pdl_interp.get_users of %value : !pdl.value

  %ops2 = pdl_interp.get_users of %values : !pdl.range<value>

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @users(%arg0: !pdl.value, %arg1: !pdl.range<value>) {
    %0 = pdl_interp.get_users of %arg0 : !pdl.value
    %1 = pdl_interp.get_users of %arg1 : !pdl.range<value>
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.value, !pdl.range<value>) -> (), sym_name = "users"}> ({
  ^bb0(%arg0: !pdl.value, %arg1: !pdl.range<value>):
    %0 = "pdl_interp.get_users"(%arg0) : (!pdl.value) -> !pdl.range<operation>
    %1 = "pdl_interp.get_users"(%arg1) : (!pdl.range<value>) -> !pdl.range<operation>
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept finalize_accept_1 {
            input: r#"func.func @foreach(%ops: !pdl.range<operation>) {
  pdl_interp.foreach %op : !pdl.operation in %ops {
    %val = pdl_interp.get_result 0 of %op
    pdl_interp.continue
  } -> ^end

  ^end:
    pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @foreach(%arg0: !pdl.range<operation>) {
    pdl_interp.foreach %arg1 : !pdl.operation in %arg0 {
      %0 = pdl_interp.get_result 0 of %arg1
      pdl_interp.continue
    } -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<operation>) -> (), sym_name = "foreach"}> ({
  ^bb0(%arg0: !pdl.range<operation>):
    "pdl_interp.foreach"(%arg0)[^bb1] ({
    ^bb0(%arg1: !pdl.operation):
      %0 = "pdl_interp.get_result"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.continue"() : () -> ()
    }) : (!pdl.range<operation>) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept finalize_accept_2 {
            input: r#"func.func @extract(%attrs : !pdl.range<attribute>, %ops : !pdl.range<operation>, %types : !pdl.range<type>, %vals: !pdl.range<value>) {
  %attr = pdl_interp.extract 0 of %attrs : !pdl.attribute

  %op = pdl_interp.extract 1 of %ops : !pdl.operation

  %type = pdl_interp.extract 2 of %types : !pdl.type

  %val = pdl_interp.extract 3 of %vals : !pdl.value

  pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @extract(%arg0: !pdl.range<attribute>, %arg1: !pdl.range<operation>, %arg2: !pdl.range<type>, %arg3: !pdl.range<value>) {
    %0 = pdl_interp.extract 0 of %arg0 : !pdl.attribute
    %1 = pdl_interp.extract 1 of %arg1 : !pdl.operation
    %2 = pdl_interp.extract 2 of %arg2 : !pdl.type
    %3 = pdl_interp.extract 3 of %arg3 : !pdl.value
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<attribute>, !pdl.range<operation>, !pdl.range<type>, !pdl.range<value>) -> (), sym_name = "extract"}> ({
  ^bb0(%arg0: !pdl.range<attribute>, %arg1: !pdl.range<operation>, %arg2: !pdl.range<type>, %arg3: !pdl.range<value>):
    %0 = "pdl_interp.extract"(%arg0) <{index = 0 : i32}> : (!pdl.range<attribute>) -> !pdl.attribute
    %1 = "pdl_interp.extract"(%arg1) <{index = 1 : i32}> : (!pdl.range<operation>) -> !pdl.operation
    %2 = "pdl_interp.extract"(%arg2) <{index = 2 : i32}> : (!pdl.range<type>) -> !pdl.type
    %3 = "pdl_interp.extract"(%arg3) <{index = 3 : i32}> : (!pdl.range<value>) -> !pdl.value
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
