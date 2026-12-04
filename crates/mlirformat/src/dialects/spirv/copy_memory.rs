#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Spirv as Rules;
use super::_verify::bare;

/// `spirv.CopyMemory  "Function" %t,  "Function" %s ["Volatile"],  ["Aligned", 4] : f32`
/// (MemoryOps.cpp), MLIR's spacing kept
#[mlir::op(
    "spirv.CopyMemory",
    custom,
    ods(
        "memory_access" = C::Dialect("spirv.memory_access"),
        "source_memory_access" = C::Dialect("spirv.memory_access")
    ),
    types(
        "target" = Tp::Dialect("spirv.ptr"),
        "source" = Tp::Dialect("spirv.ptr")
    ),
    verifier
)]
pub struct CopyMemoryOp<'a> {
    #[slot(target_ty)]
    pub target: crate::ValueId,
    #[slot(source_ty)]
    pub source: crate::ValueId,
    #[attr(dialect = "spirv.memory_access")]
    pub memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub alignment: Option<Attribute<'a>>,
    #[attr(dialect = "spirv.memory_access")]
    pub source_memory_access: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub source_alignment: Option<Attribute<'a>>,
    pub target_ty: crate::Type<'a>,
    pub source_ty: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for CopyMemoryOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Some((target_class, pointee)), Some((source_class, _))) = (pointer(&self.target_ty), pointer(&self.source_ty)) else { return self.print_generic(p) };
        let Some(first) = memory_access_text(&self.memory_access, &self.alignment) else { return self.print_generic(p) };
        // (MLIR's printSourceMemoryAccessAttribute: the target's where the source has none, its
        // alignment too, as mlir-opt writes it; read back, it is the source's)
        let source_access = self.source_memory_access.clone().or_else(|| self.memory_access.clone());
        let aligned = source_access.as_ref().is_some_and(|a| alloc::format!("{a}").contains("Aligned"));
        let source_alignment = self.source_alignment.clone().or_else(|| self.alignment.clone().filter(|_| aligned));
        let Some(second) = memory_access_text(&source_access, &source_alignment) else { return self.print_generic(p) };
        p.op_name(Self::spec().name)?;
        write!(p, "  \"{target_class}\" ")?;
        p.value(self.target)?;
        write!(p, ",  \"{source_class}\" ")?;
        p.value(self.source)?;
        write!(p, "{first}, {second}")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {pointee}")
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for CopyMemoryOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for CopyMemoryOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let target_class = p.string()?;
        let target = p.value()?;
        p.expect(",")?;
        let source_class = p.string()?;
        let source = p.value()?;
        let read = memory_access;
        let (memory_access, alignment) = read(p)?;
        let (source_memory_access, source_alignment) = if p.eat(",") { read(p)? } else { (None, None) };
        let mut attrs = p.opt_dict()?;
        p.expect(":")?;
        let pointee = p.ty()?;
        attrs.extend(p.opt_dict()?);
        let (Some(target_ty), Some(source_ty)) = (pointer_to(&pointee, &target_class), pointer_to(&pointee, &source_class)) else { return p.err("no pointer of the storage class") };
        let (__target, __source, __memory_access, __alignment, __source_memory_access, __source_alignment, __target_ty, __source_ty, __attrs, __loc,) = (target, source, memory_access, alignment, source_memory_access, source_alignment, target_ty, source_ty, attrs, p.opt_loc()?,);
        let op = CopyMemoryOp { memory_access: __memory_access, alignment: __alignment, source_memory_access: __source_memory_access, source_alignment: __source_alignment, target_ty: __target_ty, source_ty: __source_ty, ..Default::default() };
        let state = CopyMemoryOp::state(CopyMemoryOpParts { target: __target, source: __source, __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for CopyMemoryOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __outputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().results(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len() && __outputs.len() == v.ssa().results(op).len();
            let (ins, outs) = (&__inputs, &__outputs);
            if typed {
                if let [a, b] = ins.as_slice()
                    && let (Some((pa, _)), Some((pb, _))) = (Rules::ptr_parts(a), Rules::ptr_parts(b))
                    && bare(&pa) != bare(&pb)
                {
                    return Err("both operands must be pointers to the same type".into());
                }
                Rules::memory_access(op, "memory_access", "alignment")?;
                Rules::memory_access(op, "source_memory_access", "source_alignment")?;
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept copymemory_accept_0 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @copy_memory_simple() "None" {
    %0 = spirv.Variable : !spirv.ptr<f32, Function>
    %1 = spirv.Variable : !spirv.ptr<f32, Function>
    spirv.CopyMemory "Function" %0, "Function" %1 : f32
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @copy_memory_simple() "None" {
      %0 = spirv.Variable : !spirv.ptr<f32, Function>
      %1 = spirv.Variable : !spirv.ptr<f32, Function>
      spirv.CopyMemory  "Function" %0,  "Function" %1,  : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "copy_memory_simple"}> ({
      %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      %1 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      "spirv.CopyMemory"(%0, %1) : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept copymemory_accept_1 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.func @copy_memory_different_storage_classes(%in : !spirv.ptr<!spirv.array<4xf32>, Input>, %out : !spirv.ptr<!spirv.array<4xf32>, Output>) "None" {
    spirv.CopyMemory "Output" %out, "Input" %in : !spirv.array<4xf32>
    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.func @copy_memory_different_storage_classes(%arg0: !spirv.ptr<!spirv.array<4 x f32>, Input>, %arg1: !spirv.ptr<!spirv.array<4 x f32>, Output>) "None" {
      spirv.CopyMemory  "Output" %arg1,  "Input" %arg0,  : !spirv.array<4 x f32>
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = (!spirv.ptr<!spirv.array<4 x f32>, Input>, !spirv.ptr<!spirv.array<4 x f32>, Output>) -> (), sym_name = "copy_memory_different_storage_classes"}> ({
    ^bb0(%arg0: !spirv.ptr<!spirv.array<4 x f32>, Input>, %arg1: !spirv.ptr<!spirv.array<4 x f32>, Output>):
      "spirv.CopyMemory"(%arg1, %arg0) : (!spirv.ptr<!spirv.array<4 x f32>, Output>, !spirv.ptr<!spirv.array<4 x f32>, Input>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept copymemory_accept_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [Shader, Linkage], []> {
  spirv.func @copy_memory_with_access_operands() "None" {
    %0 = spirv.Variable : !spirv.ptr<f32, Function>
    %1 = spirv.Variable : !spirv.ptr<f32, Function>
    spirv.CopyMemory "Function" %0, "Function" %1 ["Aligned", 4] : f32

    spirv.CopyMemory "Function" %0, "Function" %1 ["Volatile"] : f32

    spirv.CopyMemory "Function" %0, "Function" %1 ["Volatile"], ["Volatile"] : f32

    spirv.CopyMemory "Function" %0, "Function" %1 ["Aligned", 4], ["Volatile"] : f32

    spirv.CopyMemory "Function" %0, "Function" %1 ["Volatile"], ["Aligned", 4] : f32

    spirv.CopyMemory "Function" %0, "Function" %1 ["Aligned", 8], ["Aligned", 4] : f32

    spirv.Return
  }
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.4, [Shader, Linkage], []> {
    spirv.func @copy_memory_with_access_operands() "None" {
      %0 = spirv.Variable : !spirv.ptr<f32, Function>
      %1 = spirv.Variable : !spirv.ptr<f32, Function>
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Aligned", 4],  ["Aligned", 4] : f32
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Volatile"],  ["Volatile"] : f32
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Volatile"],  ["Volatile"] : f32
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Aligned", 4],  ["Volatile"] : f32
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Volatile"],  ["Aligned", 4] : f32
      spirv.CopyMemory  "Function" %0,  "Function" %1 ["Aligned", 8],  ["Aligned", 4] : f32
      spirv.Return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.4, [Shader, Linkage], []>}> ({
    "spirv.func"() <{function_control = #spirv.function_control<None>, function_type = () -> (), sym_name = "copy_memory_with_access_operands"}> ({
      %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      %1 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
      "spirv.CopyMemory"(%0, %1) <{alignment = 4 : i32, memory_access = #spirv.memory_access<Aligned>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.CopyMemory"(%0, %1) <{memory_access = #spirv.memory_access<Volatile>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.CopyMemory"(%0, %1) <{memory_access = #spirv.memory_access<Volatile>, source_memory_access = #spirv.memory_access<Volatile>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.CopyMemory"(%0, %1) <{alignment = 4 : i32, memory_access = #spirv.memory_access<Aligned>, source_memory_access = #spirv.memory_access<Volatile>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.CopyMemory"(%0, %1) <{memory_access = #spirv.memory_access<Volatile>, source_alignment = 4 : i32, source_memory_access = #spirv.memory_access<Aligned>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.CopyMemory"(%0, %1) <{alignment = 8 : i32, memory_access = #spirv.memory_access<Aligned>, source_alignment = 4 : i32, source_memory_access = #spirv.memory_access<Aligned>}> : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
      "spirv.Return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify copymemory_reject_verify_3 {
            input: r#"func.func @copy_memory_incompatible_ptrs() {
  %0 = spirv.Variable : !spirv.ptr<f32, Function>
  %1 = spirv.Variable : !spirv.ptr<i32, Function>
  "spirv.CopyMemory"(%0, %1) {} : (!spirv.ptr<f32, Function>, !spirv.ptr<i32, Function>) -> ()
  spirv.Return
}
"#,
            error: r#"'spirv.CopyMemory' op both operands must be pointers to the same type"#,
        }
        reject_verify copymemory_reject_verify_4 {
            input: r#"func.func @copy_memory_invalid_maa() {
  %0 = spirv.Variable : !spirv.ptr<f32, Function>
  %1 = spirv.Variable : !spirv.ptr<f32, Function>
  "spirv.CopyMemory"(%0, %1) {memory_access=#spirv.memory_access<Aligned>} : (!spirv.ptr<f32, Function>, !spirv.ptr<f32, Function>) -> ()
  spirv.Return
}
"#,
            error: r#"'spirv.CopyMemory' op missing alignment value"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for CopyMemoryOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`CopyMemoryOp`: its custom form is not read yet (phase 4 2c)")
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for CopyMemoryOp<'a> {}
