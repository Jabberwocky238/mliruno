#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.PtrAccessChain`: Has the same semantics as OpAccessChain, with the addition of the     Element operand.
///
/// Element is used to do an initial dereference of Base: Base is treated as
/// the address of an element in an array, and a new element address is
/// computed from Base and Element to become the OpAccessChain Base to
/// dereference as per OpAccessChain. This computed Base has the same type
/// as the originating Base.
///
/// To compute the new element address, Element is treated as a signed count
/// of elements E, relative to the original Base element B, and the address
/// of element B + E is computed using enough precision to avoid overflow
/// and underflow. For objects in the Uniform, StorageBuffer, or
/// PushConstant storage classes, the element's address or location is
/// calculated using a stride, which will be the Base-type's Array Stride if
/// the Base type is decorated with ArrayStride. For all other objects, the
/// implementation calculates the element's address or location.
///
/// With one exception, undefined behavior results when B + E is not an
/// element in the same array (same innermost array, if array types are
/// nested) as B. The exception being when B + E = L, where L is the length
/// of the array: the address computation for element L is done with the
/// same stride as any other B + E computation that stays within the array.
///
/// Note: If Base is typed to be a pointer to an array and the desired
/// operation is to select an element of that array, OpAccessChain should be
/// directly used, as its first Index selects the array element.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// func @ptr_access_chain(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
///   %0 = spirv.PtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
///   ...
/// }
/// ```
#[mlir::op(
    "spirv.PtrAccessChain",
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
pub struct PtrAccessChainOp<'a> {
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
        accept ptraccesschain_accept_0 {
            input: r#"func.func @ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1 : i64) -> () {
  %0 = spirv.PtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
  return
}
"#,
            custom: r#"module {
  func.func @ptr_access_chain1(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64) {
    %0 = spirv.PtrAccessChain %arg0[%arg1] : !spirv.ptr<f32, CrossWorkgroup>, i64 -> !spirv.ptr<f32, CrossWorkgroup>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.PtrAccessChain"(%arg0, %arg1) : (!spirv.ptr<f32, CrossWorkgroup>, i64) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify ptraccesschain_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!spirv.ptr<f32, CrossWorkgroup>, i64) -> (), sym_name = "ptr_access_chain1"}> ({
  ^bb0(%arg0: !spirv.ptr<f32, CrossWorkgroup>, %arg1: i64):
    %0 = "spirv.PtrAccessChain"(%arg0, %arg1, %arg0) : (!spirv.ptr<f32, CrossWorkgroup>, i64, !spirv.ptr<f32, CrossWorkgroup>) -> !spirv.ptr<f32, CrossWorkgroup>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'spirv.PtrAccessChain' op operand #2 must be variadic of 8/16/32/64-bit integer, but got '!spirv.ptr<f32, CrossWorkgroup>'"#,
        }
    }
}
