#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.ptr_add`: Pointer add operation
///
/// The `ptr_add` operation adds an int-like offset to one or more pointers to produce one or more new pointers.
///
/// The operation supports both scalar and shaped types with value semantics:
/// - When both base and offset are scalar: produces a single new pointer
/// - When base is shaped and offset is scalar: adds the same offset to each
/// pointer in the base
/// - When base is scalar and offset is shaped: adds the single pointer to each
/// offset in the shaped value
/// - When both are shaped: performs element-wise addition (shapes must be
/// compatible)
///
/// Example:
///
/// ```mlir
/// // Scalar base and offset
/// %x_off  = ptr.ptr_add %x, %off : !ptr.ptr<#ptr.generic_space>, i32
/// %x_off0 = ptr.ptr_add nusw %x, %off : !ptr.ptr<#ptr.generic_space>, i32
///
/// // Shaped base with scalar offset
/// %ptrs_off = ptr.ptr_add %ptrs, %off : vector<4x!ptr.ptr<#ptr.generic_space>>, i32
///
/// // Scalar base with shaped offset
/// %x_offs = ptr.ptr_add %x, %offs : !ptr.ptr<#ptr.generic_space>, vector<4xi32>
///
/// // Both base and offset are shaped
/// %ptrs_offs = ptr.ptr_add %ptrs, %offs : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi32>
/// ```
#[mlir::op(
    "ptr.ptr_add",
    format = "($flags^)? $base `,` $offset attr-dict `:` type($base) `,` type($offset)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "base" = Tp::Or(&[
            Tp::And(&[
                Tp::HasRank,
                Tp::Elem(&Tp::Dialect("ptr.ptr"))
            ]),
            Tp::Dialect("ptr.ptr")
        ]),
        "offset" = Tp::Or(&[
            Tp::And(&[
                Tp::HasRank,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Index
                ]))
            ]),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ]),
        "result" = Tp::Or(&[
            Tp::And(&[
                Tp::HasRank,
                Tp::Elem(&Tp::Dialect("ptr.ptr"))
            ]),
            Tp::Dialect("ptr.ptr")
        ])
    )
)]
pub struct PtrAddOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[attr(int = "i32", default = "0")]
    pub flags: Option<PtrAddFlags>,
    pub base_ty: Type<'a>,
    pub offset_ty: Type<'a>,
    #[dtype(spread = base_ty, by = offset_ty)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ptr_add_doc {
            input: r#"func.func @f(%x: !ptr.ptr<#ptr.generic_space>, %off: i32, %ptrs: vector<4x!ptr.ptr<#ptr.generic_space>>, %offs: vector<4xi32>) {
  // Scalar base and offset
  %x_off  = ptr.ptr_add %x, %off : !ptr.ptr<#ptr.generic_space>, i32
  %x_off0 = ptr.ptr_add nusw %x, %off : !ptr.ptr<#ptr.generic_space>, i32

  // Shaped base with scalar offset
  %ptrs_off = ptr.ptr_add %ptrs, %off : vector<4x!ptr.ptr<#ptr.generic_space>>, i32

  // Scalar base with shaped offset
  %x_offs = ptr.ptr_add %x, %offs : !ptr.ptr<#ptr.generic_space>, vector<4xi32>

  // Both base and offset are shaped
  %ptrs_offs = ptr.ptr_add %ptrs, %offs : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: i32, %arg2: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg3: vector<4xi32>) {
    %0 = ptr.ptr_add %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, i32
    %1 = ptr.ptr_add nusw %arg0, %arg1 : !ptr.ptr<#ptr.generic_space>, i32
    %2 = ptr.ptr_add %arg2, %arg1 : vector<4x!ptr.ptr<#ptr.generic_space>>, i32
    %3 = ptr.ptr_add %arg0, %arg3 : !ptr.ptr<#ptr.generic_space>, vector<4xi32>
    %4 = ptr.ptr_add %arg2, %arg3 : vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, i32, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: i32, %arg2: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg3: vector<4xi32>):
    %0 = "ptr.ptr_add"(%arg0, %arg1) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, i32) -> !ptr.ptr<#ptr.generic_space>
    %1 = "ptr.ptr_add"(%arg0, %arg1) <{flags = 1 : i32}> : (!ptr.ptr<#ptr.generic_space>, i32) -> !ptr.ptr<#ptr.generic_space>
    %2 = "ptr.ptr_add"(%arg2, %arg1) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, i32) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %3 = "ptr.ptr_add"(%arg0, %arg3) <{flags = 0 : i32}> : (!ptr.ptr<#ptr.generic_space>, vector<4xi32>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    %4 = "ptr.ptr_add"(%arg2, %arg3) <{flags = 0 : i32}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4xi32>) -> vector<4x!ptr.ptr<#ptr.generic_space>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
