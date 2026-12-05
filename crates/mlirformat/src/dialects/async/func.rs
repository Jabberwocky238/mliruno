#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `async.func`: async function operation
///
/// An async function is like a normal function, but supports non-blocking
/// await. Internally, async function is lowered to the LLVM coroutinue with
/// async runtime intrinsic. It can return an async token and/or async values.
/// The token represents the execution state of async function and can be used
/// when users want to express dependencies on some side effects, e.g.,
/// the token becomes available once every thing in the func body is executed.
///
/// Example:
///
/// ```mlir
/// // Async function can't return void, it always must be some async thing.
/// async.func @async.0() -> !async.token {
///   return
/// }
///
/// // Function returns only async value.
/// async.func @async.1() -> !async.value<i32> {
///   %0 = arith.constant 42 : i32
///   return %0 : i32
/// }
///
/// // Implicit token can be added to return types.
/// async.func @async.2() -> !async.token, !async.value<i32> {
///   %0 = arith.constant 42 : i32
///   return %0 : i32
/// }
/// ```
///
/// Its custom form a function's (`function_interface_impl`).
#[mlir::op(
    "async.func",
    custom,
    verifier,
    default_dialect = "async",
    traits(IsIsolatedFromAbove),
    ods(
        "sym_name" = C::Str,
        "function_type" = C::Type(Some(TypeOf::Function)),
        "sym_visibility" = C::Str
    ),
    types("function_type" = Tp::Function)
)]
pub struct FuncOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    pub function_type: Attribute<'a>,
    pub sym_visibility: Option<Attribute<'a>>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub body: RegionId,
}

impl<'a> crate::Parse<'a> for FuncOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        crate::op::parse_func::<FuncOp<'a>, O>(p, None, &[], &mut crate::op::NoExtra)
    }
}

impl<'a> crate::Print<'a> for FuncOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        crate::op::print_func(self, op, p, None, &[], &[], |_| Ok(()))
    }
}

impl<'a> crate::VerifyOp<'a> for FuncOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let function_type = crate::Op::prop(self, "function_type");
            let Some(crate::Attribute::Type(crate::Type::Function(f))) = &function_type else { return Ok(()) };
            if f.results.is_empty() {
                return Err("result is expected to be at least of size 1, but got 0".into());
            }
            if let Some(t) = f.results.iter().find(|t| !super::Rules::token(t) && super::Rules::value_of(t).is_none()) {
                return Err(alloc::format!("result type must be async value type or async token type, but got '{t}'"));
            }
            if let Some(k) = f.results.iter().skip(1).position(super::Rules::token) {
                return Err(alloc::format!(" results' (optional) async token type is expected to appear as the 1st return value, but got {}", k + 2));
            }
            // the values its `async.return`s give: the results' value types, its token left out
            let want: alloc::vec::Vec<alloc::string::String> = f.results.iter().filter_map(super::Rules::value_of).collect();
            if let Some(&body) = ssa.regions(op).first() {
                for b in ssa.blocks(body) {
                    if let Some(ret) = ssa.last_op(*b).filter(|r| ssa.name(*r) == "async.return") {
                        let got: alloc::vec::Vec<alloc::string::String> = ssa.operands(ret).iter().map(|v| alloc::string::ToString::to_string(ssa.value_type(*v))).collect();
                        if got != want {
                            return Err("'async.return' op operand types do not match the types returned from the parent FuncOp".into());
                        }
                    }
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
        accept func_accept_0 {
            input: r#"async.func @async_func_empty() -> !async.token {
  return
}
"#,
            custom: r#"module {
  async.func @async_func_empty() -> !async.token {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_empty"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"async.func @async_func_await(%arg0: f32, %arg1: !async.value<f32>)
              -> !async.token {
  %0 = async.await %arg1 : !async.value<f32>
  return
}
"#,
            custom: r#"module {
  async.func @async_func_await(%arg0: f32, %arg1: !async.value<f32>) -> !async.token {
    %0 = await %arg1 : !async.value<f32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = (f32, !async.value<f32>) -> !async.token, sym_name = "async_func_await"}> ({
  ^bb0(%arg0: f32, %arg1: !async.value<f32>):
    %0 = "async.await"(%arg1) : (!async.value<f32>) -> f32
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"async.func @execute_in_async_func(%arg0: f32, %arg1: memref<1xf32>)
             -> !async.token {
  %token = async.execute {
    %c0 = arith.constant 0 : index
    memref.store %arg0, %arg1[%c0] : memref<1xf32>
    async.yield
  }
  async.await %token : !async.token
  return
}
"#,
            custom: r#"module {
  async.func @execute_in_async_func(%arg0: f32, %arg1: memref<1xf32>) -> !async.token {
    %token = execute {
      %c0 = arith.constant 0 : index
      memref.store %arg0, %arg1[%c0] : memref<1xf32>
      async.yield
    }
    await %token : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = (f32, memref<1xf32>) -> !async.token, sym_name = "execute_in_async_func"}> ({
  ^bb0(%arg0: f32, %arg1: memref<1xf32>):
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %1 = "arith.constant"() <{value = 0 : index}> : () -> index
      "memref.store"(%arg0, %arg1, %1) : (f32, memref<1xf32>, index) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify func_reject_verify_3 {
            input: r#"async.func @wrong_async_func_void_result_type(%arg0: f32) {
  return
}
"#,
            error: r#"'async.func' op result is expected to be at least of size 1, but got 0"#,
        }
        reject_verify func_reject_verify_4 {
            input: r#"async.func @wrong_async_func_result_type(%arg0: f32) -> f32 {
  return %arg0 : f32
}
"#,
            error: r#"'async.func' op result type must be async value type or async token type, but got 'f32'"#,
        }
        accept func_cover_0 {
            input: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_empty", arg_attrs = []}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  async.func @async_func_empty() -> !async.token {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{arg_attrs = [], function_type = () -> !async.token, sym_name = "async_func_empty"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_empty", sym_visibility = "private"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  async.func private @async_func_empty() -> !async.token {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, sym_name = "async_func_empty", sym_visibility = "private"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_variant_hand_cover_0 {
            input: r#"async.func @f() -> (!async.token {as.x}) {
  async.return
}
"#,
            custom: r#"module {
  async.func @f() -> (!async.token {as.x}) {
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "async.func"() <{function_type = () -> !async.token, res_attrs = [{as.x}], sym_name = "f"}> ({
    "async.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for FuncOp<'a> {
    /// A function without a body (FunctionOpInterface's `isDeclaration`, `isExternal`)
    fn is_declaration<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> bool {
        ssa.regions(op).first().is_none_or(|r| ssa.blocks(*r).is_empty())
    }
}

impl<'a> crate::ArgAndResultAttrsOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::CallableOpInterface<'a> for FuncOp<'a> {}

impl<'a> crate::FunctionOpInterface<'a> for FuncOp<'a> {}
