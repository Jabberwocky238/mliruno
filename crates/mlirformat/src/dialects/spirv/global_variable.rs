#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use crate::Parse;
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Spirv as Rules;
use crate::Attribute;
use crate::Type;

/// `spirv.GlobalVariable @var initializer(@init) bind(0, 1) built_in("..") {..} : !spirv.ptr<..>`
#[mlir::op(
    "spirv.GlobalVariable",
    custom,
    ods(
        "type" = C::Type(None),
        "sym_name" = C::Str,
        "initializer" = C::FlatSymbolRef,
        "location" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "binding" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "descriptor_set" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "built_in" = C::Str
    ),
    verifier
)]
pub struct GlobalVariableOp<'a> {
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    pub initializer: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub location: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub binding: Option<Attribute<'a>>,
    #[attr(int = "i32")]
    pub descriptor_set: Option<Attribute<'a>>,
    pub built_in: Option<Attribute<'a>>,
    #[attr(dialect = "spirv.linkage_attributes")]
    pub linkage_attributes: Option<Attribute<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl crate::op::Print for GlobalVariableOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Some(name), Attribute::Type(ty)) = (symbol_text(&self.sym_name), &self.type_) else { return self.print_generic(p) };
        let initializer = match &self.initializer {
            None => None,
            Some(Attribute::SymbolRef(path)) if path.len() == 1 => Some(&*path[0]),
            Some(_) => return self.print_generic(p),
        };
        let bind = match (&self.descriptor_set, &self.binding) {
            (Some(Attribute::Int { lit: set, .. }), Some(Attribute::Int { lit: b, .. })) => Some((set, b)),
            _ => None,
        };
        let built_in = match &self.built_in {
            Some(a @ Attribute::Str { .. }) => a.text().ok(),
            _ => None,
        };
        // the rest in the attribute dictionary, by name
        let mut rest: Vec<crate::NamedAttr<'_>> = self.attrs.iter().filter(|a| a.name != "storage_class").cloned().collect();
        let none = None;
        let kept = [
            ("location", &self.location),
            ("linkage_attributes", &self.linkage_attributes),
            ("descriptor_set", if bind.is_none() { &self.descriptor_set } else { &none }),
            ("binding", if bind.is_none() { &self.binding } else { &none }),
            ("built_in", if built_in.is_none() { &self.built_in } else { &none }),
        ];
        for (name, a) in kept {
            if let Some(a) = a {
                rest.push(crate::NamedAttr { name: name.into(), value: Some(a.clone()) });
            }
        }
        rest.sort_by(|a, b| a.name.cmp(&b.name));
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(&name)?;
        if let Some(init) = initializer {
            p.write_str(" initializer(")?;
            p.sym_name(init)?;
            p.write_char(')')?;
        }
        if let Some((set, b)) = bind {
            write!(p, " bind({set}, {b})")?;
        }
        if let Some(b) = built_in {
            write!(p, " built_in({})", Attribute::str(&b))?;
        }
        p.attr_dict("", &rest, &[])?;
        write!(p, " : {ty}")?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for GlobalVariableOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for GlobalVariableOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_name = Attribute::str(&p.sym_name()?);
        let mut initializer = None;
        if p.eat_kw("initializer") {
            p.expect("(")?;
            initializer = Some(p.attr()?);
            p.expect(")")?;
        }
        let (mut descriptor_set, mut binding, mut built_in) = (None, None, None);
        if p.eat_kw("bind") {
            p.expect("(")?;
            descriptor_set = Some(i32(p.attr()?));
            p.expect(",")?;
            binding = Some(i32(p.attr()?));
            p.expect(")")?;
        } else if p.eat_kw("built_in") {
            p.expect("(")?;
            built_in = Some(p.attr()?);
            p.expect(")")?;
        }
        let (mut location, mut linkage_attributes, mut attrs) = (None, None, Vec::new());
        for a in p.opt_dict()? {
            let v = a.value.clone();
            match &*a.name {
                "location" => location = v,
                "linkage_attributes" => linkage_attributes = v,
                "descriptor_set" => descriptor_set = v,
                "binding" => binding = v,
                "built_in" => built_in = v,
                "initializer" => initializer = v,
                _ => attrs.push(a),
            }
        }
        p.expect(":")?;
        let ty = p.ty()?;
        if pointer(&ty).is_none() {
            return p.err("expected spirv.ptr type");
        }
        let type_ = Attribute::Type(ty);
        let (__type_, __sym_name, __initializer, __location, __binding, __descriptor_set, __built_in, __linkage_attributes, __attrs, __loc,) = (type_, sym_name, initializer, location, binding, descriptor_set, built_in, linkage_attributes, attrs, p.opt_loc()?,);
        let op = GlobalVariableOp { type_: __type_, sym_name: __sym_name, initializer: __initializer, location: __location, binding: __binding, descriptor_set: __descriptor_set, built_in: __built_in, linkage_attributes: __linkage_attributes, ..Default::default() };
        let state = GlobalVariableOp::state(p, GlobalVariableOpParts { __lifetime: core::marker::PhantomData }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for GlobalVariableOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if let Some(Attribute::Type(t)) = crate::Op::prop(self, "type").as_ref()
                && let Some(sc @ ("Generic" | "Function")) = Rules::storage_class(t)
            {
                return Err(alloc::format!("storage class cannot be '{sc}'"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept globalvariable_accept_0 {
            input: r#"module {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
}
"#,
            custom: r#"module {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.GlobalVariable"() <{sym_name = "var0", type = !spirv.ptr<f32, Input>}> : () -> ()
}) : () -> ()

"#,
        }
        accept globalvariable_accept_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @var0 : !spirv.ptr<f32, Input>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{sym_name = "var0", type = !spirv.ptr<f32, Input>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept globalvariable_accept_2 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var0 bind(1, 2) : !spirv.ptr<f32, Uniform>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @var0 bind(1, 2) : !spirv.ptr<f32, Uniform>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{binding = 2 : i32, descriptor_set = 1 : i32, sym_name = "var0", type = !spirv.ptr<f32, Uniform>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify globalvariable_reject_verify_3 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Generic>
}
"#,
            error: r#"'spirv.GlobalVariable' op storage class cannot be 'Generic'"#,
        }
        reject_verify globalvariable_reject_verify_4 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @var0 : !spirv.ptr<f32, Function>
}
"#,
            error: r#"'spirv.GlobalVariable' op storage class cannot be 'Function'"#,
        }
        accept globalvariable_cover_0 {
            input: r#"spirv.SpecConstant @sc = 4.0 : f32
spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
"#,
            custom: r#"module {
  spirv.SpecConstant @sc = 4.000000e+00 : f32
  spirv.GlobalVariable @var initializer(@sc) : !spirv.ptr<f32, Private>
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.SpecConstant"() <{default_value = 4.000000e+00 : f32, sym_name = "sc"}> : () -> ()
  "spirv.GlobalVariable"() <{initializer = @sc, sym_name = "var", type = !spirv.ptr<f32, Private>}> : () -> ()
}) : () -> ()

"#,
        }
        accept globalvariable_cover_1 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.GlobalVariable @foo built_in("GlobalInvocationId") : !spirv.ptr<vector<3xi32>, Input>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 {
    spirv.GlobalVariable @foo built_in("GlobalInvocationId") : !spirv.ptr<vector<3xi32>, Input>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>}> ({
    "spirv.GlobalVariable"() <{built_in = "GlobalInvocationId", sym_name = "foo", type = !spirv.ptr<vector<3xi32>, Input>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept globalvariable_cover_2 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.GlobalVariable @var {location = 0 : i32} : !spirv.ptr<vector<4xf32>, Input>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.GlobalVariable @var {location = 0 : i32} : !spirv.ptr<vector<4xf32>, Input>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.GlobalVariable"() <{location = 0 : i32, sym_name = "var", type = !spirv.ptr<vector<4xf32>, Input>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept globalvariable_cover_3 {
            input: r#"spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
  spirv.GlobalVariable @var1 {
    linkage_attributes=#spirv.linkage_attributes<
      linkage_name="outSideGlobalVar1",
      linkage_type=<Import>
    >
  } : !spirv.ptr<f32, Private>
}
"#,
            custom: r#"module {
  spirv.module Logical GLSL450 requires #spirv.vce<v1.0, [Shader, Linkage], []> {
    spirv.GlobalVariable @var1 {linkage_attributes = #spirv.linkage_attributes<linkage_name = "outSideGlobalVar1", linkage_type = <Import>>} : !spirv.ptr<f32, Private>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "spirv.module"() <{addressing_model = #spirv.addressing_model<Logical>, memory_model = #spirv.memory_model<GLSL450>, vce_triple = #spirv.vce<v1.0, [Shader, Linkage], []>}> ({
    "spirv.GlobalVariable"() <{linkage_attributes = #spirv.linkage_attributes<linkage_name = "outSideGlobalVar1", linkage_type = <Import>>, sym_name = "var1", type = !spirv.ptr<f32, Private>}> : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for GlobalVariableOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`GlobalVariableOp`: its custom form is not read yet (phase 4 2c)")
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for GlobalVariableOp<'a> {}
