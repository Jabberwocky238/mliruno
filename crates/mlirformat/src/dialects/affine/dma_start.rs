#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `affine.dma_start`: affine dma start operation
///
/// The `affine.dma_start` op starts a non-blocking DMA operation that
/// transfers data from a source memref to a destination memref. The source and
/// destination memref need not be of the same dimensionality, but need to have
/// the same elemental type. The operands include the source and destination
/// memref's each followed by its indices, size of the data transfer in terms of
/// the number of elements (of the elemental type of the memref), a tag memref
/// with its indices, and optionally at the end, a stride and a
/// number_of_elements_per_stride arguments. The tag location is used by an
/// `affine.dma_wait` to check for completion. The indices of the source memref,
/// destination memref, and the tag memref have the same restrictions as any
/// affine.load/store. In particular, index for each memref dimension must be an
/// affine expression of loop induction variables and symbols.
///
/// The optional stride arguments should be of 'index' type, and specify a
/// stride for the slower memory space (memory space with a lower memory space
/// id), transferring chunks of number_of_elements_per_stride every stride until
/// %num_elements are transferred. Either both or no stride arguments should be
/// specified. The value of 'num_elements' must be a multiple of
/// 'number_of_elements_per_stride'. If the source and destination locations
/// overlap the behavior of this operation is not defined.
///
/// Example:
///
/// ```mlir
/// %num_elements = arith.constant 256
/// %idx = arith.constant 0 : index
/// %tag = memref.alloc() : memref<1xi32, 4>
/// affine.dma_start %src[%i + 3, %j], %dst[%k + 7, %l], %tag[%idx],
///   %num_elements :
///     memref<40x128xf32, 0>, memref<2x1024xf32, 1>, memref<1xi32, 2>
///
/// // If %stride and %num_elt_per_stride are specified, the DMA is expected to
/// // transfer %num_elt_per_stride elements every %stride elements apart from
/// // memory space 0 until %num_elements are transferred.
/// affine.dma_start %src[%i, %j], %dst[%k, %l], %tag[%idx], %num_elements,
///   %stride, %num_elt_per_stride : ...
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "affine.dma_start",
    custom,
    traits(MemRefsNormalizable),
    effects(custom)
)]
pub struct AffineDmaStartOp<'a> {
    #[slot(operand_ty)]
    pub operand: Vec<ValueId>,
    pub src_map: Attribute<'a>,
    pub dst_map: Attribute<'a>,
    pub tag_map: Attribute<'a>,
    pub operand_ty: Vec<Type<'a>>,
}

/// `affine.dma_start %src[..], %dst[..], %tag[..], %n[, %stride, %per] : src, dst, tag`
impl<'a> crate::Parse<'a> for AffineDmaStartOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut subs = alloc::vec::Vec::new();
        for _ in 0..3 {
            subs.push(read_sub(p)?);
            p.expect(",")?;
        }
        let rest = crate::op::values(p)?;
        if rest.len() != 1 && rest.len() != 3 {
            return p.err("expected the number of elements, and a stride and the elements per stride or neither");
        }
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let tys = crate::op::types(p)?;
        if tys.len() != 3 {
            return p.err("expected three types");
        }
        let (mut operand, mut operand_ty) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        for ((memref, map, idx), (t, key)) in subs.into_iter().zip(tys.into_iter().zip(["src_map", "dst_map", "tag_map"])) {
            operand.push(memref);
            operand_ty.push(t);
            operand_ty.extend(idx.iter().map(|_| crate::Type::Index));
            operand.extend(idx);
            dict.push(crate::op::named(key, map));
        }
        operand_ty.extend(rest.iter().map(|_| crate::Type::Index));
        operand.extend(rest);
        let mut op = AffineDmaStartOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, AffineDmaStartOp::state(AffineDmaStartOpParts { operand, operand_ty }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AffineDmaStartOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AffineDmaStartOp::parts(p.ssa(), op);
        let (mut at, mut subs, mut tys) = (0, alloc::vec::Vec::new(), alloc::vec::Vec::new());
        for m in [&self.src_map, &self.dst_map, &self.tag_map] {
            let Some(n) = arity(p, m) else { return p.generic(op) };
            let (Some(&memref), Some(t), Some(idx)) = (parts.operand.get(at), parts.operand_ty.get(at), parts.operand.get(at + 1..at + 1 + n)) else { return p.generic(op) };
            let Some(sub) = write_sub(p, m, idx) else { return p.generic(op) };
            tys.push(t.clone());
            subs.push((memref, sub));
            at += 1 + n;
        }
        let rest = &parts.operand[at.min(parts.operand.len())..];
        if rest.len() != 1 && rest.len() != 3 {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &["src_map", "dst_map", "tag_map"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        for (memref, sub) in &subs {
            p.value(*memref)?;
            write!(p, "{sub}, ")?;
        }
        p.values(rest, ", ")?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", crate::Sep(&tys, ", "))
    }
}

impl<'a> crate::MemoryEffectOpInterface<'a> for AffineDmaStartOp<'a> {
    /// `AffineDmaStartOp::getEffects` (AffineOps.cpp): a read of the source memref, a write of the destination, a read of the tag (its memref operands, in order)
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        use crate::EffectInstance as E;
        let _ = &self;
        let memrefs: alloc::vec::Vec<mlircontext::ValueId> = ssa.operands(op).iter().copied().filter(|v| matches!(ssa.value_type(*v), Type::Shaped(s) if s.kind == ShapedKind::MemRef)).collect();
        let [src, dst, tag] = memrefs[..] else { return alloc::vec::Vec::new() };
        alloc::vec![E::on(EffectKind::Read, Some(src)), E::on(EffectKind::Write, Some(dst)), E::on(EffectKind::Read, Some(tag))]
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dma_start_accept_0 {
            input: r#"func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
  %c0 = arith.constant 0 : index
  %alloc = memref.alloc() : memref<1xf32>
  %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
  affine.for %arg2 = 0 to 1 {
    affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
    affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @same_memref_source_and_tag(%arg0: index, %arg1: index) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<1xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    affine.for %arg2 = 0 to 1 {
      affine.dma_start %alloc[%arg0], %alloc_0[%arg0, %arg0], %alloc[%c0], %c0 : memref<1xf32>, memref<100x100xf32, 2>, memref<1xf32>
      affine.dma_wait %alloc[%c0], %c0 : memref<1xf32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"(%1, %arg0, %2, %arg0, %1, %0, %0) <{dst_map = #map, src_map = #map1, tag_map = #map1}> : (memref<1xf32>, index, memref<100x100xf32, 2>, index, memref<1xf32>, index, index) -> ()
      "affine.dma_wait"(%1, %0, %0) <{tag_map = #map1}> : (memref<1xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_start_accept_1 {
            input: r#"func.func @test0(%arg0 : index, %arg1 : index) {
  %0 = memref.alloc() : memref<100x100xf32>
  %1 = memref.alloc() : memref<100x100xf32, affine_map<(d0, d1) -> (d0, d1)>, 2>
  %2 = memref.alloc() : memref<1xi32>
  %c0 = arith.constant 0 : index
  %c64 = arith.constant 64 : index
  affine.for %i0 = 0 to 10 {
    affine.for %i1 = 0 to 10 {
      affine.dma_start %0[%i0, %i1], %1[%i0, %i1], %2[%c0], %c64
        : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
      affine.dma_wait %2[%c0], %c64 : memref<1xi32>
    }
  }
  return
}
"#,
            custom: r#"module {
  func.func @test0(%arg0: index, %arg1: index) {
    %alloc = memref.alloc() : memref<100x100xf32>
    %alloc_0 = memref.alloc() : memref<100x100xf32, 2>
    %alloc_1 = memref.alloc() : memref<1xi32>
    %c0 = arith.constant 0 : index
    %c64 = arith.constant 64 : index
    affine.for %arg2 = 0 to 10 {
      affine.for %arg3 = 0 to 10 {
        affine.dma_start %alloc[%arg2, %arg3], %alloc_0[%arg2, %arg3], %alloc_1[%c0], %c64 : memref<100x100xf32>, memref<100x100xf32, 2>, memref<1xi32>
        affine.dma_wait %alloc_1[%c0], %c64 : memref<1xi32>
      }
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "test0"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32>
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    %3 = "arith.constant"() <{value = 0 : index}> : () -> index
    %4 = "arith.constant"() <{value = 64 : index}> : () -> index
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
      ^bb0(%arg3: index):
        "affine.dma_start"(%0, %arg2, %arg3, %1, %arg2, %arg3, %2, %3, %4) <{dst_map = #map, src_map = #map, tag_map = #map1}> : (memref<100x100xf32>, index, index, memref<100x100xf32, 2>, index, index, memref<1xi32>, index, index) -> ()
        "affine.dma_wait"(%2, %3, %4) <{tag_map = #map1}> : (memref<1xi32>, index, index) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dma_start_accept_2 {
            input: r#"func.func @producer_consumer_with_outmost_user(%arg0 : f16) {
  %c0 = arith.constant 0 : index
  %src = memref.alloc() : memref<f16, 1>
  %dst = memref.alloc() : memref<f16>
  %tag = memref.alloc() : memref<1xi32>
  affine.for %arg1 = 4 to 6 {
    affine.for %arg2 = 0 to 1 {
      %0 = arith.addf %arg0, %arg0 : f16
      affine.store %0, %src[] : memref<f16, 1>
    }
    affine.for %arg3 = 0 to 1 {
      %0 = affine.load %src[] : memref<f16, 1>
    }
  }
  affine.dma_start %src[], %dst[], %tag[%c0], %c0 : memref<f16, 1>, memref<f16>, memref<1xi32>
  return
}
"#,
            custom: r#"module {
  func.func @producer_consumer_with_outmost_user(%arg0: f16) {
    %c0 = arith.constant 0 : index
    %alloc = memref.alloc() : memref<f16, 1>
    %alloc_0 = memref.alloc() : memref<f16>
    %alloc_1 = memref.alloc() : memref<1xi32>
    affine.for %arg1 = 4 to 6 {
      affine.for %arg2 = 0 to 1 {
        %0 = arith.addf %arg0, %arg0 : f16
        affine.store %0, %alloc[] : memref<f16, 1>
      }
      affine.for %arg2 = 0 to 1 {
        %0 = affine.load %alloc[] : memref<f16, 1>
      }
    }
    affine.dma_start %alloc[], %alloc_0[], %alloc_1[%c0], %c0 : memref<f16, 1>, memref<f16>, memref<1xi32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (1)>
#map3 = affine_map<() -> (4)>
#map4 = affine_map<() -> (6)>
#map5 = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (f16) -> (), sym_name = "producer_consumer_with_outmost_user"}> ({
  ^bb0(%arg0: f16):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f16, 1>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<f16>
    %3 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi32>
    "affine.for"() <{lowerBoundMap = #map3, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map4}> ({
    ^bb0(%arg1: index):
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg3: index):
        %5 = "arith.addf"(%arg0, %arg0) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
        "affine.store"(%5, %1) <{map = #map}> : (f16, memref<f16, 1>) -> ()
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
      ^bb0(%arg2: index):
        %4 = "affine.load"(%1) <{map = #map}> : (memref<f16, 1>) -> f16
        "affine.yield"() : () -> ()
      }) : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "affine.dma_start"(%1, %2, %3, %0, %0) <{dst_map = #map, src_map = #map, tag_map = #map5}> : (memref<f16, 1>, memref<f16>, memref<1xi32>, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify dma_start_cover_0 {
            input: r#"#map = affine_map<(d0) -> (d0, d0)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<() -> (0)>
#map3 = affine_map<() -> (1)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (), sym_name = "same_memref_source_and_tag"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<100x100xf32, 2>
    "affine.for"() <{lowerBoundMap = #map2, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map3}> ({
    ^bb0(%arg2: index):
      "affine.dma_start"() <{dst_map = #map, src_map = #map1, tag_map = #map1}> : () -> ()
      "affine.dma_wait"(%1, %0, %0) <{tag_map = #map1}> : (memref<1xf32>, index, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'affine.dma_start' op expected DMA source to be of memref type"#,
        }
    }
}
