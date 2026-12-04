#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.to_ptr`: Casts a ptr-like value to a `!ptr.ptr` value.
///
/// The `to_ptr` operation casts a ptr-like object to a `!ptr.ptr`. It's
/// important to note that:
/// - The ptr-like object cannot be a `!ptr.ptr`.
/// - The memory-space of both the `ptr` and ptr-like object must match.
/// - The cast is side-effect free.
///
/// Example:
///
/// ```mlir
/// %ptr0 = ptr.to_ptr %my_ptr : !my.ptr<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
/// %ptr1 = ptr.to_ptr %memref : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
/// ```
#[mlir::op(
    "ptr.to_ptr",
    format = "$ptr attr-dict `:` type($ptr) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types("result" = Tp::Dialect("ptr.ptr"))
)]
pub struct ToPtrOp<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub ptr_ty: Type<'a>,
    #[dtype(strip = "ptr.ptr")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept to_ptr_doc {
            input: r#"func.func @f(%memref: memref<f32, #ptr.generic_space>) {
  %ptr1 = ptr.to_ptr %memref : memref<f32, #ptr.generic_space> -> !ptr.ptr<#ptr.generic_space>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: memref<f32, #ptr.generic_space>) {
    %0 = ptr.to_ptr %arg0 : memref<f32, #ptr.generic_space> -> <#ptr.generic_space>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32, #ptr.generic_space>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: memref<f32, #ptr.generic_space>):
    %0 = "ptr.to_ptr"(%arg0) : (memref<f32, #ptr.generic_space>) -> !ptr.ptr<#ptr.generic_space>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
