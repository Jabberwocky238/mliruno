use super::*;
use crate::Attribute;
use alloc::format;

#[mlir::op(
    "func.call",
    format = "$callee `(` $operands `)` attr-dict `:` functional-type($operands, $results)",
    results(results),
    traits(MemRefsNormalizable),
    ods(
        "callee" = C::FlatSymbolRef,
        "no_inline" = C::Unit
    ),
    types("operands" = Tp::Not(&Tp::Token)),
    verifier
)]
pub struct Call<'a> {
    pub callee: Attribute<'a>,
    #[slot(arg_types)]
    pub operands: Vec<ValueId>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub no_inline: bool,
    pub arg_types: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for Call<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let callee = crate::Op::prop(self, "callee");
            let Some(Attribute::SymbolRef(callee)) = &callee else { return Ok(()) };
            if callee.len() != 1 || Some(v.ssa()).is_none() || __inputs.len() != v.ssa().operands(op).len() {
                return Ok(());
            }
            let name = callee[0].trim_matches('"');
            let Some(f) = v.nearest_symbol(name).filter(|f| v.ssa().name(*f) == "func.func") else {
                return Err(format!("'{name}' does not reference a valid function"));
            };
            let function_type = v.ssa().op(f).prop("function_type");
            let Some(Attribute::Type(crate::Type::Function(ft))) = &function_type else { return Ok(()) };
            if ft.inputs.len() != v.ssa().operands(op).len() {
                return Err("incorrect number of operands for callee".into());
            }
            for (i, (want, got)) in ft.inputs.iter().zip(&__inputs).enumerate() {
                if want != got {
                    return Err(format!("operand type mismatch: expected operand type '{want}', but provided '{got}' for operand number {i}"));
                }
            }
            if ft.results.len() != v.ssa().results(op).len() {
                return Err("incorrect number of results for callee".into());
            }
            if let Some(i) = ft.results.iter().zip(&__outputs).position(|(a, b)| a != b) {
                return Err(format!("result type mismatch at index {i}"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept call_accept_0 {
            input: r#"func.func @func_noop() {
  return
}

func.func @inline_into_affine_ops() {
  affine.for %i = 1 to 10 {
    func.call @func_noop() : () -> ()
  }
  return
}
"#,
            custom: r#"module {
  func.func @func_noop() {
    return
  }
  func.func @inline_into_affine_ops() {
    affine.for %arg0 = 1 to 10 {
      func.call @func_noop() : () -> ()
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_accept_1 {
            input: r#"module {
  func.func @callee() {
    return
  }
  func.func @test_serial_call() {
    acc.serial {
      func.call @callee() : () -> ()
      acc.yield
    }
    return
  }
}
"#,
            custom: r#"module {
  func.func @callee() {
    return
  }
  func.func @test_serial_call() {
    acc.serial {
      func.call @callee() : () -> ()
      acc.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "callee"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "test_serial_call"}> ({
    "acc.serial"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0>}> ({
      "func.call"() <{callee = @callee}> : () -> ()
      "acc.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_accept_2 {
            input: r#"func.func private @memref_callee(%buff : memref<4x8xf32>)

func.func @memref_call(%buff : memref<4x8xf32>) {
  func.call @memref_callee(%buff) : (memref<4x8xf32>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func private @memref_callee(memref<4x8xf32>)
  func.func @memref_call(%arg0: memref<4x8xf32>) {
    call @memref_callee(%arg0) : (memref<4x8xf32>) -> ()
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x8xf32>) -> (), sym_name = "memref_callee", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<4x8xf32>) -> (), sym_name = "memref_call"}> ({
  ^bb0(%arg0: memref<4x8xf32>):
    "func.call"(%arg0) <{callee = @memref_callee}> : (memref<4x8xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify call_reject_verify_3 {
            input: r#"func.func @testfunc(%arg0: i32) {
  return
}
func.func @invalid_call_operandtype() {
  %0 = arith.constant 0.0 : f32
  call @testfunc(%0) : (f32) -> ()
  return
}
"#,
            error: r#"'func.call' op operand type mismatch: expected operand type 'i32', but provided 'f32' for operand number 0"#,
        }
        accept call_cover_0 {
            input: r#"func.func private @opaque() -> (i32, i32)
func.func @split_handle() {
  func.call @opaque() : () -> (i32, i32)
  return
}
"#,
            custom: r#"module {
  func.func private @opaque() -> (i32, i32)
  func.func @split_handle() {
    %0:2 = call @opaque() : () -> (i32, i32)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (i32, i32), sym_name = "opaque", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "split_handle"}> ({
    %0:2 = "func.call"() <{callee = @opaque}> : () -> (i32, i32)
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_cover_1 {
            input: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop, no_inline = unit}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @func_noop() {
    return
  }
  func.func @inline_into_affine_ops() {
    affine.for %arg0 = 1 to 10 {
      func.call @func_noop() {no_inline} : () -> ()
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop, no_inline}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_cover_2 {
            input: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop, arg_attrs = []}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @func_noop() {
    return
  }
  func.func @inline_into_affine_ops() {
    affine.for %arg0 = 1 to 10 {
      func.call @func_noop() {arg_attrs = []} : () -> ()
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{arg_attrs = [], callee = @func_noop}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept call_cover_3 {
            input: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop, res_attrs = []}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @func_noop() {
    return
  }
  func.func @inline_into_affine_ops() {
    affine.for %arg0 = 1 to 10 {
      func.call @func_noop() {res_attrs = []} : () -> ()
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (1)>
#map1 = affine_map<() -> (10)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "func_noop"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "inline_into_affine_ops"}> ({
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      "func.call"() <{callee = @func_noop, res_attrs = []}> : () -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for Call<'a> {}

impl<'a> crate::CallOpInterface<'a> for Call<'a> {}
