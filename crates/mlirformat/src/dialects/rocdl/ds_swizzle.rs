#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Perform a data-sharing swizzle operation within a wavefront.
///
/// The `offset` operand encodes the *swizzle pattern* that will be placed in the
/// instruction's `offset` field (i.e., the pattern used by `ds_swizzle_b32`).
/// See https://llvm.org/docs/AMDGPUModifierSyntax.html#swizzle-pattern for
/// how this 16-bit pattern is constructed.
///
/// Example:
/// ```mlir
/// // Swizzle data within a wavefront.
/// %0 = rocdl.ds_swizzle %src, %offset : (i32, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.ds_swizzle",
    format = "$src `,` $offset attr-dict `:` `(` type($src) `,` type($offset) `)` `->` type($res)",
    results(res),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "src" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "offset" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct DsSwizzleOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(offset_ty)]
    pub offset: ValueId,
    #[dtype(is = i32)]
    pub src_ty: Type<'a>,
    #[dtype(is = i32)]
    pub offset_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_swizzle_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "rocdl.ds_swizzle"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.ds_swizzle %arg0, %arg1 : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.ds_swizzle"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
