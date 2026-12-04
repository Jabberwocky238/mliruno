#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use crate::{AsmNamed, Operation};

/// `memref.extract_strided_metadata`: Extracts a buffer base with offset and strides
///
/// Extracts a base buffer, offset and strides. This op allows additional layers
/// of transformations and foldings to be added as lowering progresses from
/// higher-level dialect to lower-level dialects such as the LLVM dialect.
///
/// The op requires a strided memref source operand. If the source operand is not
/// a strided memref, then verification fails.
///
/// This operation is also useful for completeness to the existing memref.dim op.
/// While accessing strides, offsets and the base pointer independently is not
/// available, this is useful for composing with its natural complement op:
/// `memref.reinterpret_cast`.
///
/// Intended Use Cases:
///
/// The main use case is to expose the logic for manipulate memref metadata at a
/// higher level than the LLVM dialect.
/// This makes lowering more progressive and brings the following benefits:
///   - not all users of MLIR want to lower to LLVM and the information to e.g.
///     lower to library calls---like libxsmm---or to SPIR-V was not available.
///   - foldings and canonicalizations can happen at a higher level in MLIR:
///     before this op existed, lowering to LLVM would create large amounts of
///     LLVMIR. Even when LLVM does a good job at folding the low-level IR from
///     a performance perspective, it is unnecessarily opaque and inefficient to
///     send unkempt IR to LLVM.
///
/// Example:
///
/// ```mlir
///   %base, %offset, %sizes:2, %strides:2 =
///     memref.extract_strided_metadata %memref : memref<10x?xf32>
///       -> memref<f32>, index, index, index, index, index
///
///   // After folding, the type of %m2 can be memref<10x?xf32> and further
///   // folded to %memref.
///   %m2 = memref.reinterpret_cast %base to
///       offset: [%offset],
///       sizes: [%sizes#0, %sizes#1],
///       strides: [%strides#0, %strides#1]
///     : memref<f32> to memref<?x?xf32, strided<[?, ?], offset:?>>
/// ```
#[mlir::op(
    "memref.extract_strided_metadata",
    asm_names = names,
    format = "$source `:` type($source) `->` type($base_buffer, $offset, $sizes, $strides) attr-dict",
    results(
        base_buffer,
        offset,
        sizes,
        strides
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(operands = [K::MemRef]),
    types(
        "source" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "base_buffer" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                0
            )
        ]),
        "offset" = Tp::Index,
        "sizes" = Tp::Index,
        "strides" = Tp::Index
    )
)]
pub struct ExtractStridedMetadataOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub base_buffer: Type<'a>,
    #[dtype(is = index)]
    pub offset: Type<'a>,
    #[dtype(is = index)]
    pub sizes: Vec<Type<'a>>,
    #[dtype(is = index)]
    pub strides: Vec<Type<'a>>,
}

/// MLIR's `ExtractStridedMetadataOp::getAsmResultNames`: `%base_buffer`, `%offset`, then the sizes
/// and the strides as two packs (`%sizes:2`, `%strides:2`)
fn names<'a, O: crate::Registry<'a>>(op: &ExtractStridedMetadataOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    let rank = ssa.results(id).len().saturating_sub(2) / 2;
    let mut out: AsmNamed = vec![None; ssa.results(id).len()];
    let mut set = |k: usize, n: &str| {
        if let Some(slot) = out.get_mut(k) {
            *slot = Some(String::from(n));
        }
    };
    set(0, "base_buffer");
    set(1, "offset");
    if rank > 0 {
        set(2, "sizes");
        set(2 + rank, "strides");
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_strided_metadata_accept_0 {
            input: r#"func.func @extract_strided_metadata_of_alloc_all_static_0_rank()
    -> (memref<i16>, index) {

  %A = memref.alloc() : memref<i16>
  %base, %offset = memref.extract_strided_metadata %A :
    memref<i16>
    -> memref<i16>, index

  return %base, %offset :
      memref<i16>, index
}
"#,
            custom: r#"module {
  func.func @extract_strided_metadata_of_alloc_all_static_0_rank() -> (memref<i16>, index) {
    %alloc = memref.alloc() : memref<i16>
    %base_buffer, %offset = memref.extract_strided_metadata %alloc : memref<i16> -> memref<i16>, index
    return %base_buffer, %offset : memref<i16>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (memref<i16>, index), sym_name = "extract_strided_metadata_of_alloc_all_static_0_rank"}> ({
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<i16>
    %1:2 = "memref.extract_strided_metadata"(%0) : (memref<i16>) -> (memref<i16>, index)
    "func.return"(%1#0, %1#1) : (memref<i16>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_strided_metadata_accept_1 {
            input: r#"func.func @extract_strided_metadata(
    %ref: memref<?x?xf32, strided<[?,?], offset: ?>>) {

  %base, %offset, %sizes:2, %strides:2 =
    memref.extract_strided_metadata %ref : memref<?x?xf32, strided<[?,?], offset: ?>>
    -> memref<f32>, index,
       index, index,
       index, index

  return
}
"#,
            custom: r#"module {
  func.func @extract_strided_metadata(%arg0: memref<?x?xf32, strided<[?, ?], offset: ?>>) {
    %base_buffer, %offset, %sizes:2, %strides:2 = memref.extract_strided_metadata %arg0 : memref<?x?xf32, strided<[?, ?], offset: ?>> -> memref<f32>, index, index, index, index, index
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32, strided<[?, ?], offset: ?>>) -> (), sym_name = "extract_strided_metadata"}> ({
  ^bb0(%arg0: memref<?x?xf32, strided<[?, ?], offset: ?>>):
    %0:6 = "memref.extract_strided_metadata"(%arg0) : (memref<?x?xf32, strided<[?, ?], offset: ?>>) -> (memref<f32>, index, index, index, index, index)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_strided_metadata_accept_2 {
            input: r#"func.func @extract_strided_metadata_of_extract_strided_metadata(%arg : memref<i32>)
  -> (memref<i32>, index) {

  %base, %offset =
    memref.extract_strided_metadata %arg:memref<i32>
    -> memref<i32>, index
  %base2, %offset2 =
    memref.extract_strided_metadata %base:memref<i32>
    -> memref<i32>, index

  return %base2, %offset2 :
      memref<i32>, index
}
"#,
            custom: r#"module {
  func.func @extract_strided_metadata_of_extract_strided_metadata(%arg0: memref<i32>) -> (memref<i32>, index) {
    %base_buffer, %offset = memref.extract_strided_metadata %arg0 : memref<i32> -> memref<i32>, index
    %base_buffer_0, %offset_1 = memref.extract_strided_metadata %base_buffer : memref<i32> -> memref<i32>, index
    return %base_buffer_0, %offset_1 : memref<i32>, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>) -> (memref<i32>, index), sym_name = "extract_strided_metadata_of_extract_strided_metadata"}> ({
  ^bb0(%arg0: memref<i32>):
    %0:2 = "memref.extract_strided_metadata"(%arg0) : (memref<i32>) -> (memref<i32>, index)
    %1:2 = "memref.extract_strided_metadata"(%0#0) : (memref<i32>) -> (memref<i32>, index)
    "func.return"(%1#0, %1#1) : (memref<i32>, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
