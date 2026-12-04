#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shard.grid_shape`: Get the shape of the grid.
#[mlir::op(
    "shard.grid_shape",
    asm_name = "grid_shape",
    format = "$grid (`axes` `=` $axes^)? attr-dict `:` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "grid" = C::FlatSymbolRef,
        "axes" = C::DenseArray {
            elem: Elem::Int(16),
            order: None,
            min: None
        }
    ),
    types("result" = Tp::Index)
)]
pub struct GridShapeOp<'a> {
    pub grid: Attribute<'a>,
    #[attr(dense = "i16", default = "{}")]
    pub axes: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub result: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept grid_shape_accept_0 {
            input: r#"shard.grid @grid0(shape = 4x?x2)

func.func private @grid_to_inline() -> (index, index) {
  %0:2 = shard.grid_shape @grid0 axes = [2, 1] : index, index
  return %0#0, %0#1 : index, index
}
func.func @main() -> (index, index) {
  %0:2 = func.call @grid_to_inline() : () -> (index, index)
  return %0#0, %0#1 : index, index
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 4x?x2)
  func.func private @grid_to_inline() -> (index, index) {
    %grid_shape:2 = shard.grid_shape @grid0 axes = [2, 1] : index, index
    return %grid_shape#0, %grid_shape#1 : index, index
  }
  func.func @main() -> (index, index) {
    %0:2 = call @grid_to_inline() : () -> (index, index)
    return %0#0, %0#1 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4, -9223372036854775808, 2>, sym_name = "grid0"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "grid_to_inline", sym_visibility = "private"}> ({
    %1:2 = "shard.grid_shape"() <{axes = array<i16: 2, 1>, grid = @grid0}> : () -> (index, index)
    "func.return"(%1#0, %1#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "main"}> ({
    %0:2 = "func.call"() <{callee = @grid_to_inline}> : () -> (index, index)
    "func.return"(%0#0, %0#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept grid_shape_accept_1 {
            input: r#"shard.grid @grid0(shape = 4x?x2)
shard.grid @grid1(shape = 2x3)

func.func @grid_shape_op_folding() -> (index, index) {
  %0:2 = shard.grid_shape @grid0 axes = [2, 1] : index, index
  return %0#0, %0#1 : index, index
}

func.func @grid_shape_op_folding_all_axes_static_grid() -> (index, index) {
  %0:2 = shard.grid_shape @grid1 : index, index
  return %0#0, %0#1 : index, index
}
"#,
            custom: r#"module {
  shard.grid @grid0(shape = 4x?x2)
  shard.grid @grid1(shape = 2x3)
  func.func @grid_shape_op_folding() -> (index, index) {
    %grid_shape:2 = shard.grid_shape @grid0 axes = [2, 1] : index, index
    return %grid_shape#0, %grid_shape#1 : index, index
  }
  func.func @grid_shape_op_folding_all_axes_static_grid() -> (index, index) {
    %grid_shape:2 = shard.grid_shape @grid1 : index, index
    return %grid_shape#0, %grid_shape#1 : index, index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "shard.grid"() <{shape = array<i64: 4, -9223372036854775808, 2>, sym_name = "grid0"}> : () -> ()
  "shard.grid"() <{shape = array<i64: 2, 3>, sym_name = "grid1"}> : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "grid_shape_op_folding"}> ({
    %1:2 = "shard.grid_shape"() <{axes = array<i16: 2, 1>, grid = @grid0}> : () -> (index, index)
    "func.return"(%1#0, %1#1) : (index, index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (index, index), sym_name = "grid_shape_op_folding_all_axes_static_grid"}> ({
    %0:2 = "shard.grid_shape"() <{axes = array<i16>, grid = @grid1}> : () -> (index, index)
    "func.return"(%0#0, %0#1) : (index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
