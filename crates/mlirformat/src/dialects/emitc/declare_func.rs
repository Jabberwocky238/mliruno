#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.declare_func`: An operation to declare a function
///
/// The `emitc.declare_func` operation allows to insert a function declaration for an
/// `emitc.func` at a specific position. The operation only requires the "callee"
/// of the `emitc.func` to be specified as an attribute.
///
/// Example:
///
/// ```mlir
/// emitc.declare_func @bar
/// emitc.func @foo(%arg0: i32) -> i32 {
///   %0 = emitc.call @bar(%arg0) : (i32) -> (i32)
///   emitc.return %0 : i32
/// }
///
/// emitc.func @bar(%arg0: i32) -> i32 {
///   emitc.return %arg0 : i32
/// }
/// ```
///
/// ```c++
/// // Code emitted for the operations above.
/// int32_t bar(int32_t v1);
/// int32_t foo(int32_t v1) {
///   int32_t v2 = bar(v1);
///   return v2;
/// }
///
/// int32_t bar(int32_t v1) {
///   return v1;
/// }
/// ```
#[mlir::op(
    "emitc.declare_func",
    format = "$sym_name attr-dict",
    ods("sym_name" = C::FlatSymbolRef)
)]
pub struct DeclareFuncOp<'a> {
    pub sym_name: Attribute<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept declare_func_accept_0 {
            input: r#"emitc.declare_func @bar
emitc.func @bar(%arg0: i32) -> i32 {
    emitc.return %arg0 : i32
}


emitc.declare_func @foo
emitc.func @foo(%arg0: i32) -> i32 attributes {specifiers = ["static","inline"]} {
    emitc.return %arg0 : i32
}


emitc.declare_func @array_arg
emitc.func @array_arg(%arg0: !emitc.array<3xi32>) {
    emitc.return
}

emitc.declare_func @foo1
emitc.declare_func @foo2
emitc.func @foo1(%arg0: i32) -> i32 {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    emitc.return %arg0 : i32
}
emitc.func @foo2(%arg0: i32) -> i32 {
    emitc.return %arg0 : i32
}
"#,
            custom: r#"module {
  emitc.declare_func @bar
  emitc.func @bar(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
  emitc.declare_func @foo
  emitc.func @foo(%arg0: i32) -> i32 attributes {specifiers = ["static", "inline"]} {
    return %arg0 : i32
  }
  emitc.declare_func @array_arg
  emitc.func @array_arg(%arg0: !emitc.array<3xi32>) {
    return
  }
  emitc.declare_func @foo1
  emitc.declare_func @foo2
  emitc.func @foo1(%arg0: i32) -> i32 {
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    return %arg0 : i32
  }
  emitc.func @foo2(%arg0: i32) -> i32 {
    return %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.declare_func"() <{sym_name = @bar}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "bar"}> ({
  ^bb0(%arg4: i32):
    "emitc.return"(%arg4) : (i32) -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @foo}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, specifiers = ["static", "inline"], sym_name = "foo"}> ({
  ^bb0(%arg3: i32):
    "emitc.return"(%arg3) : (i32) -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @array_arg}> : () -> ()
  "emitc.func"() <{function_type = (!emitc.array<3xi32>) -> (), sym_name = "array_arg"}> ({
  ^bb0(%arg2: !emitc.array<3xi32>):
    "emitc.return"() : () -> ()
  }) : () -> ()
  "emitc.declare_func"() <{sym_name = @foo1}> : () -> ()
  "emitc.declare_func"() <{sym_name = @foo2}> : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "foo1"}> ({
  ^bb0(%arg1: i32):
    %0 = "emitc.constant"() <{value = 0 : i32}> : () -> i32
    "emitc.return"(%arg1) : (i32) -> ()
  }) : () -> ()
  "emitc.func"() <{function_type = (i32) -> i32, sym_name = "foo2"}> ({
  ^bb0(%arg0: i32):
    "emitc.return"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
