#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

// ---- from async_ops.rs ----

#[mlir::op(
    "async.execute",
    custom,
    results(
        token,
        body_results
    ),
    traits(
        AttrSizedOperandSegments,
        AutomaticAllocationScope,
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::r#async::YieldOp
    ),
    types(
        "dependencies" = Tp::Dialect("async.token"),
        "bodyOperands" = Tp::Or(&[
            Tp::Dialect("async.value"),
            Tp::Dialect("async.token")
        ]),
        "token" = Tp::Dialect("async.token"),
        "bodyResults" = Tp::Dialect("async.value")
    )
)]
pub struct ExecuteOp<'a> {
    #[slot(dependencies_ty)]
    pub dependencies: Vec<ValueId>,
    #[slot(body_operands_ty, name = "bodyOperands")]
    pub body_operands: Vec<ValueId>,
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    #[dtype(is = "!async.token")]
    pub dependencies_ty: Type<'a>,
    pub body_operands_ty: Vec<Type<'a>>,
    #[dtype(is = "!async.token")]
    pub token: Type<'a>,
    #[dtype(name = "bodyResults")]
    pub body_results: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> ExecuteOp<'a> {
    pub(super) fn token() -> Type<'a> {
        Type::Extended(Box::new(Extended { name: "async.token".into(), body: None, params: Vec::new() }))
    }

    /// What a value of `!async.value<T>` is when it is there: `T`
    pub(super) fn unwrapped(t: &Type<'_>) -> Option<Type<'static>> {
        match t {
            Type::Extended(e) if e.name == "async.value" => crate::Parser::read(e.inner()?, |p| p.ty()).ok().map(|t| t.owned()),
            _ => None,
        }
    }
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ExecuteOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let args = p.entry_args(self.body_region).unwrap_or_default();
        if args.len() != self.body_operands.len() || self.body_operands_ty.len() != self.body_operands.len() {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        let v = p.ids();
        if !self.dependencies.is_empty() {
            write!(p, " [{}]", v.vs(&self.dependencies, ", "))?;
        }
        if !self.body_operands.is_empty() {
            p.write_str(" (")?;
            for (i, ((o, a), t)) in self.body_operands.iter().zip(&args).zip(&self.body_operands_ty).enumerate() {
                write!(p, "{}{} as {}: {t}", if i > 0 { ", " } else { "" }, v.v(*o), v.v(a.value))?;
            }
            p.write_char(')')?;
        }
        match self.body_results.as_slice() {
            [] => {}
            [t] if !matches!(t, Type::Function(_)) => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.attr_dict("attributes ", &self.attrs, &[])?;
        p.write_char(' ')?;
        p.region(self.body_region, false)?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ExecuteOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for ExecuteOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let dependencies = if p.eat("[") { p.list("]", Parser::value)? } else { Vec::new() };
        let (mut body_operands, mut body_operands_ty, mut args) = (Vec::new(), Vec::new(), Vec::new());
        if p.eat("(") {
            for (o, n, t) in p.list(")", |p| {
                let o = p.value()?;
                p.expect_lit("as")?;
                let n = p.sigil('%')?;
                p.expect(":")?;
                Ok((o, n, p.ty()?))
            })? {
                let Some(inner) = ExecuteOp::unwrapped(&t) else { return p.err("expected `!async.value<..>`") };
                body_operands.push(o);
                args.push((Str::from(n), inner, None));
                body_operands_ty.push(t);
            }
        }
        let body_results = if !p.eat("->") {
            Vec::new()
        } else if p.eat("(") {
            p.list(")", Parser::ty)?
        } else {
            alloc::vec![p.ty()?]
        };
        let attrs = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let body_region = p.region_with_entry(args)?;
        let (__dependencies_ty, __dependencies, __body_operands, __body_operands_ty, __body_region, __token, __body_results, __attrs, __loc,) = (ExecuteOp::token(), dependencies, body_operands, body_operands_ty, body_region, ExecuteOp::token(), body_results, attrs, p.opt_loc()?,);
        let op = ExecuteOp { ..Default::default() };
        let state = ExecuteOp::state(ExecuteOpParts { dependencies: __dependencies, body_operands: __body_operands, body_region: __body_region, dependencies_ty: __dependencies_ty, body_operands_ty: __body_operands_ty, token: __token, body_results: __body_results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept execute_accept_0 {
            input: r#"func.func @empty_execute() {
  %token = async.execute {
    async.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @empty_execute() {
    %token = async.execute {
      async.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "empty_execute"}> ({
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_accept_1 {
            input: r#"func.func @execute_assertion(%arg0: i1) {
  %token = async.execute {
    cf.assert %arg0, "error"
    async.yield
  }
  async.await %token : !async.token
  return
}
"#,
            custom: r#"module {
  func.func @execute_assertion(%arg0: i1) {
    %token = async.execute {
      cf.assert %arg0, "error"
      async.yield
    }
    async.await %token : !async.token
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1) -> (), sym_name = "execute_assertion"}> ({
  ^bb0(%arg0: i1):
    %0 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      "cf.assert"(%arg0) <{msg = "error"}> : (i1) -> ()
      "async.yield"() : () -> ()
    }) : () -> !async.token
    "async.await"(%0) : (!async.token) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_accept_2 {
            input: r#"func.func @execute_and_return_f32() -> f32 {
  %token, %result = async.execute -> !async.value<f32> {
    %c0 = arith.constant 123.0 : f32
    async.yield %c0 : f32
  }

  %0 = async.await %result : !async.value<f32>

  return %0 : f32
}
"#,
            custom: r#"module {
  func.func @execute_and_return_f32() -> f32 {
    %token, %bodyResults = async.execute -> !async.value<f32> {
      %cst = arith.constant 1.230000e+02 : f32
      async.yield %cst : f32
    }
    %0 = async.await %bodyResults : !async.value<f32>
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> f32, sym_name = "execute_and_return_f32"}> ({
    %0:2 = "async.execute"() <{operandSegmentSizes = array<i32: 0, 0>}> ({
      %2 = "arith.constant"() <{value = 1.230000e+02 : f32}> : () -> f32
      "async.yield"(%2) : (f32) -> ()
    }) : () -> (!async.token, !async.value<f32>)
    %1 = "async.await"(%0#1) : (!async.value<f32>) -> f32
    "func.return"(%1) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_cover_0 {
            input: r#"func.func @async_token_dependencies(%arg0: !async.token) -> !async.token {
  %token = async.execute [%arg0] {
    async.yield
  }

  return %token : !async.token
}
"#,
            custom: r#"module {
  func.func @async_token_dependencies(%arg0: !async.token) -> !async.token {
    %token = async.execute [%arg0] {
      async.yield
    }
    return %token : !async.token
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.token) -> !async.token, sym_name = "async_token_dependencies"}> ({
  ^bb0(%arg0: !async.token):
    %0 = "async.execute"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
      "async.yield"() : () -> ()
    }) : (!async.token) -> !async.token
    "func.return"(%0) : (!async.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept execute_cover_1 {
            input: r#"func.func @async_value_operands(%arg0: !async.value<f32>) -> !async.token {
  %token, %results = async.execute (%arg0 as %arg1: !async.value<f32>) -> !async.value<f32> {
    async.yield %arg1 : f32
  }

  return %token : !async.token
}
"#,
            custom: r#"module {
  func.func @async_value_operands(%arg0: !async.value<f32>) -> !async.token {
    %token, %bodyResults = async.execute (%arg0 as %arg1: !async.value<f32>) -> !async.value<f32> {
      async.yield %arg1 : f32
    }
    return %token : !async.token
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!async.value<f32>) -> !async.token, sym_name = "async_value_operands"}> ({
  ^bb0(%arg0: !async.value<f32>):
    %0:2 = "async.execute"(%arg0) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg1: f32):
      "async.yield"(%arg1) : (f32) -> ()
    }) : (!async.value<f32>) -> (!async.token, !async.value<f32>)
    "func.return"(%0#0) : (!async.token) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for ExecuteOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`ExecuteOp`: its custom form is not read yet (phase 4 2c)")
    }
}
