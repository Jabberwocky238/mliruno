#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.InBoundsPtrAccessChain`: Has the same semantics as OpPtrAccessChain, with the addition that the     resulting pointer is known to point within the base object.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// func @inbounds_ptr_access_chain(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
///   %0 = spirv.InBoundsPtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
///   ...
/// }
/// ```
#[mlir::op(
    "spirv.InBoundsPtrAccessChain",
    format = "$base_ptr `[` $element ($indices^)? `]` attr-dict `:` type($base_ptr) `,` type($element) (`,` type($indices)^)? `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "base_ptr" = Tp::Dialect("spirv.ptr"),
        "element" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "indices" = Tp::Or(&[
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            )
        ]),
        "result" = Tp::Dialect("spirv.ptr")
    )
)]
pub struct InBoundsPtrAccessChainOp<'a> {
    #[slot(base_ptr_ty)]
    pub base_ptr: ValueId,
    #[slot(element_ty)]
    pub element: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub base_ptr_ty: Type<'a>,
    pub element_ty: Type<'a>,
    pub indices_ty: Vec<Type<'a>>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept inboundsptraccesschain_accept_0 {
            input: r#"func.func @inbounds_ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
  %0 = spirv.InBoundsPtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
  return
}
"#,
            custom: r#"module {
  func.func @inbounds_ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64) {
    %0 = spirv.InBoundsPtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "inbounds_ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.InBoundsPtrAccessChain"(%arg0, %arg1) : (!spirv.ptr<f32, CrossWorkgroup>, i64) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify inboundsptraccesschain_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "inbounds_ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.InBoundsPtrAccessChain"(%arg0, %arg1, %arg0) : (!spirv.ptr<f32, CrossWorkgroup>, i64, !spirv.ptr<f32, CrossWorkgroup>) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.InBoundsPtrAccessChain' op operand #2 must be variadic of 8/16/32/64-bit integer, but got '!spirv.ptr<f32, CrossWorkgroup>'"#,
        }
    }
}
