use super::*;

#[mlir::op(
    "builtin.module",
    default_dialect = "builtin",
    custom,
    traits(
        AffineScope,
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        NoRegionArguments,
        NoTerminator,
        SingleBlock,
        SymbolTable
    ),
    ods(
        "sym_name" = C::Str,
        "sym_visibility" = C::Str
    )
)]
pub struct ModuleOp<'a> {
    pub sym_name: Option<String>,
    pub sym_visibility: Option<String>,
    pub body: RegionId,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ModuleOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if let Some(name) = &self.sym_name {
            p.write_char(' ')?;
            p.sym_name(name)?;
        }
        let mut attrs = self.attrs.clone();
        if let Some(v) = &self.sym_visibility {
            let at = attrs.partition_point(|a| *a.name < *"sym_visibility");
            attrs.insert(at, NamedAttr { name: "sym_visibility".into(), value: Some(Attribute::Str { lit: v.clone().into(), ty: None }) });
        }
        p.attr_dict("attributes ", &attrs, &[])?;
        p.write_char(' ')?;
        p.region_in(Some("builtin"), self.body, false)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ModuleOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for ModuleOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, mlircontext::OperationState<'a>)> {
        let sym_name = if p.at(b'@') { Some(p.sym_name()?) } else { None };
        let mut attrs: Vec<NamedAttr<'_>> = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let sym_visibility = attrs.iter().position(|a| a.name == "sym_visibility").and_then(|i| match attrs.remove(i).value {
            Some(Attribute::Str { lit, .. }) => Some(String::from(&*lit)),
            _ => None,
        });
        let body = p.region_in(Some("builtin"))?;
        p.ensure_block(body);
        let loc = p.opt_loc()?;
        let op = ModuleOp { sym_name, sym_visibility, ..Default::default() };
        let state = ModuleOp::state(p, ModuleOpParts { body, __lifetime: core::marker::PhantomData }, attrs, loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept module_accept_0 {
            input: r#"gpu.module @fake_gpu_module_for_test {
builtin.module @test_module {

  llvm.func @test_printf(%arg0: i32) {
    gpu.printf "Hello: %d\n", %arg0 : i32
    llvm.return
  }
}
}
"#,
            custom: r#"module {
  gpu.module @fake_gpu_module_for_test {
    builtin.module @test_module {
      llvm.func @test_printf(%arg0: i32) {
        gpu.printf "Hello: %d\0A", %arg0 : i32
        llvm.return
      }
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "fake_gpu_module_for_test"}> ({
    "builtin.module"() <{sym_name = "test_module"}> ({
      "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i32)>, linkage = #llvm.linkage<external>, sym_name = "test_printf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
      ^bb0(%arg0: i32):
        "gpu.printf"(%arg0) <{format = "Hello: %d\0A"}> : (i32) -> ()
        "llvm.return"() : () -> ()
      }) : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept module_accept_1 {
            input: r#"module {
}

{-#
  external_resources: {
    mlir_reproducer: {
      pipeline: "builtin.module(func.func(canonicalize,cse))",
      disable_threading: true,
      verify_each: true
    }
  }
#-}
"#,
            custom: r#"module {
}

{-#
  external_resources: {
    mlir_reproducer: {
      pipeline: "builtin.module(func.func(canonicalize,cse))",
      disable_threading: true,
      verify_each: true
    }
  }
#-}

"#,
            generic: r#""builtin.module"() ({
^bb0:
}) : () -> ()

{-#
  external_resources: {
    mlir_reproducer: {
      pipeline: "builtin.module(func.func(canonicalize,cse))",
      disable_threading: true,
      verify_each: true
    }
  }
#-}

"#,
        }
        accept module_accept_2 {
            input: r#"builtin.module @outer {

  func.func @"sym/A"() {
    return
  }
  func.func @"sym\\backslash"() {
    return
  }

  builtin.module @inner {
    func.func @symB() {
      return
    }
    func.func @symC() {
      return
    }
  }


}
"#,
            custom: r#"module @outer {
  func.func @"sym/A"() {
    return
  }
  func.func @"sym\\backslash"() {
    return
  }
  module @inner {
    func.func @symB() {
      return
    }
    func.func @symC() {
      return
    }
  }
}

"#,
            generic: r#""builtin.module"() <{sym_name = "outer"}> ({
  "func.func"() <{function_type = () -> (), sym_name = "sym/A"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "sym\\backslash"}> ({
    "func.return"() : () -> ()
  }) : () -> ()
  "builtin.module"() <{sym_name = "inner"}> ({
    "func.func"() <{function_type = () -> (), sym_name = "symB"}> ({
      "func.return"() : () -> ()
    }) : () -> ()
    "func.func"() <{function_type = () -> (), sym_name = "symC"}> ({
      "func.return"() : () -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify module_reject_verify_3 {
            input: r#"module attributes {attr} {
}
"#,
            error: r#"'builtin.module' op can only contain attributes with dialect-prefixed names, found: 'attr'"#,
        }
        reject_verify module_reject_verify_4 {
            input: r#"func.func @module_op() {
  builtin.module {
  ^bb1(%arg: i32):
  }
  return
}
"#,
            error: r#"'builtin.module' op region should have no arguments"#,
        }
    }
}
