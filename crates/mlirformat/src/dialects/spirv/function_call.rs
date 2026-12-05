#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use crate::Attribute;

/// `spirv.FunctionCall`: Call a function.
///
/// Result Type is the type of the return value of the function. It must be
/// the same as the Return Type operand of the Function Type operand of the
/// Function operand.
///
/// Function is an OpFunction instruction.  This could be a forward
/// reference.
///
/// Argument N is the object to copy to parameter N of Function.
///
/// Note: A forward call is possible because there is no missing type
/// information: Result Type must match the Return Type of the function, and
/// the calling argument types must match the formal parameter types.
///
/// #### Example:
///
/// ```mlir
/// spirv.FunctionCall @f_void(%arg0) : (i32) ->  ()
/// %0 = spirv.FunctionCall @f_iadd(%arg0, %arg1) : (i32, i32) -> i32
/// ```
#[mlir::op(
    "spirv.FunctionCall",
    format = "$callee `(` $arguments `)` attr-dict `:` functional-type($arguments, $return_value)",
    results(return_value),
    ods("callee" = C::FlatSymbolRef),
    types(
        "arguments" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ]),
        "return_value" = Tp::Or(&[
            Tp::NoneType,
            Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(8),
                None
            ),
            Tp::Int(
                Some(16),
                None
            ),
            Tp::Int(
                Some(32),
                None
            ),
            Tp::Int(
                Some(64),
                None
            ),
            Tp::Float(FloatKind::F16),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64),
            Tp::Float(FloatKind::BF16),
            Tp::Float(FloatKind::F8E4M3FN),
            Tp::Float(FloatKind::F8E5M2),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        Some(1),
                        Some(Sign::Signless)
                    ),
                    Tp::Int(
                        Some(8),
                        None
                    ),
                    Tp::Int(
                        Some(16),
                        None
                    ),
                    Tp::Int(
                        Some(32),
                        None
                    ),
                    Tp::Int(
                        Some(64),
                        None
                    ),
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::Dialect("spirv.ptr"),
            Tp::Dialect("spirv.array"),
            Tp::Dialect("spirv.rtarray"),
            Tp::Dialect("spirv.struct"),
            Tp::Dialect("spirv.coopmatrix"),
            Tp::Dialect("spirv.matrix"),
            Tp::Dialect("spirv.sampled_image"),
            Tp::Dialect("spirv.sampler"),
            Tp::Dialect("spirv.image"),
            Tp::Dialect("spirv.arm.tensor"),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::F16),
                    Tp::Float(FloatKind::F32),
                    Tp::Float(FloatKind::F64)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ]),
            Tp::And(&[
                Tp::Vector,
                Tp::Rank(
                    Cmp::Ge,
                    1
                ),
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Float(FloatKind::BF16),
                    Tp::Float(FloatKind::F8E4M3FN),
                    Tp::Float(FloatKind::F8E5M2)
                ])),
                Tp::Or(&[
                    Tp::NumElements(
                        Cmp::Eq,
                        2
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        3
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        4
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        8
                    ),
                    Tp::NumElements(
                        Cmp::Eq,
                        16
                    )
                ])
            ])
        ])
    ),
    verifier
)]
pub struct FunctionCallOp<'a> {
    #[slot(arguments_ty)]
    pub arguments: Vec<ValueId>,
    pub callee: Attribute<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub arguments_ty: Vec<Type<'a>>,
    pub return_value: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for FunctionCallOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                let __callee = crate::Op::prop(self, "callee");

                let Some(Attribute::SymbolRef(callee)) = __callee.as_ref() else { return Ok(()) };
                let name = callee.last().map_or("", |n| n.trim_matches('"'));
                let Some(f) = v.nearest_symbol(name).filter(|f| v.ssa().name(*f) == "spirv.func") else {
                    return Err(alloc::format!("callee function '{name}' not found in nearest symbol table"));
                };
                let Some(ft) = Rules::function_type(v.ssa(), f) else { return Ok(()) };
                if ft.inputs.len() != ins.len() {
                    return Err(alloc::format!("has incorrect number of operands for callee: expected {}, but provided {}", ft.inputs.len(), ins.len()));
                }
                for (i, (want, got)) in ft.inputs.iter().zip(ins).enumerate() {
                    if !Rules::same(want, got) {
                        return Err(alloc::format!("operand type mismatch: expected operand type '{want}', but provided '{got}' for operand number {i}"));
                    }
                }
                if ft.results.len() != outs.len() {
                    return Err(alloc::format!("has incorrect number of results has for callee: expected {}, but provided {}", ft.results.len(), outs.len()));
                }
                if let (Some(want), Some(got)) = (ft.results.first(), outs.first())
                    && !Rules::same(want, got)
                {
                    return Err(alloc::format!("result type mismatch: expected '{want}', but provided '{got}'"));
                }
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept functioncall_accept_0 {
            input: r#"spirv.func @callee() "None" {
  spirv.Return
}

func.func @caller() {
  spirv.FunctionCall @callee() : () -> ()
  spirv.Return
}
"#,
            custom: r#"module {
  spirv.func @callee() "None" {
    spirv.Return
  }
  func.func @caller() {
    spirv.FunctionCall @callee() : () -> ()
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "caller"}> ({
    "spirv.FunctionCall"() <{callee = @callee}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept functioncall_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee() -> () "None" {
    spirv.Kill
  }

  spirv.func @do_not_inline_kill() -> () "None" {
    spirv.FunctionCall @callee() : () -> ()
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee() "None" {
      spirv.Kill
    }
    spirv.func @do_not_inline_kill() "None" {
      spirv.FunctionCall @callee() : () -> ()
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
      "spirv.Kill"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "do_not_inline_kill"}> ({
      "spirv.FunctionCall"() <{callee = @callee}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept functioncall_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee() "None" {
    spirv.Return
  }

  spirv.func @calling_single_block_ret_func() "None" {
    spirv.FunctionCall @callee() : () -> ()
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee() "None" {
      spirv.Return
    }
    spirv.func @calling_single_block_ret_func() "None" {
      spirv.FunctionCall @callee() : () -> ()
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "calling_single_block_ret_func"}> ({
      "spirv.FunctionCall"() <{callee = @callee}> : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify functioncall_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @f_type_mismatch(%arg0 : i32, %arg1 : i32) -> () "None" {
    spirv.FunctionCall @f_type_mismatch(%arg0) : (i32) -> ()
    spirv.Return
  }
}
"#,
            error: r#"'spirv.FunctionCall' op has incorrect number of operands for callee: expected 2, but provided 1"#,
        }
        reject_verify functioncall_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @f_foo(%arg0 : i32, %arg1 : i32) -> i32 "None" {
    %0 = spirv.FunctionCall @f_undefined(%arg0, %arg0) : (i32, i32) -> i32
    spirv.ReturnValue %0: i32
  }
}
"#,
            error: r#"'spirv.FunctionCall' op callee function 'f_undefined' not found in nearest symbol table"#,
        }
        accept functioncall_cover_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee() -> i32 "None" {
    %0 = spirv.Constant 42 : i32
    spirv.ReturnValue %0 : i32
  }

  spirv.func @calling_single_block_retval_func() -> i32 "None" {
    %0 = spirv.FunctionCall @callee() : () -> (i32)
    spirv.ReturnValue %0 : i32
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee() -> i32 "None" {
      %cst42_i32 = spirv.Constant 42 : i32
      spirv.ReturnValue %cst42_i32 : i32
    }
    spirv.func @calling_single_block_retval_func() -> i32 "None" {
      %0 = spirv.FunctionCall @callee() : () -> i32
      spirv.ReturnValue %0 : i32
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "callee"}> ({
      %1 = "spirv.Constant"() <{value = 42 : i32}> : () -> i32
      "spirv.ReturnValue"(%1) : (i32) -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> i32, sym_name = "calling_single_block_retval_func"}> ({
      %0 = "spirv.FunctionCall"() <{callee = @callee}> : () -> i32
      "spirv.ReturnValue"(%0) : (i32) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept functioncall_cover_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @callee(%cond : i1) -> () "None" {
    spirv.mlir.selection {
      spirv.BranchConditional %cond, ^then, ^merge
    ^then:
      spirv.Return
    ^merge:
      spirv.mlir.merge
    }
    spirv.Return
  }

  spirv.func @calling_selection_ret_func() "None" {
    %0 = spirv.Constant true
    spirv.FunctionCall @callee(%0) : (i1) -> ()
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.func @callee(%arg0: i1) "None" {
      spirv.mlir.selection {
        spirv.BranchConditional %arg0, ^bb1, ^bb2
      ^bb1:  // pred: ^bb0
        spirv.Return
      ^bb2:  // pred: ^bb0
        spirv.mlir.merge
      }
      spirv.Return
    }
    spirv.func @calling_selection_ret_func() "None" {
      %true = spirv.Constant true
      spirv.FunctionCall @callee(%true) : (i1) -> ()
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (i1) -> (), sym_name = "callee"}> ({
    ^bb0(%arg0: i1):
      "spirv.mlir.selection"() <{selection_control = #spirv.selection_control<None>}> ({
        "spirv.BranchConditional"(%arg0)[^bb1, ^bb2] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
      ^bb1:  // pred: ^bb0
        "spirv.Return"() : () -> ()
      ^bb2:  // pred: ^bb0
        "spirv.mlir.merge"() : () -> ()
      }) : () -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "calling_selection_ret_func"}> ({
      %0 = "spirv.Constant"() <{value = true}> : () -> i1
      "spirv.FunctionCall"(%0) <{callee = @callee}> : (i1) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept functioncall_cover_2 {
            input: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "caller"}> ({
    "spirv.FunctionCall"() <{callee = @callee, arg_attrs = []}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  spirv.func @callee() "None" {
    spirv.Return
  }
  func.func @caller() {
    spirv.FunctionCall @callee() {arg_attrs = []} : () -> ()
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "caller"}> ({
    "spirv.FunctionCall"() <{arg_attrs = [], callee = @callee}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept functioncall_cover_3 {
            input: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "caller"}> ({
    "spirv.FunctionCall"() <{callee = @callee, res_attrs = []}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  spirv.func @callee() "None" {
    spirv.Return
  }
  func.func @caller() {
    spirv.FunctionCall @callee() {res_attrs = []} : () -> ()
    spirv.Return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "callee"}> ({
    "spirv.Return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "caller"}> ({
    "spirv.FunctionCall"() <{callee = @callee, res_attrs = []}> : () -> ()
    "spirv.Return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FunctionCallOp<'a> {}

impl<'a> crate::CallOpInterface<'a> for FunctionCallOp<'a> {}
