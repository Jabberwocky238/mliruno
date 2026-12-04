#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from gpu_ops.rs ----

#[mlir::op(
    "gpu.func",
    custom,
    traits(
        AffineScope,
        AutomaticAllocationScope,
        HasParent = [crate::dialects::gpu::GPUModuleOp],
        IsIsolatedFromAbove
    ),
    ods(
        "function_type" = C::Type(Some(TypeOf::Function)),
        "workgroup_attributions" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: Some(0),
            cases: None
        },
        "kernel" = C::Unit
    ),
    types("function_type" = Tp::Function)
)]
pub struct Func<'a> {
    #[attr]
    pub function_type: Type<'a>,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub workgroup_attrib_attrs: Option<Attribute<'a>>,
    pub private_attrib_attrs: Option<Attribute<'a>>,
    pub known_block_size: Option<Attribute<'a>>,
    pub known_grid_size: Option<Attribute<'a>>,
    pub known_cluster_size: Option<Attribute<'a>>,
    pub workgroup_attributions: Option<Attribute<'a>>,
    pub kernel: bool,
    pub body: RegionId,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Func<'a> {
    #[inline]
    pub(super) fn attr(&self, name: &str) -> Option<&Option<Attribute<'a>>> {
        self.attrs.iter().find(|a| a.name == name).map(|a| &a.value)
    }

    pub(super) fn known(&self) -> [(&'static str, &Option<Attribute<'a>>); 3] {
        [("known_block_size", &self.known_block_size), ("known_cluster_size", &self.known_cluster_size), ("known_grid_size", &self.known_grid_size)]
    }

    pub(super) fn workgroups(&self) -> Option<usize> {
        match &self.workgroup_attributions {
            None => Some(0),
            Some(Attribute::Int { lit, .. }) => lit.parse().ok(),
            Some(_) => None,
        }
    }

    pub(super) fn attributions<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, keyword: &str, args: &[BlockArg<'_>], dicts: &Option<Attribute<'a>>) -> fmt::Result {
        if args.is_empty() {
            return Ok(());
        }
        write!(p, " {keyword}(")?;
        for (i, a) in args.iter().enumerate() {
            if i > 0 {
                p.write_str(", ")?;
            }
            p.value(a.value)?;
            write!(p, " : {}", a.ty)?;
            if let Some(d) = dicts.as_ref().and_then(|a| a.dict_at(i)) {
                write!(p, " {d}")?;
            }
        }
        p.write_char(')')
    }

    pub(super) fn parse_attributions<O: Registry<'a>>(p: &mut Parser<'a, '_, O>, keyword: &str) -> R<(Vec<(Str<'a>, Type<'a>, Option<Str<'a>>)>, Vec<Vec<NamedAttr<'a>>>)> {
        if !p.eat_kw(keyword) {
            return Ok((Vec::new(), Vec::new()));
        }
        p.expect("(")?;
        let entries = p.list(")", |p| {
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            Ok(((Str::from(name), ty, None), p.opt_dict()?))
        })?;
        Ok(entries.into_iter().unzip())
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Func<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let (Type::Function(ty), Some(Some(Attribute::Str { lit: name, .. })), Some(workgroups)) = (&self.function_type, self.attr("sym_name"), self.workgroups()) else {
            return self.print_generic(p);
        };
        let args = p.entry_args(self.body).unwrap_or_default();
        if args.len() < ty.inputs.len() + workgroups {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.sym_name(name)?;
        p.func_signature(ty, &args[..ty.inputs.len()], self.arg_attrs.as_ref(), self.res_attrs.as_ref())?;
        let extra = &args[ty.inputs.len()..];
        let (workgroup, private) = extra.split_at(workgroups);
        Self::attributions(p, "workgroup", workgroup, &self.workgroup_attrib_attrs)?;
        Self::attributions(p, "private", private, &self.private_attrib_attrs)?;
        if self.kernel || self.attr("gpu.kernel").is_some() {
            p.write_str(" kernel")?;
        }
        let mut attrs = self.attrs.clone();
        for (name, a) in self.known() {
            if let Some(a) = a {
                attrs.push(NamedAttr { name: name.into(), value: Some(a.clone()) });
            }
        }
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("attributes ", &attrs, &HEAD)?;
        p.write_char(' ')?;
        p.region(self.body, false)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Func<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for Func<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let sym_name = p.sym_name()?;
        p.expect("(")?;
        let entries = p.list(")", |p| {
            let start = p.here();
            let name = p.sigil('%')?;
            p.expect(":")?;
            let ty = p.ty()?;
            let attrs = p.opt_dict()?;
            let loc = p.opt_loc()?;
            let loc = p.loc_or_file(loc, start);
            Ok(((Str::from(name), ty.clone(), loc), ty, attrs))
        })?;
        let results = if !p.eat("->") {
            Vec::new()
        } else if p.eat("(") {
            p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?
        } else {
            vec![(p.ty()?, Vec::new())]
        };
        let (workgroup, workgroup_dicts) = Func::parse_attributions(p, "workgroup")?;
        let (private, private_dicts) = Func::parse_attributions(p, "private")?;
        let kernel = p.eat_kw("kernel");
        let mut attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let (mut args, mut inputs, mut arg_dicts) = (Vec::new(), Vec::new(), Vec::new());
        for (arg, ty, d) in entries {
            args.push(arg);
            inputs.push(ty);
            arg_dicts.push(d);
        }
        let workgroup_count = workgroup.len();
        args.extend(workgroup);
        args.extend(private);
        let body = p.region_with_entry(args)?;
        attrs.push(NamedAttr { name: "sym_name".into(), value: Some(Attribute::Str { lit: Str::Owned(sym_name), ty: None }) });
        let workgroup_attributions = (workgroup_count != 0).then(|| Attribute::Int { lit: Str::Owned(alloc::format!("{workgroup_count}")), ty: Some(Type::int(64)) });
        attrs.sort_by(|a, b| a.name.cmp(&b.name));
        let mut known = |name: &str| attrs.iter().position(|a| a.name == name).and_then(|i| attrs.remove(i).value);
        let (known_block_size, known_grid_size, known_cluster_size) = (known("known_block_size"), known("known_grid_size"), known("known_cluster_size"));
        let (results, res_dicts): (Vec<_>, Vec<_>) = results.into_iter().unzip();
        let (__function_type, __arg_attrs, __res_attrs, __workgroup_attrib_attrs, __private_attrib_attrs, __known_block_size, __known_grid_size, __known_cluster_size, __workgroup_attributions, __kernel, __body, __attrs, __loc,) = (Type::Function(alloc::boxed::Box::new(FunctionType { inputs, results })), Attribute::dicts(arg_dicts), Attribute::dicts(res_dicts), Attribute::dicts(workgroup_dicts), Attribute::dicts(private_dicts), known_block_size, known_grid_size, known_cluster_size, workgroup_attributions, kernel, body, attrs, p.opt_loc()?,);
        let op = Func { arg_attrs: __arg_attrs, res_attrs: __res_attrs, workgroup_attrib_attrs: __workgroup_attrib_attrs, private_attrib_attrs: __private_attrib_attrs, known_block_size: __known_block_size, known_grid_size: __known_grid_size, known_cluster_size: __known_cluster_size, workgroup_attributions: __workgroup_attributions, kernel: __kernel, function_type: __function_type, ..Default::default() };
        let state = Func::state(FuncParts { body: __body, __lifetime: core::marker::PhantomData }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept func_accept_0 {
            input: r#"gpu.module @kernels {
  gpu.func @foo() kernel {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_1 {
            input: r#"gpu.module @test_module {
  gpu.func @kernel_func() kernel {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    gpu.func @kernel_func() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "gpu.func"() <{function_type = () -> (), kernel}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_func"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_accept_2 {
            input: r#"gpu.module @kernel {
  gpu.func @func_without_any_attr(%arg0 : memref<f32> ) {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @func_without_any_attr(%arg0: memref<f32>) {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{function_type = (memref<f32>) -> ()}> ({
    ^bb0(%arg0: memref<f32>):
      "gpu.return"() : () -> ()
    }) {sym_name = "func_without_any_attr"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_0 {
            input: r#"gpu.module @kernel {
  gpu.func @func_warning_for_not_bare_pointer(%arg0 : memref<f32> {llvm.noalias} ) {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @kernel {
    gpu.func @func_warning_for_not_bare_pointer(%arg0: memref<f32> {llvm.noalias}) {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernel"}> ({
    "gpu.func"() <{arg_attrs = [{llvm.noalias}], function_type = (memref<f32>) -> ()}> ({
    ^bb0(%arg0: memref<f32>):
      "gpu.return"() : () -> ()
    }) {sym_name = "func_warning_for_not_bare_pointer"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_1 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, workgroup_attributions = 0 : i64}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, workgroup_attributions = 0 : i64}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_2 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, private_attrib_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, private_attrib_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_3 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, res_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, res_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_4 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, workgroup_attrib_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, workgroup_attrib_attrs = []}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_5 {
            input: r#"gpu.module @test_module_cluster_size {
  gpu.func @kernel_with_cluster_size() kernel attributes {known_cluster_size = array<i32: 8, 2, 4>} {
    gpu.return
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module_cluster_size {
    gpu.func @kernel_with_cluster_size() kernel attributes {known_cluster_size = array<i32: 8, 2, 4>} {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module_cluster_size"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_cluster_size = array<i32: 8, 2, 4>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "kernel_with_cluster_size"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_6 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_block_size = array<i32: 1, 32, 16>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel attributes {known_block_size = array<i32: 1, 32, 16>} {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_block_size = array<i32: 1, 32, 16>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept func_cover_7 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_grid_size = array<i32: 20, 24, 28>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @kernels {
    gpu.func @foo() kernel attributes {known_grid_size = array<i32: 20, 24, 28>} {
      gpu.return
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "kernels"}> ({
    "gpu.func"() <{function_type = () -> (), kernel, known_grid_size = array<i32: 20, 24, 28>}> ({
      "gpu.return"() : () -> ()
    }) {sym_name = "foo"} : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for Func<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`Func`: its custom form is not read yet (phase 4 2c)")
    }
}
