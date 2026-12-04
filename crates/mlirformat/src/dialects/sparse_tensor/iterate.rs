#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

/// `sparse_tensor.iterate %it in %space at(%c0, _) iter_args(%a = %init) : space_ty -> t { .. }`:
/// the entry block's arguments the iteration arguments, the coordinates used and the iterator, as
/// written before the region; the terminator written where there are iteration arguments
#[mlir::op(
    "sparse_tensor.iterate",
    custom,
    results(results),
    traits(
        ConditionallySpeculatable,
        HasRecursiveMemoryEffects,
        RecursivelySpeculatableImplTrait,
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::sparse_tensor::YieldOp
    ),
    types(
        "iterSpace" = Tp::Dialect("sparse_tensor.iter_space"),
        "initArgs" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
pub struct IterateOp<'a> {
    #[slot(iter_space_ty, name = "iterSpace")]
    pub iter_space: ValueId,
    #[slot(init_args_ty, name = "initArgs")]
    pub init_args: Vec<ValueId>,
    #[attr(name = "crdUsedLvls")]
    pub crd_used_lvls: Attribute<'a>,
    pub region: RegionId,
    #[dtype(strip = "sparse_tensor.iter_space")]
    pub iter_space_ty: Type<'a>,
    pub init_args_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for IterateOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let used = self.crd_used_lvls.int().ok().and_then(|v| u64::try_from(v).ok());
        let args = p.entry_args(self.region);
        let (Some(used), Some(args), Some(dim)) = (used, args, space_dim(&self.iter_space_ty)) else { return self.print_generic(p) };
        let crds = used.count_ones() as usize;
        let n = self.init_args.len();
        if args.len() != n + crds + 1 || self.results.len() != n {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(args[n + crds].value)?;
        p.write_str(" in ")?;
        p.value(self.iter_space)?;
        if used != 0 {
            p.write_str(" at(")?;
            let mut next = n;
            for i in 0..dim {
                if i > 0 {
                    p.write_str(", ")?;
                }
                if used & (1 << i) != 0 {
                    p.value(args[next].value)?;
                    next += 1;
                } else {
                    p.write_char('_')?;
                }
            }
            p.write_char(')')?;
        }
        if n > 0 {
            p.write_str(" iter_args(")?;
            for (i, (a, v)) in args[..n].iter().zip(&self.init_args).enumerate() {
                if i > 0 {
                    p.write_str(", ")?;
                }
                p.value(a.value)?;
                p.write_str(" = ")?;
                p.value(*v)?;
            }
            p.write_char(')')?;
        }
        write!(p, " : {} ", self.iter_space_ty)?;
        // (MLIR's printArrowTypeList writes ` -> `, after the space before it)
        match self.init_args_ty.as_slice() {
            [] => {}
            [t] if !matches!(t, Type::Function(_)) => write!(p, " -> {t}")?,
            ts => write!(p, " -> ({})", Sep(ts, ", "))?,
        }
        p.write_char(' ')?;
        if n > 0 { p.region(self.region, false)? } else { p.region_body(self.region, "sparse_tensor.yield")? }
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for IterateOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for IterateOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let iterator = String::from(p.sigil('%')?);
        p.expect_lit("in")?;
        let iter_space = p.value()?;
        let (mut used, mut crds) = (0u64, Vec::new());
        if p.eat_kw("at") {
            p.expect("(")?;
            let mut i = 0;
            let items = p.list(")", |p| {
                p.ws();
                let item = if p.eat_kw("_") { None } else { Some(String::from(p.sigil('%')?)) };
                Ok(item)
            })?;
            for item in items {
                if let Some(name) = item {
                    used |= 1 << i;
                    crds.push(name);
                }
                i += 1;
            }
        }
        let (names, init_args) = if p.eat_kw("iter_args") { p.bindings()? } else { (Vec::new(), Vec::new()) };
        p.expect(":")?;
        let iter_space_ty = p.ty()?;
        let init_args_ty = if init_args.is_empty() {
            Vec::new()
        } else {
            p.expect("->")?;
            p.results_ty()?
        };
        if init_args_ty.len() != init_args.len() {
            return p.err("a type for each iteration argument");
        }
        let it_ty = iterator_ty(p, &iter_space_ty)?;
        let mut args = Vec::new();
        for (name, t) in names.into_iter().zip(&init_args_ty) {
            args.push((Str::from(name), t.clone(), None));
        }
        for name in crds {
            args.push((Str::from(name), Type::Index, None));
        }
        args.push((Str::from(iterator), it_ty, None));
        let region = p.region_with_entry(args)?;
        p.close_region(region, "sparse_tensor.yield")?;
        let attrs = p.opt_dict()?;
        let crd_used_lvls = Attribute::Int { lit: Str::Owned(format!("{used}")), ty: Some(Type::int(64)) };
        let results = init_args_ty.clone();
        let (__iter_space, __init_args, __crd_used_lvls, __region, __iter_space_ty, __init_args_ty, __results, __attrs, __loc,) = (iter_space, init_args, crd_used_lvls, region, iter_space_ty, init_args_ty, results, attrs, p.opt_loc()?,);
        let op = IterateOp { crd_used_lvls: __crd_used_lvls, ..Default::default() };
        let state = IterateOp::state(IterateOpParts { iter_space: __iter_space, init_args: __init_args, region: __region, iter_space_ty: __iter_space_ty, init_args_ty: __init_args_ty, results: __results }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for IterateOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            if crate::op::operand_group(v, op, "init_args").is_some_and(|n| n != v.ssa().results(op).len()) {
                return {
                    Err("mismatch in number of loop-carried values and defined values".into())
                };
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept iterate_accept_0 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_iterate(%sp : tensor<4x8xf32, #COO>, %i : index, %j : index) -> index {
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %r1 = sparse_tensor.iterate %it1 in %l1 at (%crd) iter_args(%outer = %i): !sparse_tensor.iter_space<#COO, lvls = 0 to 1> -> index {
    sparse_tensor.yield %outer : index
  }
  return %r1 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_iterate(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index) -> index {
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.iterate %arg5 in %0 at(%arg4) iter_args(%arg3 = %arg1) : !sparse_tensor.iter_space<#sparse, lvls = 0>  -> index {
      sparse_tensor.yield %arg3 : index
    }
    return %1 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.iterate"(%0, %arg1) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"(%arg3) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept iterate_accept_1 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>


func.func @sparse_iteration_to_scf(%sp : tensor<4x8xf32, #COO>) -> index {
  %i = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0
      : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %r1 = sparse_tensor.iterate %it1 in %l1 iter_args(%outer = %i): !sparse_tensor.iter_space<#COO, lvls = 0 to 1> -> index {
    %l2 = sparse_tensor.extract_iteration_space %sp at %it1 lvls = 1
        : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 0 to 1> -> !sparse_tensor.iter_space<#COO, lvls = 1>
    %r2 = sparse_tensor.iterate %it2 in %l2 iter_args(%inner = %outer): !sparse_tensor.iter_space<#COO, lvls = 1 to 2> -> index {
      %k = arith.addi %inner, %c1 : index
      sparse_tensor.yield %k : index
    }
    sparse_tensor.yield %r2 : index
  }
  return %r1 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_iteration_to_scf(%arg0: tensor<4x8xf32, #sparse>) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.iterate %arg2 in %0 iter_args(%arg1 = %c0) : !sparse_tensor.iter_space<#sparse, lvls = 0>  -> index {
      %2 = sparse_tensor.extract_iteration_space %arg0 at %arg2 lvls = 1 : tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0> -> !sparse_tensor.iter_space<#sparse, lvls = 1>
      %3 = sparse_tensor.iterate %arg4 in %2 iter_args(%arg3 = %arg1) : !sparse_tensor.iter_space<#sparse, lvls = 1>  -> index {
        %4 = arith.addi %arg3, %c1 : index
        sparse_tensor.yield %4 : index
      }
      sparse_tensor.yield %3 : index
    }
    return %1 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>) -> index, sym_name = "sparse_iteration_to_scf"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %3 = "sparse_tensor.iterate"(%2, %0) <{crdUsedLvls = 0 : i64}> ({
    ^bb0(%arg1: index, %arg2: !sparse_tensor.iterator<#sparse, lvls = 0>):
      %4 = "sparse_tensor.extract_iteration_space"(%arg0, %arg2) <{hiLvl = 2 : index, loLvl = 1 : index}> : (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0>) -> !sparse_tensor.iter_space<#sparse, lvls = 1>
      %5 = "sparse_tensor.iterate"(%4, %arg1) <{crdUsedLvls = 0 : i64}> ({
      ^bb0(%arg3: index, %arg4: !sparse_tensor.iterator<#sparse, lvls = 1>):
        %6 = "arith.addi"(%arg3, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "sparse_tensor.yield"(%6) : (index) -> ()
      }) : (!sparse_tensor.iter_space<#sparse, lvls = 1>, index) -> index
      "sparse_tensor.yield"(%5) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify iterate_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.iterate"(%0) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"(%arg3) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'sparse_tensor.iterate' op mismatch in number of loop-carried values and defined values"#,
        }
        accept iterate_variant5_hand_cover_0 {
            input: r#"#COO = #sparse_tensor.encoding<{ map = (i, j) -> (i : compressed(nonunique), j : singleton(soa)) }>
func.func @f(%sp: tensor<4x8xf32, #COO>) {
  %l = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  sparse_tensor.iterate %it in %l at(%c) : !sparse_tensor.iter_space<#COO, lvls = 0> {
  }
  return
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @f(%arg0: tensor<4x8xf32, #sparse>) {
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    sparse_tensor.iterate %arg2 in %0 at(%arg1) : !sparse_tensor.iter_space<#sparse, lvls = 0>  {
    }
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    "sparse_tensor.iterate"(%0) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg1: index, %arg2: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"() : () -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for IterateOp<'a> {}
