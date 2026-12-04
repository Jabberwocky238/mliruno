#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.scalable.insert`: insert subvector into scalable vector operation
///
/// This operations takes a rank-1 fixed-length or scalable subvector and
/// inserts it within the destination scalable vector starting from the
/// position specificed by `pos`. If the source vector is scalable, the
/// insertion position will be scaled by the runtime scaling factor of the
/// source subvector.
///
/// The insertion position must be a multiple of the minimum size of the source
/// vector. For the operation to be well defined, the source vector must fit in
/// the destination vector from the specified position. Since the destination
/// vector is scalable and its runtime length is unknown, the validity of the
/// operation can't be verified nor guaranteed at compile time.
///
/// Example:
///
/// ```mlir
/// %2 = vector.scalable.insert %0, %1[8] : vector<4xf32> into vector<[16]xf32>
/// %5 = vector.scalable.insert %3, %4[0] : vector<8xf32> into vector<[4]xf32>
/// %8 = vector.scalable.insert %6, %7[0] : vector<[4]xf32> into vector<[8]xf32>
/// ```
///
/// Invalid example:
/// ```mlir
/// %2 = vector.scalable.insert %0, %1[5] : vector<4xf32> into vector<[16]xf32>
/// ```
#[mlir::op(
    "vector.scalable.insert",
    format = "$valueToStore `,` $dest `[` $pos `]` attr-dict `:` type($valueToStore) `into` type($dest)",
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
        operands = [
            K::Vector,
            K::Vector
        ],
        results = [K::Vector]
    ),
    types(
        "valueToStore" = Tp::And(&[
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
        "dest" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "result" = Tp::And(&[
            Tp::ScalableVector,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ])
    ),
    matches(
        "all of {valueToStore, dest} have same element type" = Same(
            What::Elem,
            &[
                "valueToStore",
                "dest"
            ]
        ),
        "all of {dest, result} have same type" = Same(
            What::Type,
            &[
                "dest",
                "result"
            ]
        )
    )
)]
pub struct ScalableInsertOp<'a> {
    #[slot(value_to_store_ty, name = "valueToStore")]
    pub value_to_store: ValueId,
    #[slot(result)]
    pub dest: ValueId,
    #[attr(int = "i64")]
    pub pos: Attribute<'a>,
    pub value_to_store_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept scalable_insert_accept_0 {
            input: r#"func.func @scalable_insert(%sub: vector<4xf32>, %dsv: vector<[4]xf32>) -> vector<[4]xf32> {
  %0 = vector.scalable.insert %sub, %dsv[0] : vector<4xf32> into vector<[4]xf32>
  %1 = vector.scalable.insert %sub, %0[4] : vector<4xf32> into vector<[4]xf32>
  return %1 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @scalable_insert(%arg0: vector<4xf32>, %arg1: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = vector.scalable.insert %arg0, %arg1[0] : vector<4xf32> into vector<[4]xf32>
    %1 = vector.scalable.insert %arg0, %0[4] : vector<4xf32> into vector<[4]xf32>
    return %1 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<[4]xf32>) -> vector<[4]xf32>, sym_name = "scalable_insert"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<[4]xf32>):
    %0 = "vector.scalable.insert"(%arg0, %arg1) <{pos = 0 : i64}> : (vector<4xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "vector.scalable.insert"(%arg0, %0) <{pos = 4 : i64}> : (vector<4xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "func.return"(%1) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
