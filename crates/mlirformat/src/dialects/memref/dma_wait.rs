#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::format;

/// `memref.dma_wait`: blocking DMA operation that waits for transfer completion
///
/// DmaWaitOp blocks until the completion of a DMA operation associated with the
/// tag element '%tag[%index]'. %tag is a memref, and %index has to be an index
/// with the same restrictions as any load/store index. %num_elements is the
/// number of elements associated with the DMA operation.
///
/// Example:
///
/// ```mlir
///  memref.dma_start %src[%i, %j], %dst[%k, %l], %num_elements, %tag[%index] :
///    memref<2048 x f32, affine_map<(d0) -> (d0)>, 0>,
///    memref<256 x f32, affine_map<(d0) -> (d0)>, 1>,
///    memref<1 x i32, affine_map<(d0) -> (d0)>, 2>
///  ...
///  ...
///  dma_wait %tag[%index], %num_elements : memref<1 x i32, affine_map<(d0) -> (d0)>, 2>
/// ```
#[mlir::op(
    "memref.dma_wait",
    format = "$tagMemRef `[` $tagIndices `]` `,` $numElements attr-dict `:` type($tagMemRef)",
    types(
        "tagMemRef" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "tagIndices" = Tp::Index,
        "numElements" = Tp::Index
    ),
    verifier
)]
pub struct DmaWaitOp<'a> {
    #[slot(tag_mem_ref_ty, name = "tagMemRef")]
    pub tag_mem_ref: ValueId,
    #[slot(tag_indices_ty, name = "tagIndices")]
    pub tag_indices: Vec<ValueId>,
    #[slot(num_elements_ty, name = "numElements")]
    pub num_elements: ValueId,
    pub tag_mem_ref_ty: Type<'a>,
    #[dtype(is = index)]
    pub tag_indices_ty: Type<'a>,
    #[dtype(is = index)]
    pub num_elements_ty: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for DmaWaitOp<'a> {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some((rank, n)) = crate::op::index_count_mismatch(v, op, 0, 1) {
                return Err(format!("expected tagIndices to have the same number of elements as the tagMemRef rank, expected {rank}, but got {n}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dma_wait_upstream {
            input: r#"func.func @dma_ops() {
  %c0 = arith.constant 0 : index
  %stride = arith.constant 32 : index
  %elt_per_stride = arith.constant 16 : index

  %A = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 0>
  %Ah = memref.alloc() : memref<256 x f32, affine_map<(d0) -> (d0)>, 1>
  %tag = memref.alloc() : memref<1 x f32>

  %num_elements = arith.constant 256 : index

  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0] : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  // DMA with strides
  memref.dma_start %A[%c0], %Ah[%c0], %num_elements, %tag[%c0], %stride, %elt_per_stride : memref<256 x f32>, memref<256 x f32, 1>, memref<1 x f32>
  memref.dma_wait %tag[%c0], %num_elements : memref<1 x f32>

  return
}
"#,
            custom: r#"module {
  func.func @dma_ops() {
    %c0 = arith.constant 0 : index
    %c32 = arith.constant 32 : index
    %c16 = arith.constant 16 : index
    %alloc = memref.alloc() : memref<256xf32>
    %alloc_0 = memref.alloc() : memref<256xf32, 1>
    %alloc_1 = memref.alloc() : memref<1xf32>
    %c256 = arith.constant 256 : index
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0] : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    memref.dma_start %alloc[%c0], %alloc_0[%c0], %c256, %alloc_1[%c0], %c32, %c16 : memref<256xf32>, memref<256xf32, 1>, memref<1xf32>
    memref.dma_wait %alloc_1[%c0], %c256 : memref<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "arith.constant"() <{value = 16 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %6 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%3, %0, %4, %0, %6, %5, %0) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%5, %0, %6) : (memref<1xf32>, index, index) -> ()
    "memref.dma_start"(%3, %0, %4, %0, %6, %5, %0, %1, %2) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%5, %0, %6) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dma_wait_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "dma_ops"}> ({
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 32 : index}> : () -> index
    %2 = "arith.constant"() <{value = 16 : index}> : () -> index
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32>
    %4 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<256xf32, 1>
    %5 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %6 = "arith.constant"() <{value = 256 : index}> : () -> index
    "memref.dma_start"(%3, %0, %4, %0, %6, %5, %0) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index) -> ()
    "memref.dma_wait"(%5, %6) : (memref<1xf32>, index) -> ()
    "memref.dma_start"(%3, %0, %4, %0, %6, %5, %0, %1, %2) : (memref<256xf32>, index, memref<256xf32, 1>, index, index, memref<1xf32>, index, index, index) -> ()
    "memref.dma_wait"(%5, %0, %6) : (memref<1xf32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'memref.dma_wait' op expected tagIndices to have the same number of elements as the tagMemRef rank, expected 1, but got 0"#,
        }
    }
}
