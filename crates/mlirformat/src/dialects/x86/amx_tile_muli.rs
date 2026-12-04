#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `x86.amx.tile_muli`: tile multiplication operation (integer)
///
/// Multiplies a "m x k" tile with a "k x n" tile and accumulates the results
/// into a "m x n" destination tile. Supports all "si32 <- s/ui8 x s/ui8"
/// combinations (4 bytes packed into dwords in the columns of both the
/// source operand tiles; the zero or sign extension is specified with
/// the attributes and default to sign extended).
///
/// The operation is eventually lowered into one of the "tdpbssd",
/// "tdpbsud", "tdpbusd", or "tdpbuud" instructions with the corresponding
/// tile configuration.
///
/// Example:
///
/// ```mlir
///   %0 = x86.amx.tile_muli %a zext, %b zext, %c
///     : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
/// ```
#[mlir::op("x86.amx.tile_muli", format = "$lhs (`zext` $isZextLhs^)? `,` $rhs (`zext` $isZextRhs^)? `,` $acc attr-dict `:` qualified(type($lhs)) `,` qualified(type($rhs)) `,` qualified(type($acc))", results(res), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, X86IntrinsicOp), effects(), ods("isZextLhs" = C::Unit, "isZextRhs" = C::Unit))]
pub struct TileMulIOp<'a> {
    #[slot(lhs_ty)]
    pub lhs: ValueId,
    #[slot(rhs_ty)]
    pub rhs: ValueId,
    #[slot(res)]
    pub acc: ValueId,
    #[attr(name = "isZextLhs")]
    pub is_zext_lhs: bool,
    #[attr(name = "isZextRhs")]
    pub is_zext_rhs: bool,
    #[dtype(strip = "x86.amx.tile")]
    pub lhs_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub rhs_ty: Type<'a>,
    #[dtype(strip = "x86.amx.tile")]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept amx_tile_muli_doc {
            input: r#"func.func @f(%a: !x86.amx.tile<16x64xi8>, %b: !x86.amx.tile<16x64xi8>, %c: !x86.amx.tile<16x16xi32>) {
    %0 = x86.amx.tile_muli %a zext, %b zext, %c
      : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !x86.amx.tile<16x64xi8>, %arg1: !x86.amx.tile<16x64xi8>, %arg2: !x86.amx.tile<16x16xi32>) {
    %0 = x86.amx.tile_muli %arg0 zext, %arg1 zext, %arg2 : !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !x86.amx.tile<16x64xi8>, %arg1: !x86.amx.tile<16x64xi8>, %arg2: !x86.amx.tile<16x16xi32>):
    %0 = "x86.amx.tile_muli"(%arg0, %arg1, %arg2) <{isZextLhs, isZextRhs}> : (!x86.amx.tile<16x64xi8>, !x86.amx.tile<16x64xi8>, !x86.amx.tile<16x16xi32>) -> !x86.amx.tile<16x16xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
