#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;

/// `memref.alloc`: memory allocation operation
///
/// The `alloc` operation allocates a region of memory, as specified by its
/// memref type.
///
/// Example:
///
/// ```mlir
/// %0 = memref.alloc() : memref<8x64xf32, 1>
/// ```
///
/// The optional list of dimension operands are bound to the dynamic dimensions
/// specified in its memref type. In the example below, the ssa value '%d' is
/// bound to the second dimension of the memref (which is dynamic).
///
/// ```mlir
/// %0 = memref.alloc(%d) : memref<8x?xf32, 1>
/// ```
///
/// The optional list of symbol operands are bound to the symbols of the
/// memrefs affine map. In the example below, the ssa value '%s' is bound to
/// the symbol 's0' in the affine map specified in the allocs memref type.
///
/// ```mlir
/// %0 = memref.alloc()[%s] : memref<8x64xf32,
///                           affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>
/// ```
///
/// This operation returns a single ssa value of memref type, which can be used
/// by subsequent load and store operations.
///
/// The optional `alignment` attribute may be specified to ensure that the
/// region of memory that will be indexed is aligned at the specified byte
/// boundary.
///
/// ```mlir
/// %0 = memref.alloc()[%s] {alignment = 8} :
///   memref<8x64xf32, affine_map<(d0, d1)[s0] -> ((d0 + s0), d1)>, 1>
/// ```
#[mlir::op(
    "memref.alloc",
    asm_name = "alloc",
    format = "`(`$dynamicSizes`)` (`` `[` $symbolOperands^ `]`)? attr-dict `:` type($memref)",
    results(memref),
    traits(AttrSizedOperandSegments),
    effects(alloc(result = 0)),
    types(
        "dynamicSizes" = Tp::Index,
        "symbolOperands" = Tp::Index
    ),
    verifier
)]
pub struct AllocOp<'a> {
    #[slot(dynamic_sizes_ty, name = "dynamicSizes")]
    pub dynamic_sizes: Vec<ValueId>,
    #[slot(symbol_operands_ty, name = "symbolOperands")]
    pub symbol_operands: Vec<ValueId>,
    #[attr(int = "i64")]
    pub alignment: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub dynamic_sizes_ty: Type<'a>,
    #[dtype(is = index)]
    pub symbol_operands_ty: Type<'a>,
    pub memref: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for AllocOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            // a memref of no layout has no symbol
            if let (Some(sizes), Some(crate::Type::Shaped(s))) = (Some((0..v.ssa().spec(op).operands.len()).map(|k| v.ssa().operand_group(op, k).len()).collect::<alloc::vec::Vec<usize>>()), __outputs.first())
                && s.extras.is_empty()
                && let Some(n) = sizes.get(1).filter(|n| **n != 0)
            {
                return Err(format!("symbol operand count does not equal memref symbol count: expected 0, got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept alloc_accept_0 {
            input: r#"func.func @indexElementType() {
  %0 = memref.alloc() : memref<4xindex>
  return
}
"#,
            custom: r#"module {
  func.func @indexElementType() {
    %alloc = memref.alloc() : memref<4xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "indexElementType"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4xindex>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_accept_1 {
            input: r#"func.func @nestedMemref() {
  %0 = memref.alloc() : memref<1xmemref<2xf32>>
  return
}
"#,
            custom: r#"module {
  func.func @nestedMemref() {
    %alloc = memref.alloc() : memref<1xmemref<2xf32>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "nestedMemref"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xmemref<2xf32>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_accept_2 {
            input: r#"func.func @no_dealloc_skipped() {
  %alloc = memref.alloc() : memref<1024xf32>
  return
}
"#,
            custom: r#"module {
  func.func @no_dealloc_skipped() {
    %alloc = memref.alloc() : memref<1024xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_dealloc_skipped"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1024xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_cover_0 {
            input: r#"func.func @dynamicNoRank(%arg0: index) {
  %0 = memref.alloc(%arg0) : memref<?xindex>
  return
}
"#,
            custom: r#"module {
  func.func @dynamicNoRank(%arg0: index) {
    %alloc = memref.alloc(%arg0) : memref<?xindex>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "dynamicNoRank"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloc"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?xindex>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept alloc_cover_1 {
            input: r#"func.func @aligned_1d_alloc() -> memref<42xf32> {
  %0 = memref.alloc() {alignment = 8} : memref<42xf32>
  return %0 : memref<42xf32>
}
"#,
            custom: r#"module {
  func.func @aligned_1d_alloc() -> memref<42xf32> {
    %alloc = memref.alloc() {alignment = 8 : i64} : memref<42xf32>
    return %alloc : memref<42xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> memref<42xf32>, sym_name = "aligned_1d_alloc"}> ({
    %0 = "memref.alloc"() <{alignment = 8 : i64, operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<42xf32>
    "func.return"(%0) : (memref<42xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify alloc_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (index) -> (), sym_name = "dynamicNoRank"}> ({
  ^bb0(%arg0: index):
    %0 = "memref.alloc"(%arg0, %arg0) <{operandSegmentSizes = array<i32: 1, 1>}> : (index, index) -> memref<?xindex>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.alloc' op symbol operand count does not equal memref symbol count: expected 0, got 1"#,
        }
    }
}
