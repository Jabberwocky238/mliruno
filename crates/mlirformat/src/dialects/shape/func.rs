#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.func`: Shape function
///
/// An operation with a name containing a single `SSACFG` region which
/// represents a shape transfer function or helper function for shape transfer
/// function.
///
/// Generic form only (custom C++ syntax).
#[mlir::op("shape.func", default_dialect = "shape", traits(AffineScope, AutomaticAllocationScope, IsIsolatedFromAbove), ods("sym_name" = C::Str, "function_type" = C::Type(Some(TypeOf::Function)), "sym_visibility" = C::Str))]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub body: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_hand {
            input: r#"shape.function_library @shape_lib {
  func @same_result_shape(%arg: !shape.value_shape) -> !shape.shape {
    %0 = shape_of %arg : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.same_operand_result_type = @same_result_shape
}
"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape", sym_visibility = "private"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  shape.function_library @shape_lib {
    func private @same_result_shape(%arg0: !shape.value_shape) -> !shape.shape {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.same_operand_result_type = @same_result_shape}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.same_operand_result_type = @same_result_shape}, sym_name = "shape_lib"}> ({
    "shape.func"() <{function_type = (!shape.value_shape) -> !shape.shape, sym_name = "same_result_shape", sym_visibility = "private"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"shape.function_library @lib {
  func @f(%a: !shape.value_shape {sh.x}) -> (!shape.shape {sh.y}) {
    %0 = shape_of %a : !shape.value_shape -> !shape.shape
    return %0 : !shape.shape
  }
} mapping {
  test.op = @f
}
"#,
            custom: r#"module {
  shape.function_library @lib {
    func @f(%arg0: !shape.value_shape {sh.x}) -> (!shape.shape {sh.y}) {
      %0 = shape_of %arg0 : !shape.value_shape -> !shape.shape
      return %0 : !shape.shape
    }
  } mapping {test.op = @f}
}

"#,
            generic: r#""builtin.module"() ({
  "shape.function_library"() <{mapping = {test.op = @f}, sym_name = "lib"}> ({
    "shape.func"() <{arg_attrs = [{sh.x}], function_type = (!shape.value_shape) -> !shape.shape, res_attrs = [{sh.y}], sym_name = "f"}> ({
    ^bb0(%arg0: !shape.value_shape):
      %0 = "shape.shape_of"(%arg0) : (!shape.value_shape) -> !shape.shape
      "shape.return"(%0) : (!shape.shape) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
