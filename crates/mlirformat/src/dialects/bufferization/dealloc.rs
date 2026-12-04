#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `bufferization.dealloc`: deallocates the given memrefs if no alias is retained
///
/// This operation deallocates each of the given memrefs if there is no alias
/// to that memref in the list of retained memrefs and the corresponding
/// condition value is set. This condition can be used to indicate and pass on
/// ownership of memref values (or in other words, the responsibility of
/// deallocating that memref). If two memrefs alias each other, only one will be
/// deallocated to avoid double free situations.
///
/// The number of variadic `memref` operands (the memrefs to be deallocated)
/// must equal the number of variadic `condition` operands and correspond to
/// each other element-wise.
///
/// The `memref` operands must be the originally allocated memrefs, however, the
/// `retained` memref operands may be arbitrary memrefs.
///
/// This operation returns a variadic number of `updatedConditions` operands,
/// one updated condition per retained memref. An updated condition indicates
/// the ownership of the respective retained memref. It is computed as the
/// disjunction of all `conditions` operands where the corresponding to
/// `memrefs` operand aliases with the retained memref. If the retained memref
/// has no aliases among `memrefs`, the resulting updated condition is 'false'.
/// This is because all memrefs that need to be deallocated within one basic
/// block should be added to the same `bufferization.dealloc` operation at the
/// end of the block; if no aliasing memref is present, then it does not have to
/// be deallocated and thus we don't need to claim ownership. If the memrefs to
/// be deallocated are split over multiple dealloc operations (e.g., to avoid
/// aliasing checks at runtime between the `memref` operands), then the results
/// have to be manually combined using an `arith.ori` operation and all of them
/// still require the same list of `retained` memref operands unless the
/// (potentially empty) set of aliasing memrefs can be determined statically. In
/// that case, the `updatedCondition` operand can be replaced accordingly (e.g.,
/// by a canonicalizer).
///
/// Example:
/// ```mlir
/// %0:3 = bufferization.dealloc (%a0, %a1 : memref<2xf32>, memref<4xi32>)
///   if (%cond0, %cond1) retain (%r0, %r1, %r2 : memref<?xf32>, memref<f64>,
///   memref<2xi32>)
/// ```
/// Deallocation will be called on `%a0` if `%cond0` is 'true' and neither
/// `%r0`, `%r1`, or `%r2` are aliases of `%a0`. `%a1` will be deallocated when
/// `%cond1` is set to 'true' and none of `%r0`, `%r1`, `%r2`, and `%a0` are
/// aliases.
///
/// Note that this can be an expensive operation if there are many operands that
/// cannot be optimized away. The runtime cost of this operation (assuming that
/// nothing is optimized away) is `O(|memrefs|^2+|memrefs|*|retained|)`. The
/// cost in terms of memory space is `O(|memrefs|+|retained|)`. As a result, it
/// is recommended to place it carefully in the IR such that most operands can
/// be optimized away by running the `buffer-deallocation-simplification` pass.
#[mlir::op(
    "bufferization.dealloc",
    format = "(` ``(` $memrefs^ `:` type($memrefs) `)` `if` ` ` `(` $conditions `)`)? (`retain` ` ` `(` $retained^ `:` type($retained) `)`)? attr-dict",
    results(updated_conditions),
    traits(AttrSizedOperandSegments),
    types(
        "memrefs" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "conditions" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        ),
        "retained" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "updatedConditions" = Tp::Int(
            Some(1),
            Some(Sign::Signless)
        )
    )
)]
pub struct DeallocOp<'a> {
    #[slot(memrefs_ty)]
    pub memrefs: Vec<ValueId>,
    #[slot(conditions_ty)]
    pub conditions: Vec<ValueId>,
    #[slot(retained_ty)]
    pub retained: Vec<ValueId>,
    pub memrefs_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub conditions_ty: Type<'a>,
    pub retained_ty: Vec<Type<'a>>,
    #[dtype(is = i1)]
    pub updated_conditions: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dealloc_accept_0 {
            input: r#"func.func @conversion_dealloc_empty() {
  bufferization.dealloc
  return
}
"#,
            custom: r#"module {
  func.func @conversion_dealloc_empty() {
    bufferization.dealloc
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "conversion_dealloc_empty"}> ({
    "bufferization.dealloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_accept_1 {
            input: r#"func.func @conversion_dealloc_simple(%arg0: memref<2xf32>, %arg1: i1) {
  bufferization.dealloc (%arg0 : memref<2xf32>) if (%arg1)
  return
}
"#,
            custom: r#"module {
  func.func @conversion_dealloc_simple(%arg0: memref<2xf32>, %arg1: i1) {
    bufferization.dealloc (%arg0 : memref<2xf32>) if (%arg1)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2xf32>, i1) -> (), sym_name = "conversion_dealloc_simple"}> ({
  ^bb0(%arg0: memref<2xf32>, %arg1: i1):
    "bufferization.dealloc"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1, 0>}> : (memref<2xf32>, i1) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_accept_2 {
            input: r#"func.func @dealloc_erase_empty(%arg0: memref<2xi32>, %arg1: i1, %arg2: memref<2xi32>) -> i1 {
  bufferization.dealloc
  %0 = bufferization.dealloc retain (%arg0 : memref<2xi32>)
  return %0 : i1
}
"#,
            custom: r#"module {
  func.func @dealloc_erase_empty(%arg0: memref<2xi32>, %arg1: i1, %arg2: memref<2xi32>) -> i1 {
    bufferization.dealloc
    %0 = bufferization.dealloc retain (%arg0 : memref<2xi32>)
    return %0 : i1
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2xi32>, i1, memref<2xi32>) -> i1, sym_name = "dealloc_erase_empty"}> ({
  ^bb0(%arg0: memref<2xi32>, %arg1: i1, %arg2: memref<2xi32>):
    "bufferization.dealloc"() <{operandSegmentSizes = array<i32: 0, 0, 0>}> : () -> ()
    %0 = "bufferization.dealloc"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1>}> : (memref<2xi32>) -> i1
    "func.return"(%0) : (i1) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
