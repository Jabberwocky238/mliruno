#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.dealloc`: memory deallocation operation
///
/// The `dealloc` operation frees the region of memory referenced by a memref
/// which was originally created by the `alloc` operation.
/// The `dealloc` operation should not be called on memrefs which alias an
/// alloc'd memref (e.g. memrefs returned by `view` operations).
///
/// Example:
///
/// ```mlir
/// %0 = memref.alloc() : memref<8x64xf32, affine_map<(d0, d1) -> (d0, d1)>, 1>
/// memref.dealloc %0 : memref<8x64xf32,  affine_map<(d0, d1) -> (d0, d1)>, 1>
/// ```
#[mlir::op(
    "memref.dealloc",
    format = "$memref attr-dict `:` type($memref)",
    traits(MemRefsNormalizable),
    effects(free(operand = 0)),
    kinds(operands = [K::MemRef]),
    types("memref" = Tp::And(&[
        Tp::BaseMemRef,
        Tp::Elem(&Tp::Not(&Tp::Token))
    ]))
)]
pub struct DeallocOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dealloc_accept_0 {
            input: r#"func.func @dealloc(%arg0: memref<f32>) {
  memref.dealloc %arg0 : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @dealloc(%arg0: memref<f32>) {
    memref.dealloc %arg0 : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "dealloc"}> ({
  ^bb0(%arg0: memref<f32>):
    "memref.dealloc"(%arg0) : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_accept_1 {
            input: r#"func.func @zero_d_dealloc(%arg0: memref<f32>) {

  memref.dealloc %arg0 : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @zero_d_dealloc(%arg0: memref<f32>) {
    memref.dealloc %arg0 : memref<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "zero_d_dealloc"}> ({
  ^bb0(%arg0: memref<f32>):
    "memref.dealloc"(%arg0) : (memref<f32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dealloc_accept_2 {
            input: r#"func.func @unranked_dealloc(%arg0: memref<*xf32>) {
  memref.dealloc %arg0 : memref<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @unranked_dealloc(%arg0: memref<*xf32>) {
    memref.dealloc %arg0 : memref<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "unranked_dealloc"}> ({
  ^bb0(%arg0: memref<*xf32>):
    "memref.dealloc"(%arg0) : (memref<*xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
