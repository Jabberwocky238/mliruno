#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use super::_verify::Affine as Rules;
use crate::ShapedKind;

#[doc = "`affine.store %v, %A[%i + 1]`: the value stored where the map says."]
#[mlir::op(
    "affine.store",
    custom,
    results(),
    traits(MemRefsNormalizable),
    effects(write(operand = 1)),
    types(
        "value" = Tp::Not(&Tp::Token),
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index
    ),
    verifier
)]
pub struct Store<'a> {
    #[slot(result, name = "value")]
    pub value: ValueId,
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(indices_ty)]
    pub indices: Vec<ValueId>,
    pub map: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = index)]
    pub indices_ty: Type<'a>,
    #[dtype(el = memref_ty)]
    pub result: Type<'a>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Store<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        let body =
            {
                let alias = |n: &str| p.alias(n).map(String::from);
                map_body(&self.map, &alias)
            };
        let shown =
            body.as_deref().and_then(|b|
                        AffineMap::parse(b)).filter(|m|
                    (m.dims as usize) + (m.syms as usize) ==
                        self.indices.len());
        let Some(map) = shown else { return self.print_generic(p); };
        let texts = indices_texts(p, &self.indices);
        let list = indices_write(&map, &texts);
        if indices_read(&list) !=
                Some((body.clone().unwrap_or_default(), texts)) {
            return self.print_generic(p);
        }
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.value)?;
        p.write_str(", ")?;
        p.value(self.memref)?;
        write!(p, "[{list}]")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Store<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Store<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let value = { let v = p.value()?; p.expect(",")?; v };
        let memref = p.value()?;
        let list = p.group()?;
        let inner = list.get(1..list.len() - 1).unwrap_or_default();
        let Some((body, names)) =
            indices_read(inner) else { return p.err("affine index list") };
        let named =
            p.alias_named(&format!("affine_map<{body}>")).map(String::from);
        let map = indices_attr(&body, named);
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let memref_ty = p.ty()?;
        let Some(Shaped { elem, .. }) =
            memref_ty.shaped() else {
                return p.err("affine memory op: a memref type")
            };
        let result = (**elem).clone();
        let mut indices = Vec::new();
        for n in &names {
            match p.value_named(n) {
                Some(v) => indices.push(v),
                None => return p.err("affine index list: an operand"),
            }
        }
        let (__value, __memref, __indices, __map, __memref_ty, __indices_ty, __result, __attrs, __loc,) = (value, memref, indices, map, memref_ty.clone(), Type::Index, result, attrs, p.opt_loc()?,);
        let op = Store { map: __map, ..Default::default() };
        let state = Store::state(p, StoreParts { value: __value, memref: __memref, indices: __indices, memref_ty: __memref_ty, indices_ty: __indices_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

impl<'a> crate::VerifyOp<'a> for Store<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let typed = __inputs.len() == v.ssa().operands(op).len();
            if typed {
                if let [value, memref, ..] = __inputs.as_slice()
                    && let Some(e) = Rules::elem(memref, ShapedKind::MemRef)
                    && e != value
                {
                    return Err("value to store must have the same type as memref element type".into());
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
        accept store_accept_0 {
            input: r#"func.func @zero_dim(%arg0 : memref<i32>, %arg1 : memref<i32>) {
  %0 = affine.load %arg0[] : memref<i32>
  affine.store %0, %arg1[] : memref<i32>
  return
}
"#,
            custom: r#"module {
  func.func @zero_dim(%arg0: memref<i32>, %arg1: memref<i32>) {
    %0 = affine.load %arg0[] : memref<i32>
    affine.store %0, %arg1[] : memref<i32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<i32>, memref<i32>) -> (), sym_name = "zero_dim"}> ({
  ^bb0(%arg0: memref<i32>, %arg1: memref<i32>):
    %0 = "affine.load"(%arg0) <{map = #map}> : (memref<i32>) -> i32
    "affine.store"(%0, %arg1) <{map = #map}> : (i32, memref<i32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_1 {
            input: r#"func.func @no_fold_of_store(%arg : memref<32xi8>, %holder: memref<memref<?xi8>>) {
  %0 = memref.cast %arg : memref<32xi8> to memref<?xi8>
  affine.store %0, %holder[] : memref<memref<?xi8>>
  return
}
"#,
            custom: r#"module {
  func.func @no_fold_of_store(%arg0: memref<32xi8>, %arg1: memref<memref<?xi8>>) {
    %cast = memref.cast %arg0 : memref<32xi8> to memref<?xi8>
    affine.store %cast, %arg1[] : memref<memref<?xi8>>
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<32xi8>, memref<memref<?xi8>>) -> (), sym_name = "no_fold_of_store"}> ({
  ^bb0(%arg0: memref<32xi8>, %arg1: memref<memref<?xi8>>):
    %0 = "memref.cast"(%arg0) : (memref<32xi8>) -> memref<?xi8>
    "affine.store"(%0, %arg1) <{map = #map}> : (memref<?xi8>, memref<memref<?xi8>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept store_accept_2 {
            input: r#"func.func @vec_rejected_unsupported_block_arg(%A : memref<512xi32>) {
  affine.for %i = 0 to 512 {
    %idx = arith.index_cast %i : index to i32
    affine.store %idx, %A[%i] : memref<512xi32>
  }
  return
}
"#,
            custom: r#"module {
  func.func @vec_rejected_unsupported_block_arg(%arg0: memref<512xi32>) {
    affine.for %arg1 = 0 to 512 {
      %0 = arith.index_cast %arg1 : index to i32
      affine.store %0, %arg0[%arg1] : memref<512xi32>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#map1 = affine_map<() -> (0)>
#map2 = affine_map<() -> (512)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<512xi32>) -> (), sym_name = "vec_rejected_unsupported_block_arg"}> ({
  ^bb0(%arg0: memref<512xi32>):
    "affine.for"() <{lowerBoundMap = #map1, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map2}> ({
    ^bb0(%arg1: index):
      %0 = "arith.index_cast"(%arg1) : (index) -> i32
      "affine.store"(%0, %arg0, %arg1) <{map = #map}> : (i32, memref<512xi32>, index) -> ()
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify store_reject_verify_3 {
            input: r#"func.func @affine_store_wrong_value_type(%C: memref<f32>) {
  %c0 = arith.constant 0 : i32
  "affine.store"(%c0, %C) <{map = affine_map<(i) -> (i)>}> : (i32, memref<f32>) -> ()
  return
}
"#,
            error: r#"'affine.store' op value to store must have the same type as memref element type"#,
        }
    }
}
