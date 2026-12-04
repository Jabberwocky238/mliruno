#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.type_cast`: type_cast op converts a scalar memref to a vector memref
///
/// Performs a conversion from a memref with scalar element to a memref with a
/// *single* vector element, copying the shape of the memref to the vector. This
/// is the minimal viable operation that is required to makeke
/// super-vectorization operational. It can be seen as a special case of the
/// `view` operation but scoped in the super-vectorization context.
///
/// Example:
///
/// ```mlir
/// %A  = memref.alloc() : memref<5x4x3xf32>
/// %VA = vector.type_cast %A : memref<5x4x3xf32> to memref<vector<5x4x3xf32>>
/// ```
#[mlir::op(
    "vector.type_cast",
    format = "$memref attr-dict `:` type($memref) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    ),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token)),
            Tp::StaticShape
        ]),
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct TypeCastOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    pub memref_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept type_cast_accept_0 {
            input: r#"func.func @type_cast_f32(%arg0: memref<8x8x8xf32>) -> memref<vector<8x8x8xf32>> {
  %0 = vector.type_cast %arg0: memref<8x8x8xf32> to memref<vector<8x8x8xf32>>
  return %0 : memref<vector<8x8x8xf32>>
}
"#,
            custom: r#"module {
  func.func @type_cast_f32(%arg0: memref<8x8x8xf32>) -> memref<vector<8x8x8xf32>> {
    %0 = vector.type_cast %arg0 : memref<8x8x8xf32> to memref<vector<8x8x8xf32>>
    return %0 : memref<vector<8x8x8xf32>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x8x8xf32>) -> memref<vector<8x8x8xf32>>, sym_name = "type_cast_f32"}> ({
  ^bb0(%arg0: memref<8x8x8xf32>):
    %0 = "vector.type_cast"(%arg0) : (memref<8x8x8xf32>) -> memref<vector<8x8x8xf32>>
    "func.return"(%0) : (memref<vector<8x8x8xf32>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept type_cast_accept_1 {
            input: r#"func.func @type_cast_index(%arg0: memref<8x8x8xindex>) -> memref<vector<8x8x8xindex>> {
  %0 = vector.type_cast %arg0: memref<8x8x8xindex> to memref<vector<8x8x8xindex>>
  return %0 : memref<vector<8x8x8xindex>>
}
"#,
            custom: r#"module {
  func.func @type_cast_index(%arg0: memref<8x8x8xindex>) -> memref<vector<8x8x8xindex>> {
    %0 = vector.type_cast %arg0 : memref<8x8x8xindex> to memref<vector<8x8x8xindex>>
    return %0 : memref<vector<8x8x8xindex>>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x8x8xindex>) -> memref<vector<8x8x8xindex>>, sym_name = "type_cast_index"}> ({
  ^bb0(%arg0: memref<8x8x8xindex>):
    %0 = "vector.type_cast"(%arg0) : (memref<8x8x8xindex>) -> memref<vector<8x8x8xindex>>
    "func.return"(%0) : (memref<vector<8x8x8xindex>>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept type_cast_accept_2 {
            input: r#"func.func @type_cast_non_zero_addrspace(%arg0: memref<8x8x8xf32, 3>) -> memref<vector<8x8x8xf32>, 3> {
  %0 = vector.type_cast %arg0: memref<8x8x8xf32, 3> to memref<vector<8x8x8xf32>, 3>
  return %0 : memref<vector<8x8x8xf32>, 3>
}
"#,
            custom: r#"module {
  func.func @type_cast_non_zero_addrspace(%arg0: memref<8x8x8xf32, 3>) -> memref<vector<8x8x8xf32>, 3> {
    %0 = vector.type_cast %arg0 : memref<8x8x8xf32, 3> to memref<vector<8x8x8xf32>, 3>
    return %0 : memref<vector<8x8x8xf32>, 3>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<8x8x8xf32, 3>) -> memref<vector<8x8x8xf32>, 3>, sym_name = "type_cast_non_zero_addrspace"}> ({
  ^bb0(%arg0: memref<8x8x8xf32, 3>):
    %0 = "vector.type_cast"(%arg0) : (memref<8x8x8xf32, 3>) -> memref<vector<8x8x8xf32>, 3>
    "func.return"(%0) : (memref<vector<8x8x8xf32>, 3>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
