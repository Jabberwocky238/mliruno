#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Perform a backward permute (pull) operation across lanes using DS/LDS permute hardware.
///
/// Each lane reads the value of `src` from the lane whose byte address is
/// given by `index` (i.e. lane id = `index / 4`).
///
/// This is “backward” (pull) in contrast to `ds_permute_b32`, which is
/// “forward” (push/scatter).
///
/// Example:
/// ```mlir
/// // Backward permute across lanes (pull from selected lane).
/// %0 = rocdl.ds_bpermute %index, %src : (i32, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.ds_bpermute",
    format = "$index `,` $src attr-dict `:` `(` type($index) `,` type($src) `)` `->` type($res)",
    results(res),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "index" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "src" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct DsBpermuteOp<'a> {
    #[slot(index_ty)]
    pub index: ValueId,
    #[slot(src_ty)]
    pub src: ValueId,
    #[dtype(is = i32)]
    pub index_ty: Type<'a>,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_bpermute_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "rocdl.ds_bpermute"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.ds_bpermute %arg0, %arg1 : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.ds_bpermute"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
