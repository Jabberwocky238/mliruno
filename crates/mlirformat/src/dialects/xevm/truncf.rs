#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.truncf`: Floating point truncation from f16/bf16 to f8/bf8/f4
///
/// The `xevm.truncf` operation truncates a floating point value from
/// f16/bf16 to f8/bf8/f4 format.
#[mlir::op(
    "xevm.truncf",
    format = "$src ` ` `{` $src_etype `,` $dst_etype `}` attr-dict `:` functional-type($src, $dst)",
    results(dst),
    types(
        "src" = Tp::Or(&[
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
        ]),
        "dst" = Tp::Or(&[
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
        ])
    )
)]
pub struct TruncfOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[attr(dialect = "xevm<src_etype")]
    pub src_etype: Attribute<'a>,
    #[attr(dialect = "xevm<dst_etype")]
    pub dst_etype: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub dst: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept truncf_accept_0 {
            input: r#"func.func @truncf_scalar() -> i8 {
  %0 = arith.constant 1.0 : bf16
  %2 = xevm.truncf %0 { src_etype=bf16, dst_etype=f8 } : (bf16) -> i8
  return %2 : i8
}
"#,
            custom: r#"module {
  func.func @truncf_scalar() -> i8 {
    %cst = arith.constant 1.000000e+00 : bf16
    %0 = xevm.truncf %cst {src_etype = bf16, dst_etype = f8} : (bf16) -> i8
    return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i8, sym_name = "truncf_scalar"}> ({
    %0 = "arith.constant"() <{value = 1.000000e+00 : bf16}> : () -> bf16
    %1 = "xevm.truncf"(%0) <{dst_etype = #xevm<dst_etype dst_etype = f8>, src_etype = #xevm<src_etype src_etype = bf16>}> : (bf16) -> i8
    "func.return"(%1) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept truncf_accept_1 {
            input: r#"llvm.func @truncf_f16_to_hf8(%src: vector<16xf16>) -> vector<16xi8> {
  %dst = xevm.truncf %src { src_etype = f16, dst_etype = f8 } : (vector<16xf16>) -> vector<16xi8>
  llvm.return %dst : vector<16xi8>
}
"#,
            custom: r#"module {
  llvm.func @truncf_f16_to_hf8(%arg0: vector<16xf16>) -> vector<16xi8> {
    %0 = xevm.truncf %arg0 {src_etype = f16, dst_etype = f8} : (vector<16xf16>) -> vector<16xi8>
    llvm.return %0 : vector<16xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<16xi8> (vector<16xf16>)>, linkage = #llvm.linkage<external>, sym_name = "truncf_f16_to_hf8", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xf16>):
    %0 = "xevm.truncf"(%arg0) <{dst_etype = #xevm<dst_etype dst_etype = f8>, src_etype = #xevm<src_etype src_etype = f16>}> : (vector<16xf16>) -> vector<16xi8>
    "llvm.return"(%0) : (vector<16xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept truncf_accept_2 {
            input: r#"llvm.func @truncf_f16_to_e2m1(%src: vector<16xf16>) -> vector<8xi8> {
  %dst = xevm.truncf %src { src_etype = f16, dst_etype = e2m1 } : (vector<16xf16>) -> vector<8xi8>
  llvm.return %dst : vector<8xi8>
}
"#,
            custom: r#"module {
  llvm.func @truncf_f16_to_e2m1(%arg0: vector<16xf16>) -> vector<8xi8> {
    %0 = xevm.truncf %arg0 {src_etype = f16, dst_etype = e2m1} : (vector<16xf16>) -> vector<8xi8>
    llvm.return %0 : vector<8xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xi8> (vector<16xf16>)>, linkage = #llvm.linkage<external>, sym_name = "truncf_f16_to_e2m1", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<16xf16>):
    %0 = "xevm.truncf"(%arg0) <{dst_etype = #xevm<dst_etype dst_etype = e2m1>, src_etype = #xevm<src_etype src_etype = f16>}> : (vector<16xf16>) -> vector<8xi8>
    "llvm.return"(%0) : (vector<8xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
