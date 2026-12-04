#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use super::_verify::Spirv as Rules;
use alloc::string::String;
use alloc::string::ToString;

// The spirv ops of a custom form of MLIR's C++: `spirv.module` and `spirv.func`


// ---- from spirv.gen.rs ----

/// `spirv.AccessChain`: Create a pointer into a composite object.
///
/// Result Type must be an OpTypePointer. Its Type operand must be the type
/// reached by walking the Base’s type hierarchy down to the last provided
/// index in Indexes, and its Storage Class operand must be the same as the
/// Storage Class of Base.
///
/// Base must be a pointer, pointing to the base of a composite object.
///
/// Indexes walk the type hierarchy to the desired depth, potentially down
/// to scalar granularity. The first index in Indexes will select the top-
/// level member/element/component/element of the base composite. All
/// composite constituents use zero-based numbering, as described by their
/// OpType… instruction. The second index will apply similarly to that
/// result, and so on. Once any non-composite type is reached, there must be
/// no remaining (unused) indexes.
///
///  Each index in Indexes
///
/// - must be a scalar integer type,
///
/// - is treated as a signed count, and
///
/// - must be an OpConstant when indexing into a structure.
///
/// <!-- End of AutoGen section -->
///
/// #### Example:
///
/// ```mlir
/// %0 = "spirv.Constant"() { value = 1: i32} : () -> i32
/// %1 = spirv.Variable : !spirv.ptr<!spirv.struct<f32, !spirv.array<4xf32>>, Function>
/// %2 = spirv.AccessChain %1[%0] : !spirv.ptr<!spirv.struct<f32, !spirv.array<4xf32>>, Function> -> !spirv.ptr<!spirv.array<4xf32>, Function>
/// %3 = spirv.Load "Function" %2 ["Volatile"] : !spirv.array<4xf32>
/// ```
#[mlir::op(
    "spirv.AccessChain",
    format = "$base_ptr `[` $indices `]` attr-dict `:` type($base_ptr) `,` type($indices) `->` qualified(type($component_ptr))",
    results(component_ptr),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "base_ptr" = Tp::Dialect("spirv.ptr"),
        "indices" = Tp::Or(&[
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
            )
        ]),
        "component_ptr" = Tp::Dialect("spirv.ptr")
    ),
    verifier
)]
pub struct AccessChainOp<'a> {
    #[slot(base_ptr_ty)]
    pub base_ptr: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub base_ptr_ty: Type<'a>,
    pub indices_ty: Vec<Type<'a>>,
    pub component_ptr: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for AccessChainOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            if __inputs.len() != v.ssa().operands(op).len() || __outputs.len() != v.ssa().results(op).len() {
                        return Ok(());
                    }
            let (ins, outs) = (&__inputs, &__outputs);
            let Some(base) = ins.first() else { return Ok(()) };
            let bt = base.to_string();
            let Some(mut t) = bt.trim().strip_prefix("!spirv.ptr<").and_then(|b| b.strip_suffix('>')).and_then(|b| b.rsplit_once(',')).map(|(p, _)| String::from(p.trim())) else { return Ok(()) };
            let mut index = 0i64;
            for ix in v.ssa().operands(op).iter().skip(1) {
                let Some((n, elems)) = Rules::composite(&t) else {
                    return Err(alloc::format!("cannot extract from non-composite type '{t}' with index {index}"));
                };
                index = 0;
                if t.trim_start().starts_with("!spirv.struct<") {
                    match v.producer(*ix) {
                        None => return Ok(()),
                        Some(None) => return Err("index must be an integer spirv.Constant to access element of spirv.struct".into()),
                        Some(Some(p)) => match Rules::constant(v, *ix) {
                            Ok(Some(c)) => index = c,
                            Ok(None) => return Ok(()),
                            Err(()) => return Err(alloc::format!("index must be an integer spirv.Constant to access element of spirv.struct, but provided {}", p.name)),
                        },
                    }
                    if index < 0 || n.is_some_and(|n| index as usize >= n) {
                        return Err(alloc::format!("index {index} out of bounds for '{t}'"));
                    }
                }
                let Some(e) = Rules::member(&elems, usize::try_from(index).unwrap_or(0)) else { return Ok(()) };
                t = e.clone();
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept accesschain_accept_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
  spirv.func @access_chain() -> () "None" {
    %0 = spirv.Constant 1: i32
    %1 = spirv.mlir.addressof @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>
    %2 = spirv.AccessChain %1[%0, %0] : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Input>, i32, i32 -> !spirv.ptr<f32, Input>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
    spirv.func @access_chain() "None" {
      %cst1_i32 = spirv.Constant 1 : i32
      %var1_addr = spirv.mlir.addressof @var1 : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
      %0 = spirv.AccessChain %var1_addr[%cst1_i32, %cst1_i32] : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>, i32, i32 -> !spirv.ptr<f32, Input>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "var1", type = !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "access_chain"}> ({
      %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
      %1 = "spirv.mlir.addressof"() <{variable = @var1}> : () -> !spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>
      %2 = "spirv.AccessChain"(%1, %0, %0) : (!spirv.ptr<!spirv.struct<(f32, !spirv.array<4 x f32>)>, Input>, i32, i32) -> !spirv.ptr<f32, Input>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept accesschain_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.GlobalVariable @globalInvocationID built_in("GlobalInvocationId") : !spirv.ptr<vector<3xi32>, Input>
  spirv.func @foo() "None" {
    %0 = spirv.mlir.addressof @globalInvocationID : !spirv.ptr<vector<3xi32>, Input>
    %1 = spirv.Constant 0: i32
    %2 = spirv.AccessChain %0[%1] : !spirv.ptr<vector<3xi32>, Input>, i32 -> !spirv.ptr<i32, Input>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.GlobalVariable @globalInvocationID built_in("GlobalInvocationId") : !spirv.ptr<vector<3xi32>, Input>
    spirv.func @foo() "None" {
      %globalInvocationID_addr = spirv.mlir.addressof @globalInvocationID : !spirv.ptr<vector<3xi32>, Input>
      %cst0_i32 = spirv.Constant 0 : i32
      %0 = spirv.AccessChain %globalInvocationID_addr[%cst0_i32] : !spirv.ptr<vector<3xi32>, Input>, i32 -> !spirv.ptr<i32, Input>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.GlobalVariable"() <{built_in = "GlobalInvocationId", sym_name = "globalInvocationID", type = !spirv.ptr<vector<3xi32>, Input>}> : () -> ()
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "foo"}> ({
      %0 = "spirv.mlir.addressof"() <{variable = @globalInvocationID}> : () -> !spirv.ptr<vector<3xi32>, Input>
      %1 = "spirv.Constant"() <{value = 0 : i32}> : () -> i32
      %2 = "spirv.AccessChain"(%0, %1) : (!spirv.ptr<vector<3xi32>, Input>, i32) -> !spirv.ptr<i32, Input>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept accesschain_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], [SPV_KHR_storage_buffer_storage_class]> {
  spirv.func @array_stride(%arg0 : !spirv.ptr<!spirv.array<4x!spirv.array<4xf32, stride=4>, stride=128>, StorageBuffer>, %arg1 : i32, %arg2 : i32) "None" {
    %2 = spirv.AccessChain %arg0[%arg1, %arg2] : !spirv.ptr<!spirv.array<4x!spirv.array<4xf32, stride=4>, stride=128>, StorageBuffer>, i32, i32 -> !spirv.ptr<f32, StorageBuffer>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], [SPV_KHR_storage_buffer_storage_class]> {
    spirv.func @array_stride(%arg0: !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32, stride=4>, stride=128>, StorageBuffer>, %arg1: i32, %arg2: i32) "None" {
      %0 = spirv.AccessChain %arg0[%arg1, %arg2] : !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32, stride=4>, stride=128>, StorageBuffer>, i32, i32 -> !spirv.ptr<f32, StorageBuffer>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], [SPV_KHR_storage_buffer_storage_class]>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32, stride=4>, stride=128>, StorageBuffer>, i32, i32) -> (), sym_name = "array_stride"}> ({
    ^bb0(%arg0: !spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32, stride=4>, stride=128>, StorageBuffer>, %arg1: i32, %arg2: i32):
      %0 = "spirv.AccessChain"(%arg0, %arg1, %arg2) : (!spirv.ptr<!spirv.array<4 x !spirv.array<4 x f32, stride=4>, stride=128>, StorageBuffer>, i32, i32) -> !spirv.ptr<f32, StorageBuffer>
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify accesschain_reject_verify_3 {
            input: r#"func.func @access_chain_non_composite() -> () {
  %0 = spirv.Constant 1: i32
  %1 = spirv.Variable : !spirv.ptr<f32, Function>
  %2 = spirv.AccessChain %1[%0] : !spirv.ptr<f32, Function>, i32 -> !spirv.ptr<f32, Function>
  return
}
"#,
            error: r#"'spirv.AccessChain' op cannot extract from non-composite type 'f32' with index 0"#,
        }
        reject_verify accesschain_reject_verify_4 {
            input: r#"func.func @access_chain_invalid_index_2(%index0 : i32) -> () {
  %0 = spirv.Variable : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Function>
  %1 = spirv.AccessChain %0[%index0, %index0] : !spirv.ptr<!spirv.struct<(f32, !spirv.array<4xf32>)>, Function>, i32, i32 -> !spirv.ptr<f32, Function>
  return
}
"#,
            error: r#"'spirv.AccessChain' op index must be an integer spirv.Constant to access element of spirv.struct"#,
        }
        accept accesschain_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "access_chain_non_composite"}> ({
    %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %1 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
    %2 = "spirv.AccessChain"(%1) : (!spirv.ptr<f32, Function>) -> !spirv.ptr<f32, Function>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @access_chain_non_composite() {
    %cst1_i32 = spirv.Constant 1 : i32
    %0 = spirv.Variable : !spirv.ptr<f32, Function>
    %1 = spirv.AccessChain %0[] : !spirv.ptr<f32, Function>,  -> !spirv.ptr<f32, Function>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "access_chain_non_composite"}> ({
    %0 = "spirv.Constant"() <{value = 1 : i32}> : () -> i32
    %1 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
    %2 = "spirv.AccessChain"(%1) : (!spirv.ptr<f32, Function>) -> !spirv.ptr<f32, Function>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for AccessChainOp<'a> {}
