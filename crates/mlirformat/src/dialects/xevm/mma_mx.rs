#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `xevm.mma_mx`: Subgroup matrix multiply-add with MxN shape and MX scaling
///
/// The `xevm.mma_mx` is similar to `xevm.mma` has scale operands for A and B matrices.
/// It is a cooperative operation where all threads/lanes in a subgroup participates
/// and carries out matrix multiplication plus accumulation:
///
///   D = C + A x B
///
///   where the A, B, C input matrices and the result D have shapes:
///     - D : MxN
///     - C : MxN
///     - A : MxK
///     - B : KxN
///
/// Parameters:
///   * `a` - vector of matrix A elements.
///   * `b` - vector of matrix B elements.
///   * `scale_a` - vector or scalar of scaling factors for matrix A.
///   * `scale_b` - vector or scalar of scaling factors for matrix B.
///   * `c` - (optional) vector of matrix C elements.
///   * `shape` - the shape of the matrices, specified as `M`, `N`, and `K` values.
///   * `types` - the data types of the matrices, specified as `D`, `A`, `B`, and optionally `C`.
#[mlir::op(
    "xevm.mma_mx",
    format = "$a `,` $b `,` $scale_a `,` $scale_b (`,` $c^)? ` ` `{` `shape` `=` $shape `,` `types` `=` $types `}` attr-dict `:` functional-type($a $b $scale_a $scale_b $c, $d)",
    results(d),
    kinds(results = [K::Vector]),
    types(
        "a" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::TF32),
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
        "b" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::TF32),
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
        "scale_a" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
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
            )
        ]),
        "scale_b" = Tp::Or(&[
            Tp::And(&[
                Tp::FixedVector,
                Tp::Elem(&Tp::Int(
                    Some(8),
                    Some(Sign::Signless)
                )),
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
            )
        ]),
        "c" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::TF32),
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
        "d" = Tp::And(&[
            Tp::FixedVector,
            Tp::Elem(&Tp::Or(&[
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
                Tp::Float(FloatKind::F32),
                Tp::Float(FloatKind::TF32),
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
        ])
    )
)]
pub struct MMAMxOp<'a> {
    #[slot(a_ty)]
    pub a: ValueId,
    #[slot(b_ty)]
    pub b: ValueId,
    #[slot(scale_a_ty)]
    pub scale_a: ValueId,
    #[slot(scale_b_ty)]
    pub scale_b: ValueId,
    #[slot(c_ty)]
    pub c: Vec<ValueId>,
    #[attr(dialect = "xevm.mma_shape")]
    pub shape: Attribute<'a>,
    #[attr(dialect = "xevm.mma_types")]
    pub types: Attribute<'a>,
    pub a_ty: Type<'a>,
    pub b_ty: Type<'a>,
    pub scale_a_ty: Type<'a>,
    pub scale_b_ty: Type<'a>,
    pub c_ty: Vec<Type<'a>>,
    pub d: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mma_mx_accept_0 {
            input: r#"llvm.func @mma_mx_bf8_bf8_k32_f32(%a: vector<8xi16>, %b: vector<8xi32>, %scale_a: i8, %scale_b: i8, %c: vector<8xf32>) -> vector<8xf32> {
  %result = xevm.mma_mx %a, %b, %scale_a, %scale_b, %c
          {shape=<m=8, n=16, k=32>, types=<d=f32, a=bf8, b=bf8, c=f32>}
          : (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>) -> vector<8xf32>
  llvm.return %result : vector<8xf32>
}
"#,
            custom: r#"module {
  llvm.func @mma_mx_bf8_bf8_k32_f32(%arg0: vector<8xi16>, %arg1: vector<8xi32>, %arg2: i8, %arg3: i8, %arg4: vector<8xf32>) -> vector<8xf32> {
    %0 = xevm.mma_mx %arg0, %arg1, %arg2, %arg3, %arg4 {shape = <m = 8, n = 16, k = 32>, types = <d = f32, a = bf8, b = bf8, c = f32>} : (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>) -> vector<8xf32>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "mma_mx_bf8_bf8_k32_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi16>, %arg1: vector<8xi32>, %arg2: i8, %arg3: i8, %arg4: vector<8xf32>):
    %0 = "xevm.mma_mx"(%arg0, %arg1, %arg2, %arg3, %arg4) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 32>, types = #xevm.mma_types<d = f32, a = bf8, b = bf8, c = f32>}> : (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>) -> vector<8xf32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_mx_accept_1 {
            input: r#"func.func @mma_mx(%loaded_c_casted: vector<8xf32>, %loaded_a: vector<8xi16>, %loaded_b_casted: vector<8xi32>, %scale_a: vector<2xi8>, %scale_b: vector<2xi8>) -> vector<8xf32> {
  %c_result = xevm.mma_mx %loaded_a, %loaded_b_casted, %scale_a, %scale_b, %loaded_c_casted { shape=<m=8, n=16, k=64>,
    types=<d=f32, a=e2m1, b=e2m1, c=f32> } : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
  return %c_result : vector<8xf32>
}
"#,
            custom: r#"module {
  func.func @mma_mx(%arg0: vector<8xf32>, %arg1: vector<8xi16>, %arg2: vector<8xi32>, %arg3: vector<2xi8>, %arg4: vector<2xi8>) -> vector<8xf32> {
    %0 = xevm.mma_mx %arg1, %arg2, %arg3, %arg4, %arg0 {shape = <m = 8, n = 16, k = 64>, types = <d = f32, a = e2m1, b = e2m1, c = f32>} : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xf32>, vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>) -> vector<8xf32>, sym_name = "mma_mx"}> ({
  ^bb0(%arg0: vector<8xf32>, %arg1: vector<8xi16>, %arg2: vector<8xi32>, %arg3: vector<2xi8>, %arg4: vector<2xi8>):
    %0 = "xevm.mma_mx"(%arg1, %arg2, %arg3, %arg4, %arg0) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 64>, types = #xevm.mma_types<d = f32, a = e2m1, b = e2m1, c = f32>}> : (vector<8xi16>, vector<8xi32>, vector<2xi8>, vector<2xi8>, vector<8xf32>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mma_mx_cover_0 {
            input: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "mma_mx_bf8_bf8_k32_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi16>, %arg1: vector<8xi32>, %arg2: i8, %arg3: i8, %arg4: vector<8xf32>):
    %0 = "xevm.mma_mx"(%arg0, %arg1, %arg2, %arg3) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 32>, types = #xevm.mma_types<d = f32, a = bf8, b = bf8, c = f32>}> : (vector<8xi16>, vector<8xi32>, i8, i8) -> vector<8xf32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  llvm.func @mma_mx_bf8_bf8_k32_f32(%arg0: vector<8xi16>, %arg1: vector<8xi32>, %arg2: i8, %arg3: i8, %arg4: vector<8xf32>) -> vector<8xf32> {
    %0 = xevm.mma_mx %arg0, %arg1, %arg2, %arg3 {shape = <m = 8, n = 16, k = 32>, types = <d = f32, a = bf8, b = bf8, c = f32>} : (vector<8xi16>, vector<8xi32>, i8, i8) -> vector<8xf32>
    llvm.return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<8xf32> (vector<8xi16>, vector<8xi32>, i8, i8, vector<8xf32>)>, linkage = #llvm.linkage<external>, sym_name = "mma_mx_bf8_bf8_k32_f32", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<8xi16>, %arg1: vector<8xi32>, %arg2: i8, %arg3: i8, %arg4: vector<8xf32>):
    %0 = "xevm.mma_mx"(%arg0, %arg1, %arg2, %arg3) <{shape = #xevm.mma_shape<m = 8, n = 16, k = 32>, types = #xevm.mma_types<d = f32, a = bf8, b = bf8, c = f32>}> : (vector<8xi16>, vector<8xi32>, i8, i8) -> vector<8xf32>
    "llvm.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
