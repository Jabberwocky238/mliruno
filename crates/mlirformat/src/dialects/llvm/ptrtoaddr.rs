#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Operation mirroring LLVM's `ptrtoaddr` operation.
///
/// This operation casts a pointer (or a vector of pointers) to an integer
/// (or a vector of integers) without capturing the provenance of the pointer.
/// Therefore, an integer returned or derived from `llvm.ptrtoaddr` does not
/// create a legal-to-access pointer when used in `llvm.inttoptr`.
/// Code that only cares about the address value of a pointer
/// (e.g. pointer subtraction) should prefer `llvm.ptrtoaddr` over
/// `llvm.ptrtoint`.
///
/// The integer type used as the result type is required to be equal in width
/// to the pointer type as specified in the data layout.
/// Use the `llvm-target-to-data-layout` pass to derive an MLIR datalayout from
/// an LLVM datalayout.
///
/// Examples:
/// ```text
/// llvm.func @default_64_bit_ptrtoaddr(%arg0 : !llvm.ptr) -> i64 {
///   %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
///   llvm.return i64
/// }
///
/// module attributes { dlti.dl_spec = #dlti.dl_spec<
///   #dlti.dl_entry<!llvm.ptr, dense<[/*size=*/32, 32, 64]> : vector<3xi64>>
/// >} {
///   llvm.func @datalayout_32_bit(%arg0 : !llvm.ptr) -> i32 {
///     %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i32
///     llvm.return %0 : i32
///   }
/// }
/// ```
#[mlir::op(
    "llvm.ptrtoaddr",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "res" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ])
    )
)]
pub struct PtrToAddrOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ptrtoaddr_upstream {
            input: r#"llvm.func @addrpointerconversion_scalar(%arg0 : !llvm.ptr) -> i64 {
  %1 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
  llvm.return %1 : i64
}
"#,
            custom: r#"module {
  llvm.func @addrpointerconversion_scalar(%arg0: !llvm.ptr) -> i64 {
    %0 = llvm.ptrtoaddr %arg0 : !llvm.ptr to i64
    llvm.return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 (ptr)>, linkage = #llvm.linkage<external>, sym_name = "addrpointerconversion_scalar", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.ptrtoaddr"(%arg0) : (!llvm.ptr) -> i64
    "llvm.return"(%0) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
