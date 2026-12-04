#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `emitc.expression %a, %b noinline : (t, u) -> r { .. }` (EmitC.cpp): when the operands are
/// distinct, the region's arguments take their names and its entry block is written without them
#[mlir::op(
    "emitc.expression",
    default_dialect = "emitc",
    custom,
    results(result),
    traits(
        HasOnlyGraphRegion,
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::emitc::YieldOp
    ),
    ods("do_not_inline" = C::Unit)
)]
pub struct ExpressionOp<'a> {
    #[slot(defs_ty)]
    pub defs: alloc::vec::Vec<crate::ValueId>,
    pub do_not_inline: bool,
    pub region: crate::RegionId,
    pub defs_ty: alloc::vec::Vec<crate::Type<'a>>,
    pub result: crate::Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ExpressionOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.defs.is_empty() {
            p.write_char(' ')?;
            p.values(&self.defs, ", ")?;
        }
        // (MLIR 23.1.5's ExpressionOp::print writes no `noinline`: the custom form drops it)
        let ty = crate::FunctionType { inputs: self.defs_ty.clone(), results: alloc::vec![self.result.clone()] };
        write!(p, " : {ty} ")?;
        let distinct = self.defs.iter().enumerate().all(|(i, v)| !self.defs[..i].contains(v));
        if distinct { p.region_shadowing(self.region, &self.defs, None) } else { p.region(self.region, true) }?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ExpressionOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> Parse<'a> for ExpressionOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let (mut names, mut defs) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        p.ws();
        while p.at(b'%') {
            let at = p.pos();
            defs.push(p.value()?);
            names.push(p.since(at));
            if !p.eat(",") {
                break;
            }
        }
        let do_not_inline = p.eat_kw("noinline");
        p.expect(":")?;
        let ty = p.fn_ty()?;
        if ty.inputs.len() != defs.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", defs.len(), ty.inputs.len()));
        }
        let Ok([result]) = <[crate::Type<'_>; 1]>::try_from(ty.results) else { return p.err("expected single return type") };
        let distinct = names.iter().enumerate().all(|(i, n)| !names[..i].contains(n));
        let region = if distinct {
            // the operands' names, the entry block's arguments' in the region (shadowing them)
            let args = names.iter().zip(&ty.inputs).map(|(n, t)| (Str::Owned(alloc::string::String::from(&n[1..])), t.clone(), None)).collect();
            p.region_with_entry(args)?
        } else {
            let region = p.region()?;
            if !p.has_entry_args(region) {
                return p.err("with recurring operands expected block arguments");
            }
            region
        };
        let (__defs, __do_not_inline, __region, __defs_ty, __result, __attrs, __loc,) = (defs, do_not_inline, region, ty.inputs, result, alloc::vec::Vec::new(), p.opt_loc()?,);
        let op = ExpressionOp { do_not_inline: __do_not_inline, defs_ty: __defs_ty, ..Default::default() };
        let state = ExpressionOp::state(ExpressionOpParts { defs: __defs, region: __region, result: __result }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept expression_doc {
            input: r#"emitc.func @do_example() {
  %counter = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
  %end = emitc.literal "10" : i32
  %step = emitc.literal "1" : i32

  emitc.do {
    // Print current value
    %val = emitc.load %counter : !emitc.lvalue<i32>
    emitc.verbatim "printf(\"%d\\n\", {});" args %val : i32

    // Increment counter
    %new_val = emitc.add %val, %step : (i32, i32) -> i32
    "emitc.assign"(%counter, %new_val) : (!emitc.lvalue<i32>, i32) -> ()
  } while {
    %condition = emitc.expression %counter, %end : (!emitc.lvalue<i32>, i32) -> i1 {
      %current = emitc.load %counter : !emitc.lvalue<i32>
      %cmp_res = emitc.cmp lt, %current, %end : (i32, i32) -> i1
      emitc.yield %cmp_res : i1
    }
    emitc.yield %condition : i1
  }
  return
}
"#,
            custom: r#"module {
  emitc.func @do_example() {
    %0 = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
    %1 = literal "10" : i32
    %2 = literal "1" : i32
    do {
      %3 = load %0 : <i32>
      verbatim "printf(\22%d\\n\22, {});" args %3 : i32
      %4 = add %3, %2 : (i32, i32) -> i32
      assign %4 : i32 to %0 : <i32>
    } while {
      %3 = expression %0, %1 : (!emitc.lvalue<i32>, i32) -> i1 {
        %4 = load %0 : <i32>
        %5 = cmp lt, %4, %1 : (i32, i32) -> i1
        yield %5 : i1
      }
      yield %3 : i1
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = () -> (), sym_name = "do_example"}> ({
    %0 = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
    %1 = "emitc.literal"() <{value = "10"}> : () -> i32
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    "emitc.do"() ({
      %6 = "emitc.load"(%0) : (!emitc.lvalue<i32>) -> i32
      "emitc.verbatim"(%6) <{value = "printf(\22%d\\n\22, {});"}> : (i32) -> ()
      %7 = "emitc.add"(%6, %2) : (i32, i32) -> i32
      "emitc.assign"(%0, %7) : (!emitc.lvalue<i32>, i32) -> ()
    }, {
      %3 = "emitc.expression"(%0, %1) ({
      ^bb0(%arg0: !emitc.lvalue<i32>, %arg1: i32):
        %4 = "emitc.load"(%arg0) : (!emitc.lvalue<i32>) -> i32
        %5 = "emitc.cmp"(%4, %arg1) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%5) : (i1) -> ()
      }) : (!emitc.lvalue<i32>, i32) -> i1
      "emitc.yield"(%3) : (i1) -> ()
    }) : () -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expression_cover_0 {
            input: r#"func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
  %c7 = "emitc.constant"() {value = 7 : i32} : () -> i32
  %q = emitc.expression %arg1, %c7 : (i32, i32) -> i32 {
    %a = emitc.rem %arg1, %c7 : (i32, i32) -> i32
    emitc.yield %a : i32
  }
  %r = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %q noinline : (i32, i32, i32, f32, f32, i32) -> i32 {
    %a = emitc.add %arg0, %arg1 : (i32, i32) -> i32
    %b = emitc.call_opaque "bar" (%a, %arg2, %q) : (i32, i32, i32) -> (i32)
    %c = emitc.mul %arg3, %arg4 : (f32, f32) -> f32
    %d = emitc.cast %c : f32 to i32
    %e = emitc.sub %b, %d : (i32, i32) -> i32
    emitc.yield %e : i32
  }
  return %r : i32
}
"#,
            custom: r#"module {
  func.func @test_expression(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32) -> i32 {
    %0 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %1 = emitc.expression %arg1, %0 : (i32, i32) -> i32 {
      %3 = rem %arg1, %0 : (i32, i32) -> i32
      yield %3 : i32
    }
    %2 = emitc.expression %arg0, %arg1, %arg2, %arg3, %arg4, %1 : (i32, i32, i32, f32, f32, i32) -> i32 {
      %3 = add %arg0, %arg1 : (i32, i32) -> i32
      %4 = call_opaque "bar"(%3, %arg2, %1)  : (i32, i32, i32) -> i32
      %5 = mul %arg3, %arg4 : (f32, f32) -> f32
      %6 = cast %5 : f32 to i32
      %7 = sub %4, %6 : (i32, i32) -> i32
      yield %7 : i32
    }
    return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32, i32, f32, f32) -> i32, sym_name = "test_expression"}> ({
  ^bb0(%arg0: i32, %arg1: i32, %arg2: i32, %arg3: f32, %arg4: f32):
    %0 = "emitc.constant"() <{value = 7 : i32}> : () -> i32
    %1 = "emitc.expression"(%arg1, %0) ({
    ^bb0(%arg11: i32, %arg12: i32):
      %8 = "emitc.rem"(%arg11, %arg12) : (i32, i32) -> i32
      "emitc.yield"(%8) : (i32) -> ()
    }) : (i32, i32) -> i32
    %2 = "emitc.expression"(%arg0, %arg1, %arg2, %arg3, %arg4, %1) <{do_not_inline}> ({
    ^bb0(%arg5: i32, %arg6: i32, %arg7: i32, %arg8: f32, %arg9: f32, %arg10: i32):
      %3 = "emitc.add"(%arg5, %arg6) : (i32, i32) -> i32
      %4 = "emitc.call_opaque"(%3, %arg7, %arg10) <{callee = "bar"}> : (i32, i32, i32) -> i32
      %5 = "emitc.mul"(%arg8, %arg9) : (f32, f32) -> f32
      %6 = "emitc.cast"(%5) : (f32) -> i32
      %7 = "emitc.sub"(%4, %6) : (i32, i32) -> i32
      "emitc.yield"(%7) : (i32) -> ()
    }) : (i32, i32, i32, f32, f32, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::Parse<'a> for ExpressionOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.err("`ExpressionOp`: its custom form is not read yet (phase 4 2c)")
    }
}
