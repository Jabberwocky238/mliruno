#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `spirv.Variable init(%v) bind(0, 1) {..} : !spirv.ptr<f32, Function>`
#[mlir::op(
    "spirv.Variable",
    custom,
    results(pointer),
    ods("storage_class" = C::DialectCases(
        "spirv.storage_class",
        Pick::OneOf(&[
            "UniformConstant",
            "Input",
            "Uniform",
            "Output",
            "Workgroup",
            "CrossWorkgroup",
            "Private",
            "Function",
            "Generic",
            "PushConstant",
            "AtomicCounter",
            "Image",
            "StorageBuffer",
            "CallableDataKHR",
            "IncomingCallableDataKHR",
            "RayPayloadKHR",
            "HitAttributeKHR",
            "IncomingRayPayloadKHR",
            "ShaderRecordBufferKHR",
            "PhysicalStorageBuffer",
            "TaskPayloadWorkgroupEXT",
            "CodeSectionINTEL",
            "DeviceOnlyINTEL",
            "HostOnlyINTEL"
        ])
    )),
    types(
        "initializer" = Tp::Not(&Tp::Token),
        "pointer" = Tp::Dialect("spirv.ptr")
    ),
    verifier
)]
pub struct VariableOp<'a> {
    #[slot(initializer_ty)]
    pub initializer: Vec<crate::ValueId>,
    #[attr(dialect = "spirv.storage_class")]
    pub storage_class: Attribute<'a>,
    pub initializer_ty: Vec<crate::Type<'a>>,
    pub pointer: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for VariableOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let Some((class, pointee)) = pointer(&self.pointer) else { return self.print_generic(p) };
        let stored = matches!(&self.storage_class, Attribute::Extended { ext, .. } if ext.inner() == Some(&*class));
        if !stored || self.initializer.len() > 1 || self.initializer_ty.iter().any(|t| *t != pointee) || self.attrs.iter().any(|a| a.name == "storage_class") {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        if let [init] = self.initializer.as_slice() {
            p.write_str(" init(")?;
            p.value(*init)?;
            p.write_char(')')?;
        }
        write_decorations(p, &self.attrs, &[])?;
        write!(p, " : {}", self.pointer)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for VariableOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for VariableOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let mut initializer = Vec::new();
        if p.eat_kw("init") {
            p.expect("(")?;
            initializer.push(p.value()?);
            p.expect(")")?;
        }
        let attrs = decorations(p)?;
        p.expect(":")?;
        let pointer_ty = p.ty()?;
        let Some((class, pointee)) = pointer(&pointer_ty) else { return p.err("expected spirv.ptr type") };
        let initializer_ty = if initializer.is_empty() { Vec::new() } else { alloc::vec![pointee] };
        let storage_class = Attribute::dialect_with("spirv.storage_class", &class);
        let (__initializer, __storage_class, __initializer_ty, __pointer, __attrs, __loc,) = (initializer, storage_class, initializer_ty, pointer_ty, attrs, p.opt_loc()?,);
        let op = VariableOp { storage_class: __storage_class, initializer_ty: __initializer_ty, ..Default::default() };
        let state = VariableOp::state(VariableOpParts { initializer: __initializer, pointer: __pointer }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for VariableOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some(init) = v.ssa().operands(op).first()
                && matches!(v.producer(*init), Some(p) if !p.is_some_and(|p| matches!(&*p.name, "spirv.Constant" | "spirv.mlir.referenceof" | "spirv.mlir.addressof")))
            {
                return Err("initializer must be the result of a constant or spirv.GlobalVariable op".into());
            }
            for d in ["descriptor_set", "binding", "built_in"] {
                if v.ssa().attrs(op).iter().any(|a| a.name == d) {
                    return Err(alloc::format!("cannot have '{d}' attribute (only allowed in spirv.GlobalVariable)"));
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
        accept variable_accept_0 {
            input: r#"func.func @variable(%arg0: f32) -> () {
  %0 = spirv.Variable : !spirv.ptr<f32, Function>
  return
}
"#,
            custom: r#"module {
  func.func @variable(%arg0: f32) {
    %0 = spirv.Variable : !spirv.ptr<f32, Function>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32) -> (), sym_name = "variable"}> ({
  ^bb0(%arg0: f32):
    %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<f32, Function>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept variable_accept_1 {
            input: r#"func.func @variable_init_normal_constant() -> () {
  %0 = spirv.Constant 4.0 : f32
  %1 = spirv.Variable init(%0) : !spirv.ptr<f32, Function>
  return
}
"#,
            custom: r#"module {
  func.func @variable_init_normal_constant() {
    %cst_f32 = spirv.Constant 4.000000e+00 : f32
    %0 = spirv.Variable init(%cst_f32) : !spirv.ptr<f32, Function>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "variable_init_normal_constant"}> ({
    %0 = "spirv.Constant"() <{value = 4.000000e+00 : f32}> : () -> f32
    %1 = "spirv.Variable"(%0) <{storage_class = #spirv.storage_class<Function>}> : (f32) -> !spirv.ptr<f32, Function>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept variable_accept_2 {
            input: r#"func.func @extract_from_not_constant() -> i32 {
  %0 = spirv.Variable : !spirv.ptr<vector<3xi32>, Function>
  %1 = spirv.Load "Function" %0 : vector<3xi32>
  %2 = spirv.CompositeExtract %1[0 : i32] : vector<3xi32>
  spirv.ReturnValue %2 : i32
}
"#,
            custom: r#"module {
  func.func @extract_from_not_constant() -> i32 {
    %0 = spirv.Variable : !spirv.ptr<vector<3xi32>, Function>
    %1 = spirv.Load "Function" %0 : vector<3xi32>
    %2 = spirv.CompositeExtract %1[0 : i32] : vector<3xi32>
    spirv.ReturnValue %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i32, sym_name = "extract_from_not_constant"}> ({
    %0 = "spirv.Variable"() <{storage_class = #spirv.storage_class<Function>}> : () -> !spirv.ptr<vector<3xi32>, Function>
    %1 = "spirv.Load"(%0) : (!spirv.ptr<vector<3xi32>, Function>) -> vector<3xi32>
    %2 = "spirv.CompositeExtract"(%1) <{indices = [0 : i32]}> : (vector<3xi32>) -> i32
    "spirv.ReturnValue"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify variable_reject_verify_3 {
            input: r#"func.func @variable_bind() -> () {
  %0 = spirv.Variable bind(1, 2) : !spirv.ptr<f32, Function>
  return
}
"#,
            error: r#"'spirv.Variable' op cannot have 'descriptor_set' attribute (only allowed in spirv.GlobalVariable)"#,
        }
        reject_verify variable_reject_verify_4 {
            input: r#"func.func @variable_init(%arg0: f32) -> () {
  %0 = spirv.Variable init(%arg0) : !spirv.ptr<f32, Function>
  return
}
"#,
            error: r#"'spirv.Variable' op initializer must be the result of a constant or spirv.GlobalVariable op"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for VariableOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`VariableOp`: its custom form is not read yet (phase 4 2c)")
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for VariableOp<'a> {}
