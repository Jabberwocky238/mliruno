#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.extf`: Floating point extension from f8/bf8/f4 to f16/bf16
///
/// The `xevm.extf` operation extends a floating point value from
/// f8/bf8/f4 format to f16/bf16 format. It is the inverse of `xevm.truncf`.
#[mlir::op(
    "xevm.extf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type($src, $dst)",
    results(dst),
    types(
        "src" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(8),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(4),
                        Some(Sign::Signless)
                    )
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ]),
            Tp::Int(
                Some(8),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(4),
                Some(Sign::Signless)
            )
        ]),
        "dst" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::BF16)
                ])),
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                )
            ]),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::BF16)
        ])
    )
)]
pub struct ExtfOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "xevm<ext_src_etype")]
    pub src_etype: Attribute<'a>,
    #[attr(dialect = "xevm<ext_dst_etype")]
    pub dst_etype: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extf_accept_0 {
            input: r#"func.func @extf_scalar() -> f16 {
  %0 = arith.constant 1 : i8
  %2 = xevm.extf %0 { src_etype=bf8, dst_etype=f16 } : (i8) -> f16
  return %2 : f16
}
"#,
            custom: r#"module {
  func.func @extf_scalar() -> f16 {
    %c1_i8 = arith.constant 1 : i8
    %0 = xevm.extf %c1_i8 {src_etype = bf8, dst_etype = f16} : (i8) -> f16
    return %0 : f16
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f16, sym_name = "extf_scalar"}> ({
    %0 = "arith.constant"() <{value = 1 : i8}> : () -> i8
    %1 = "xevm.extf"(%0) <{dst_etype = #xevm<ext_dst_etype dst_etype = f16>, src_etype = #xevm<ext_src_etype src_etype = bf8>}> : (i8) -> f16
    "func.return"(%1) : (f16) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_1 {
            input: r#"llvm.func @extf_f8_to_f16(%src: vector<16xi8>) -> vector<16xf16> {
  %dst = xevm.extf %src { src_etype = f8, dst_etype = f16 } : (vector<16xi8>) -> vector<16xf16>
  llvm.return %dst : vector<16xf16>
}
"#,
            custom: r#"module {
  llvm.func @extf_f8_to_f16(%arg0: vector<16xi8>) -> vector<16xf16> {
    %0 = xevm.extf %arg0 {src_etype = f8, dst_etype = f16} : (vector<16xi8>) -> vector<16xf16>
    llvm.return %0 : vector<16xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xf16> (vector<16xi8>)>, linkage = #llvm.linkage<external>, sym_name = "extf_f8_to_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xi8>):
    %0 = "xevm.extf"(%arg0) <{dst_etype = #xevm<ext_dst_etype dst_etype = f16>, src_etype = #xevm<ext_src_etype src_etype = f8>}> : (vector<16xi8>) -> vector<16xf16>
    "llvm.return"(%0) : (vector<16xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extf_accept_2 {
            input: r#"llvm.func @extf_bf8_to_f16(%src: vector<16xi8>) -> vector<16xf16> {
  %dst = xevm.extf %src { src_etype = bf8, dst_etype = f16 } : (vector<16xi8>) -> vector<16xf16>
  llvm.return %dst : vector<16xf16>
}
"#,
            custom: r#"module {
  llvm.func @extf_bf8_to_f16(%arg0: vector<16xi8>) -> vector<16xf16> {
    %0 = xevm.extf %arg0 {src_etype = bf8, dst_etype = f16} : (vector<16xi8>) -> vector<16xf16>
    llvm.return %0 : vector<16xf16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xf16> (vector<16xi8>)>, linkage = #llvm.linkage<external>, sym_name = "extf_bf8_to_f16", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xi8>):
    %0 = "xevm.extf"(%arg0) <{dst_etype = #xevm<ext_dst_etype dst_etype = f16>, src_etype = #xevm<ext_src_etype src_etype = bf8>}> : (vector<16xi8>) -> vector<16xf16>
    "llvm.return"(%0) : (vector<16xf16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
