#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.rank`: rank operation
///
/// The `memref.rank` operation takes a memref operand and returns its rank.
///
/// Example:
///
/// ```mlir
/// %0 = memref.rank %arg0 : memref<*xf32>
/// %1 = memref.rank %arg1 : memref<?x?xf32>
/// ```
#[mlir::op(
    "memref.rank",
    format = "$memref attr-dict `:` type($memref)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::Index]
    ),
    types("memref" = Tp::And(&[
        Tp::BaseMemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct RankOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept rank_accept_0 {
            input: r#"func.func @rank_of_ranked(%ranked: memref<?xi32>) {
  %rank = memref.rank %ranked : memref<?xi32>
  return
}
"#,
            custom: r#"module {
  func.func @rank_of_ranked(%arg0: memref<?xi32>) {
    %0 = memref.rank %arg0 : memref<?xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi32>) -> (), sym_name = "rank_of_ranked"}> ({
  ^bb0(%arg0: memref<?xi32>):
    %0 = "memref.rank"(%arg0) : (memref<?xi32>) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_1 {
            input: r#"func.func @rank_of_unranked(%unranked: memref<*xi32>) {
  %rank = memref.rank %unranked : memref<*xi32>
  return
}
"#,
            custom: r#"module {
  func.func @rank_of_unranked(%arg0: memref<*xi32>) {
    %0 = memref.rank %arg0 : memref<*xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xi32>) -> (), sym_name = "rank_of_unranked"}> ({
  ^bb0(%arg0: memref<*xi32>):
    %0 = "memref.rank"(%arg0) : (memref<*xi32>) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept rank_accept_2 {
            input: r#"func.func @fold_rank_memref(%arg0 : memref<?x?xf32>) -> (index) {
  %rank_0 = memref.rank %arg0 : memref<?x?xf32>

  return %rank_0 : index
}
"#,
            custom: r#"module {
  func.func @fold_rank_memref(%arg0: memref<?x?xf32>) -> index {
    %0 = memref.rank %arg0 : memref<?x?xf32>
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>) -> index, sym_name = "fold_rank_memref"}> ({
  ^bb0(%arg0: memref<?x?xf32>):
    %0 = "memref.rank"(%arg0) : (memref<?x?xf32>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
