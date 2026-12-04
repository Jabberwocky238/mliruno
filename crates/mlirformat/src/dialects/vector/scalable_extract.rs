#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scalable.extract`: extract subvector from scalable vector operation
///
/// Takes rank-1 source vector and a position `pos` within the source
/// vector, and extracts a subvector starting from that position.
///
/// The extraction position must be a multiple of the minimum size of the result
/// vector. For the operation to be well defined, the destination vector must
/// fit within the source vector from the specified position. Since the source
/// vector is scalable and its runtime length is unknown, the validity of the
/// operation can't be verified nor guaranteed at compile time.
///
/// Example:
///
/// ```mlir
/// %1 = vector.scalable.extract %0[8] : vector<4xf32> from vector<[8]xf32>
/// %3 = vector.scalable.extract %2[0] : vector<[4]xf32> from vector<[8]xf32>
/// ```
///
/// Invalid example:
/// ```mlir
/// %1 = vector.scalable.extract %0[5] : vector<4xf32> from vector<[16]xf32>
/// ```
#[mlir::op(
    "vector.scalable.extract",
    format = "$source `[` $pos `]` attr-dict `:` type($result) `from` type($source)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("pos" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    kinds(
        operands = [K::Vector],
        results = [K::Vector]
    ),
    types(
        "source" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "result" = Tp::And(&[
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
    ),
    matches("all of {source, result} have same element type" = Same(
        What::Elem,
        &[
            "source",
            "result"
        ]
    ))
)]
pub struct ScalableExtractOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub source_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scalable_extract_accept_0 {
            input: r#"func.func @scalable_extract(%vec: vector<[4]xf32>) -> vector<8xf32> {
  %0 = vector.scalable.extract %vec[0] : vector<8xf32> from vector<[4]xf32>
  return %0 : vector<8xf32>
}
"#,
            custom: r#"module {
  func.func @scalable_extract(%arg0: vector<[4]xf32>) -> vector<8xf32> {
    %0 = vector.scalable.extract %arg0[0] : vector<8xf32> from vector<[4]xf32>
    return %0 : vector<8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf32>) -> vector<8xf32>, sym_name = "scalable_extract"}> ({
  ^bb0(%arg0: vector<[4]xf32>):
    %0 = "vector.scalable.extract"(%arg0) <{pos = 0 : i64}> : (vector<[4]xf32>) -> vector<8xf32>
    "func.return"(%0) : (vector<8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scalable_extract_accept_1 {
            input: r#"func.func @scalable_extract_from_non_arith_ext(%src: vector<[8]xf32>) -> vector<[4]xf32> {
  %0 = vector.scalable.extract %src[0] : vector<[4]xf32> from vector<[8]xf32>
  return %0 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @scalable_extract_from_non_arith_ext(%arg0: vector<[8]xf32>) -> vector<[4]xf32> {
    %0 = vector.scalable.extract %arg0[0] : vector<[4]xf32> from vector<[8]xf32>
    return %0 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf32>) -> vector<[4]xf32>, sym_name = "scalable_extract_from_non_arith_ext"}> ({
  ^bb0(%arg0: vector<[8]xf32>):
    %0 = "vector.scalable.extract"(%arg0) <{pos = 0 : i64}> : (vector<[8]xf32>) -> vector<[4]xf32>
    "func.return"(%0) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept scalable_extract_accept_2 {
            input: r#"func.func @scalable_extract_from_arith_ext(%src: vector<[8]xf16>) -> vector<[4]xf32> {
  %0 = arith.extf %src : vector<[8]xf16> to vector<[8]xf32>
  %1 = vector.scalable.extract %0[0] : vector<[4]xf32> from vector<[8]xf32>
  return %1 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @scalable_extract_from_arith_ext(%arg0: vector<[8]xf16>) -> vector<[4]xf32> {
    %0 = arith.extf %arg0 : vector<[8]xf16> to vector<[8]xf32>
    %1 = vector.scalable.extract %0[0] : vector<[4]xf32> from vector<[8]xf32>
    return %1 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xf16>) -> vector<[4]xf32>, sym_name = "scalable_extract_from_arith_ext"}> ({
  ^bb0(%arg0: vector<[8]xf16>):
    %0 = "arith.extf"(%arg0) : (vector<[8]xf16>) -> vector<[8]xf32>
    %1 = "vector.scalable.extract"(%0) <{pos = 0 : i64}> : (vector<[8]xf32>) -> vector<[4]xf32>
    "func.return"(%1) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
