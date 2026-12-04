#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ptr.ptr_diff`: Pointer difference operation
///
/// The `ptr_diff` operation computes the difference between two pointers,
/// returning an integer or index value representing the number of bytes
/// between them.
///
/// The operation supports both scalar and shaped types with value semantics:
/// - When both operands are scalar: produces a single difference value
/// - When both are shaped: performs element-wise subtraction,
///   shapes must be the same
///
/// The operation also supports the following flags:
/// - `none`: No flags are set.
/// - `nuw`: No Unsigned Wrap, if the subtraction causes an unsigned overflow
///   (that is: the result would be negative), the result is a poison value.
/// - `nsw`: No Signed Wrap, if the subtraction causes a signed overflow, the
///   result is a poison value.
///
/// NOTE: The pointer difference is calculated using an integer type specified
/// by the data layout. The final result will be sign-extended or truncated to
/// fit the result type as necessary.
///
/// Example:
///
/// ```mlir
/// // Scalar pointers
/// %diff = ptr.ptr_diff %p1, %p2 : !ptr.ptr<#ptr.generic_space> -> i64
///
/// // Shaped pointers
/// %diffs = ptr.ptr_diff nsw %ptrs1, %ptrs2 :
///   vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
/// ```
#[mlir::op(
    "ptr.ptr_diff",
    format = "($flags^)? $lhs `,` $rhs attr-dict `:` type($lhs) `->` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultShape
    ),
    effects(),
    types(
        "lhs" = Tp::Or(&[
            Tp::And(&[
                Tp::HasRank,
                Tp::Elem(&Tp::Dialect("ptr.ptr"))
            ]),
            Tp::Dialect("ptr.ptr")
        ]),
        "rhs" = Tp::Or(&[
            Tp::And(&[
                Tp::HasRank,
                Tp::Elem(&Tp::Dialect("ptr.ptr"))
            ]),
            Tp::Dialect("ptr.ptr")
        ]),
        "result" = Tp::Or(&[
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
        ])
    ),
    matches("all of {lhs, rhs} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs"
        ]
    ))
)]
pub struct PtrDiffOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(lhs_ty)]
    pub rhs: ValueId,
    #[attr(int = "i8", default = "0", bits = "/|/none=0;nuw=1;nsw=2")]
    pub flags: Option<Attribute<'a>>,
    pub lhs_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ptr_diff_doc {
            input: r#"func.func @f(%p1: !ptr.ptr<#ptr.generic_space>, %p2: !ptr.ptr<#ptr.generic_space>, %ptrs1: vector<4x!ptr.ptr<#ptr.generic_space>>, %ptrs2: vector<4x!ptr.ptr<#ptr.generic_space>>) {
  // Scalar pointers
  %diff = ptr.ptr_diff %p1, %p2 : !ptr.ptr<#ptr.generic_space> -> i64

  // Shaped pointers
  %diffs = ptr.ptr_diff nsw %ptrs1, %ptrs2 :
    vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg3: vector<4x!ptr.ptr<#ptr.generic_space>>) {
    %0 = ptr.ptr_diff %arg0, %arg1 : !ptr.ptr<#ptr.generic_space> -> i64
    %1 = ptr.ptr_diff nsw %arg2, %arg3 : vector<4x!ptr.ptr<#ptr.generic_space>> -> vector<4xi64>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>, vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !ptr.ptr<#ptr.generic_space>, %arg1: !ptr.ptr<#ptr.generic_space>, %arg2: vector<4x!ptr.ptr<#ptr.generic_space>>, %arg3: vector<4x!ptr.ptr<#ptr.generic_space>>):
    %0 = "ptr.ptr_diff"(%arg0, %arg1) <{flags = 0 : i8}> : (!ptr.ptr<#ptr.generic_space>, !ptr.ptr<#ptr.generic_space>) -> i64
    %1 = "ptr.ptr_diff"(%arg2, %arg3) <{flags = 2 : i8}> : (vector<4x!ptr.ptr<#ptr.generic_space>>, vector<4x!ptr.ptr<#ptr.generic_space>>) -> vector<4xi64>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
