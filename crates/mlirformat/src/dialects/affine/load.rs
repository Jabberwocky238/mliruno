#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[doc = "`affine.load %A[%i + 1]`: the map's results against the operands."]
#[mlir::op(
    "affine.load",
    custom,
    results(result),
    traits(MemRefsNormalizable),
    effects(read(operand = 0)),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "indices" = Tp::Index,
        "result" = Tp::Not(&Tp::Token)
    )
)]
pub struct Load<'a> {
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
impl Print for Load<'_> {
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
        p.value(self.memref)?;
        write!(p, "[{list}]")?;
        p.attr_dict("", &self.attrs, &[])?;
        write!(p, " : {}", self.memref_ty)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Load<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Load<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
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
        let (__memref, __indices, __map, __memref_ty, __indices_ty, __result, __attrs, __loc,) = (memref, indices, map, memref_ty.clone(), Type::Index, result, attrs, p.opt_loc()?,);
        let op = Load { map: __map, ..Default::default() };
        let state = Load::state(p, LoadParts { memref: __memref, indices: __indices, memref_ty: __memref_ty, indices_ty: __indices_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_accept_0 {
            input: r#"func.func @no_memref_op(%arg0: memref<f32>) {
  affine.load %arg0[] : memref<f32>
  return
}
"#,
            custom: r#"module {
  func.func @no_memref_op(%arg0: memref<f32>) {
    %0 = affine.load %arg0[] : memref<f32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> (), sym_name = "no_memref_op"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "affine.load"(%arg0) <{map = #map}> : (memref<f32>) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_1 {
            input: r#"func.func @simplify_zero_dim_map(%in : memref<f32>) -> f32 {
  %out = affine.load %in[] : memref<f32>
  return %out : f32
}
"#,
            custom: r#"module {
  func.func @simplify_zero_dim_map(%arg0: memref<f32>) -> f32 {
    %0 = affine.load %arg0[] : memref<f32>
    return %0 : f32
  }
}

"#,
            generic: r#"#map = affine_map<() -> ()>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> f32, sym_name = "simplify_zero_dim_map"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "affine.load"(%arg0) <{map = #map}> : (memref<f32>) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_accept_2 {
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
        accept load_cover_0 {
            input: r#"func.func @func_dim(%arg0: index, %arg1: memref<?xf32>) {
  affine.load %arg1[%arg0] : memref<?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @func_dim(%arg0: index, %arg1: memref<?xf32>) {
    %0 = affine.load %arg1[%arg0] : memref<?xf32>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (index, memref<?xf32>) -> (), sym_name = "func_dim"}> ({
  ^bb0(%arg0: index, %arg1: memref<?xf32>):
    %0 = "affine.load"(%arg1, %arg0) <{map = #map}> : (memref<?xf32>, index) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
