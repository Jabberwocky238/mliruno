#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// This operation mirrors LLVM IRs 'getelementptr' operation that is used to
/// perform pointer arithmetic.
///
/// Like in LLVM IR, it is possible to use both constants as well as SSA values
/// as indices. In the case of indexing within a structure, it is required to
/// either use constant indices directly, or supply a constant SSA value.
///
/// The no-wrap flags can be used to specify the low-level pointer arithmetic
/// overflow behavior that LLVM uses after lowering the operation to LLVM IR.
/// Valid options include 'inbounds' (pointer arithmetic must be within object
/// bounds), 'nusw' (no unsigned signed wrap), and 'nuw' (no unsigned wrap).
/// Note that 'inbounds' implies 'nusw' which is ensured by the enum
/// definition. The flags can be set individually or in combination.
///
/// Examples:
///
/// ```mlir
/// // GEP with an SSA value offset
/// %0 = llvm.getelementptr %1[%2] : (!llvm.ptr, i64) -> !llvm.ptr, f32
///
/// // GEP with a constant offset and the inbounds attribute set
/// %0 = llvm.getelementptr inbounds %1[3] : (!llvm.ptr) -> !llvm.ptr, f32
///
/// // GEP with constant offsets into a structure
/// %0 = llvm.getelementptr %1[0, 1]
///    : (!llvm.ptr) -> !llvm.ptr, !llvm.struct<(i32, f32)>
/// ```
///
/// Generic form only (directive `custom<GEPIndices>`).
#[mlir::op(
    "llvm.getelementptr",
    custom,
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods(
        "rawConstantIndices" = C::DenseArray {
            elem: Elem::Int(32),
            order: None,
            min: None
        },
        "elem_type" = C::Type(None)
    ),
    types(
        "base" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ]),
        "dynamicIndices" = Tp::Or(&[
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Elem(&Tp::Int(
                None,
                Some(Sign::Signless)
            ))
        ]),
        "res" = Tp::Or(&[
            Tp::Dialect("llvm.ptr"),
            Tp::Elem(&Tp::Dialect("llvm.ptr"))
        ])
    )
)]
pub struct GEPOp<'a> {
    #[slot(base_ty)]
    pub base: ValueId,
    #[slot(dynamic_indices_ty, name = "dynamicIndices")]
    pub dynamic_indices: Vec<ValueId>,
    #[attr(name = "rawConstantIndices", dense = "i32")]
    pub raw_constant_indices: Attribute<'a>,
    pub elem_type: Attribute<'a>,
    #[attr(name = "noWrapFlags", int = "i32", default = "0", bits = "/|/none=0;inbounds_flag=1;nusw=2;nuw=4;inbounds=3")]
    pub no_wrap_flags: Option<Attribute<'a>>,
    pub base_ty: Type<'a>,
    pub dynamic_indices_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

/// The text of `noWrapFlags`: `inbounds`, `nusw`, `inbounds_flag`, `nuw`, joined by `|`
fn gep_flags(v: i64) -> alloc::string::String {
    let mut parts = alloc::vec::Vec::new();
    match v & (GEP_INBOUNDS_FLAG | GEP_NUSW) {
        3 => parts.push("inbounds"),
        GEP_NUSW => parts.push("nusw"),
        GEP_INBOUNDS_FLAG => parts.push("inbounds_flag"),
        _ => {}
    }
    if v & GEP_NUW != 0 {
        parts.push("nuw");
    }
    parts.join("|")
}

/// `llvm.getelementptr flags %base[%i, 1] {..} : (ptr, i64) -> ptr, elem`
impl<'a> crate::Parse<'a> for GEPOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut flags = 0i64;
        while { p.ws(); p.peek() } != Some(b'%') {
            flags |= match p.ident()? {
                "inbounds" => GEP_INBOUNDS_FLAG | GEP_NUSW,
                "inbounds_flag" => GEP_INBOUNDS_FLAG,
                "nusw" => GEP_NUSW,
                "nuw" => GEP_NUW,
                "none" => 0,
                other => return p.err(alloc::format!("unknown getelementptr flag {other}")),
            };
            p.eat("|");
        }
        let base = p.value()?;
        p.expect("[")?;
        let items = p.list("]", |p| {
            if { p.ws(); p.peek() } == Some(b'%') {
                return Ok(Err(p.value()?));
            }
            let neg = p.eat("-");
            let v: i64 = p.number()?;
            Ok(Ok(if neg { -v } else { v }))
        })?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        p.expect(",")?;
        let elem = p.ty()?;
        let (mut dynamic_indices, mut raw) = (alloc::vec::Vec::new(), alloc::vec::Vec::new());
        for item in items {
            match item {
                Ok(k) => raw.push(k),
                Err(v) => {
                    raw.push(DYNAMIC_INDEX);
                    dynamic_indices.push(v);
                }
            }
        }
        dict.push(crate::op::named("elem_type", Attribute::Type(elem)));
        dict.push(crate::op::named("rawConstantIndices", Attribute::dense_i32(&raw)));
        dict.push(crate::op::named("noWrapFlags", Attribute::Int { lit: Str::Owned(alloc::format!("{flags}")), ty: Some(Type::int(32)) }));
        let mut op = GEPOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let mut inputs = ty.inputs.into_iter();
        let base_ty = inputs.next().unwrap_or(Type::NoneType);
        let res = ty.results.into_iter().next().unwrap_or(Type::NoneType);
        let parts = GEPOpParts { base, dynamic_indices, base_ty, dynamic_indices_ty: inputs.collect(), res };
        Ok((op, GEPOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for GEPOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = GEPOp::parts(p.ssa(), op);
        let (Some(raw), Attribute::Type(elem)) = (self.raw_constant_indices.dense_values(), &self.elem_type) else { return p.generic(op) };
        let flags = gep_flags(match &self.no_wrap_flags {
            Some(Attribute::Int { lit, .. }) => lit.trim().parse().unwrap_or(0),
            _ => 0,
        });
        if raw.iter().filter(|&&i| i == DYNAMIC_INDEX).count() != parts.dynamic_indices.len() {
            return p.generic(op);
        }
        let attrs = crate::op::visible(p, op, &["elem_type", "noWrapFlags", "rawConstantIndices"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        p.write_char(' ')?;
        if !flags.is_empty() {
            write!(p, "{flags} ")?;
        }
        p.value(parts.base)?;
        p.write_char('[')?;
        let mut next = parts.dynamic_indices.iter();
        for (i, &k) in raw.iter().enumerate() {
            p.write_str(if i > 0 { ", " } else { "" })?;
            match (k, next.clone().next()) {
                (DYNAMIC_INDEX, Some(v)) => {
                    next.next();
                    p.value(*v)?;
                }
                _ => write!(p, "{k}")?,
            }
        }
        p.write_char(']')?;
        p.attr_dict("", &attrs, &[])?;
        p.write_str(" : (")?;
        write!(p, "{}", parts.base_ty)?;
        for t in &parts.dynamic_indices_ty {
            write!(p, ", {t}")?;
        }
        write!(p, ") -> {}, {elem}", parts.res)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept getelementptr_accept_0 {
            input: r#"llvm.func @fold_gep(%x : !llvm.ptr) -> !llvm.ptr {
  %c0 = arith.constant 0 : i32
  %c = llvm.getelementptr %x[%c0] : (!llvm.ptr, i32) -> !llvm.ptr, i8
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c0_i32 = arith.constant 0 : i32
    %0 = llvm.getelementptr %arg0[%c0_i32] : (!llvm.ptr, i32) -> !llvm.ptr, i8
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_accept_1 {
            input: r#"llvm.func @fold_gep_canon(%x : !llvm.ptr) -> !llvm.ptr {
  %c2 = arith.constant 2 : i32
  %c = llvm.getelementptr %x[%c2] : (!llvm.ptr, i32) -> !llvm.ptr, i8
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep_canon(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c2_i32 = arith.constant 2 : i32
    %0 = llvm.getelementptr %arg0[%c2_i32] : (!llvm.ptr, i32) -> !llvm.ptr, i8
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep_canon", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 2 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_accept_2 {
            input: r#"llvm.func @fold_gep_neg(%x : !llvm.ptr) -> !llvm.ptr {
  %c0 = arith.constant 0 : i32
  %0 = llvm.getelementptr inbounds %x[%c0, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(i32, i32)>
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_gep_neg(%arg0: !llvm.ptr) -> !llvm.ptr {
    %c0_i32 = arith.constant 0 : i32
    %0 = llvm.getelementptr inbounds %arg0[%c0_i32, 1] : (!llvm.ptr, i32) -> !llvm.ptr, !llvm.struct<(i32, i32)>
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_gep_neg", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "llvm.getelementptr"(%arg0, %0) <{elem_type = !llvm.struct<(i32, i32)>, noWrapFlags = 3 : i32, rawConstantIndices = array<i32: -2147483648, 1>}> : (!llvm.ptr, i32) -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept getelementptr_cover_0 {
            input: r#"llvm.func @index_in_padding(%arg: i16) {
  %0 = llvm.mlir.constant(1 : i32) : i32
  %1 = llvm.alloca %0 x !llvm.struct<"foo", (i16, i32)> : (i32) -> !llvm.ptr
  %2 = llvm.getelementptr %1[2] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.store %arg, %2 : i16, !llvm.ptr
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @index_in_padding(%arg0: i16) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    %1 = llvm.alloca %0 x !llvm.struct<"foo", (i16, i32)> : (i32) -> !llvm.ptr
    %2 = llvm.getelementptr %1[2] : (!llvm.ptr) -> !llvm.ptr, i8
    llvm.store %arg0, %2 : i16, !llvm.ptr
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i16)>, linkage = #llvm.linkage<external>, sym_name = "index_in_padding", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i16):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    %1 = "llvm.alloca"(%0) <{elem_type = !llvm.struct<"foo", (i16, i32)>}> : (i32) -> !llvm.ptr
    %2 = "llvm.getelementptr"(%1) <{elem_type = i8, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 2>}> : (!llvm.ptr) -> !llvm.ptr
    "llvm.store"(%arg0, %2) <{ordering = 0 : i64}> : (i16, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
