#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.mask`: Predicates a maskable vector operation
///
/// The `vector.mask` is a `MaskingOpInterface` operation that predicates the
/// execution of another operation. It takes an `i1` vector mask and an
/// optional passthru vector as arguments.
///
/// A implicitly `vector.yield`-terminated region encloses the operation to be
/// masked. Values used within the region are captured from above. Only one
/// *maskable* operation can be masked with a `vector.mask` operation at a time.
/// An operation is *maskable* if it implements the `MaskableOpInterface`. The
/// terminator yields all results from the maskable operation to the result of
/// this operation. No other values are allowed to be yielded.
///
/// An empty `vector.mask` operation is currently legal to enable optimizations
/// across the `vector.mask` region. However, this might change in the future
/// once vector transformations gain better support for `vector.mask`.
/// TODO: Consider making empty `vector.mask` illegal.
///
/// The vector mask argument holds a bit for each vector lane and determines
/// which vector lanes should execute the maskable operation and which ones
/// should not. The `vector.mask` operation returns the value produced by the
/// masked execution of the nested operation, if any. The masked-off lanes in
/// the result vector are taken from the corresponding lanes of the pass-thru
/// argument, if provided, or left unmodified, otherwise. At this point, 0-D
/// vectors are not supported by `vector.mask`. They may be supported in the
/// future.
///
/// The `vector.mask` operation does not prescribe how a maskable operation
/// should be masked or how a masked operation should be lowered. Masking
/// constraints and some semantic details are provided by each maskable
/// operation through the `MaskableOpInterface`. Lowering of masked operations
/// is implementation defined. For instance, scalarizing the masked operation
/// or executing the operation for the masked-off lanes are valid lowerings as
/// long as the execution of masked-off lanes does not change the observable
/// behavior of the program.
///
/// Examples:
///
/// ```text
///   %0 = vector.mask %mask { vector.reduction <add>, %a : vector<8xi32> into i32 } : vector<8xi1> -> i32
/// ```
///
/// ```text
///   %0 = vector.mask %mask, %passthru { arith.divsi %a, %b : vector<8xi32> } : vector<8xi1> -> vector<8xi32>
/// ```
///
/// ```text
///   vector.mask %mask { vector.transfer_write %val, %t0[%idx] : vector<16xf32>, memref<?xf32> } : vector<16xi1>
/// ```
///
/// ```text
///   vector.mask %mask { vector.transfer_write %val, %t0[%idx] : vector<16xf32>, tensor<?xf32> } : vector<16xi1> -> tensor<?xf32>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "vector.mask",
    verifier,
    custom,
    results(results),
    traits(
        HasRecursiveMemoryEffects,
        NoRegionArguments,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    types(
        "mask" = Tp::And(&[
            Tp::Vector,
            Tp::Rank(
                Cmp::Ge,
                1
            ),
            Tp::Elem(&Tp::Int(
                Some(1),
                Some(Sign::Signless)
            ))
        ]),
        "passthru" = Tp::Not(&Tp::Token),
        "results" = Tp::Not(&Tp::Token)
    )
)]
pub struct MaskOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(passthru_ty)]
    pub passthru: Vec<ValueId>,
    #[region(name = "maskRegion")]
    pub mask_region: RegionId,
    pub mask_ty: Type<'a>,
    pub passthru_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}

/// `vector.mask %m[, %passthru] { op } {..} : mask_ty [-> results]`
impl<'a> crate::Parse<'a> for MaskOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mask = p.value()?;
        let passthru: alloc::vec::Vec<ValueId> = if p.eat(",") { alloc::vec![p.value()?] } else { alloc::vec::Vec::new() };
        let mask_region = p.region()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let mask_ty = p.ty()?;
        let results = if p.eat("->") { crate::op::result_types(p)? } else { alloc::vec::Vec::new() };
        // `{ op }`: one block, its `vector.yield` of the masked op's results implicit
        let masked = p.ssa().blocks(mask_region).first().and_then(|b| p.ssa().last_op(*b));
        let yielded: alloc::vec::Vec<ValueId> = match masked {
            Some(o) if p.ssa().name(o) != "vector.yield" => p.ssa().results(o).to_vec(),
            _ => alloc::vec::Vec::new(),
        };
        p.close_region(mask_region, "vector.yield")?;
        if let Some(y) = p.ssa().blocks(mask_region).first().and_then(|b| p.ssa().last_op(*b))
            && !yielded.is_empty()
            && p.ssa().operands(y).is_empty()
        {
            p.ssa_mut().set_operand_group(y, 0, &yielded);
        }
        let passthru_ty = passthru.iter().map(|_| results.first().cloned().unwrap_or(crate::Type::I1)).collect();
        let mut op = MaskOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let parts = MaskOpParts { mask, passthru, mask_region, mask_ty, passthru_ty, results };
        Ok((op, MaskOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MaskOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = MaskOp::parts(p.ssa(), op);
        if parts.passthru.len() > 1 {
            return p.generic(op);
        }
        let ssa = p.ssa();
        let [b] = p.blocks_of(parts.mask_region)[..] else { return p.generic(op) };
        let ops = p.ops_of(b);
        let inner = match ops.as_slice() {
            [y] if ssa.name(*y) == "vector.yield" => *y,
            [o, y] if ssa.name(*y) == "vector.yield" && ssa.operands(*y) == ssa.results(*o) && ssa.attrs(*y).is_empty() => *o,
            _ => return p.generic(op),
        };
        let attrs = crate::op::visible(p, op, &[]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        p.value(parts.mask)?;
        for v in &parts.passthru {
            p.write_str(", ")?;
            p.value(*v)?;
        }
        p.write_str(" { ")?;
        p.op_body(inner)?;
        p.write_str(" }")?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {}", parts.mask_ty)?;
        if !parts.results.is_empty() {
            p.write_str(" -> ")?;
            crate::op::write_results(p, &parts.results)?;
        }
        Ok(())
    }
}

impl<'a> crate::VerifyOp<'a> for MaskOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            if let Some(&r) = ssa.regions(op).first()
                && let Some(b) = ssa.blocks(r).first()
                && let Some(y) = ssa.last_op(*b)
                && ssa.name(y) == "vector.yield"
                && ssa.operands(y).len() != ssa.results(op).len()
            {
                return Err("expects number of results to match mask region yielded values".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mask_accept_0 {
            input: r#"func.func @empty_vector_mask(%mask : vector<8xi1>) {
  vector.mask %mask { } : vector<8xi1>
  return
}
"#,
            custom: r#"module {
  func.func @empty_vector_mask(%arg0: vector<8xi1>) {
    vector.mask %arg0 { vector.yield } : vector<8xi1>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<8xi1>) -> (), sym_name = "empty_vector_mask"}> ({
  ^bb0(%arg0: vector<8xi1>):
    "vector.mask"(%arg0) ({
      "vector.yield"() : () -> ()
    }) : (vector<8xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mask_accept_1 {
            input: r#"func.func @masked_reduce_or_i8(%arg0: vector<32xi8>, %mask : vector<32xi1>) -> i8 {
  %0 = vector.mask %mask { vector.reduction <or>, %arg0 : vector<32xi8> into i8 } : vector<32xi1> -> i8
  return %0 : i8
}
"#,
            custom: r#"module {
  func.func @masked_reduce_or_i8(%arg0: vector<32xi8>, %arg1: vector<32xi1>) -> i8 {
    %0 = vector.mask %arg1 { vector.reduction <or>, %arg0 : vector<32xi8> into i8 } : vector<32xi1> -> i8
    return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xi8>, vector<32xi1>) -> i8, sym_name = "masked_reduce_or_i8"}> ({
  ^bb0(%arg0: vector<32xi8>, %arg1: vector<32xi1>):
    %0 = "vector.mask"(%arg1) ({
      %1 = "vector.reduction"(%arg0) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<or>}> : (vector<32xi8>) -> i8
      "vector.yield"(%1) : (i8) -> ()
    }) : (vector<32xi1>) -> i8
    "func.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mask_accept_2 {
            input: r#"func.func @masked_reduce_add_i8(%arg0: vector<32xi8>, %mask : vector<32xi1>) -> i8 {
  %0 = vector.mask %mask { vector.reduction <add>, %arg0 : vector<32xi8> into i8 } : vector<32xi1> -> i8
  return %0 : i8
}
"#,
            custom: r#"module {
  func.func @masked_reduce_add_i8(%arg0: vector<32xi8>, %arg1: vector<32xi1>) -> i8 {
    %0 = vector.mask %arg1 { vector.reduction <add>, %arg0 : vector<32xi8> into i8 } : vector<32xi1> -> i8
    return %0 : i8
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<32xi8>, vector<32xi1>) -> i8, sym_name = "masked_reduce_add_i8"}> ({
  ^bb0(%arg0: vector<32xi8>, %arg1: vector<32xi1>):
    %0 = "vector.mask"(%arg1) ({
      %1 = "vector.reduction"(%arg0) <{fastmath = #arith.fastmath<none>, kind = #vector.kind<add>}> : (vector<32xi8>) -> i8
      "vector.yield"(%1) : (i8) -> ()
    }) : (vector<32xi1>) -> i8
    "func.return"(%0) : (i8) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mask_cover_0 {
            input: r#"func.func @no_fold_empty_mask_scalar_result_with_passthru(
    %mask : vector<1xi1>, %passthru : i32, %val : i32) -> i32 {
  %result = vector.mask %mask, %passthru { vector.yield %val : i32 } : vector<1xi1> -> i32
  return %result : i32
}
"#,
            custom: r#"module {
  func.func @no_fold_empty_mask_scalar_result_with_passthru(%arg0: vector<1xi1>, %arg1: i32, %arg2: i32) -> i32 {
    %0 = vector.mask %arg0, %arg1 { vector.yield %arg2 : i32 } : vector<1xi1> -> i32
    return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<1xi1>, i32, i32) -> i32, sym_name = "no_fold_empty_mask_scalar_result_with_passthru"}> ({
  ^bb0(%arg0: vector<1xi1>, %arg1: i32, %arg2: i32):
    %0 = "vector.mask"(%arg0, %arg1) ({
      "vector.yield"(%arg2) : (i32) -> ()
    }) : (vector<1xi1>, i32) -> i32
    "func.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
