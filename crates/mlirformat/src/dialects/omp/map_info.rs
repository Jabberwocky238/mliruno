#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// The MapInfoOp captures information relating to individual OpenMP map clauses
/// that are applied to certain OpenMP directives such as Target and Target Data.
///
/// For example, the map type modifier; such as from, tofrom and to, the variable
/// being captured or the bounds of an array section being mapped.
///
/// It can be used to capture both implicit and explicit map information, where
/// explicit is an argument directly specified to an OpenMP map clause or implicit
/// where a variable is utilised in a target region but is defined externally to
/// the target region.
///
/// This map information is later used to aid the lowering of the target operations
/// they are attached to providing argument input and output context for kernels
/// generated or the target data mapping environment.
///
/// Example (Fortran):
///
/// ```text
/// integer :: index
/// !$target map(to: index)
/// ```
/// =>
/// ```mlir
/// omp.map.info var_ptr(%index_ssa : ref<i32>, i32) map_type(to) map_capture_type(ByRef)
///   name(index)
/// ```
///
/// Description of arguments:
/// - `var_ptr`: The address of variable to copy.
/// - `var_ptr_type`: The type of the variable (`var_ptr`) to copy.
/// - 'map_type': OpenMP map type for this map capture, for example: from, to and
///    always. It's a bitfield composed of the OpenMP runtime flags stored in
///    OpenMPOffloadMappingFlags.
/// - 'map_capture_type': Capture type for the variable e.g. this, byref, byvalue, byvla
///    this can affect how the variable is lowered.
/// - `var_ptr_ptr`: Used when the variable being copied is a fortran, C or C++ pointer,
///    with this field referring to the base address of the pointer. If the `var_ptr_ptr`
///    field is present, a corresponding `var_ptr_ptr_type` must also be present.
/// - `var_ptr_ptr_type`: Used when the variable being copied is a fortran, C or
///    C++ pointer, with this field referring to the underlying type of the pointed
///    to data. If the `var_ptr_ptr_type` field is present, a corresponding `var_ptr_ptr`
///    must also be present.
/// - `members`: Used to indicate mapped child members for the current MapInfoOp,
///    represented as other MapInfoOp's, utilised in cases where a parent structure
///    type and members of the structure type are being mapped at the same time.
///    For example: map(to: parent, parent->member, parent->member2[:10])
/// - `members_index`: Used to indicate the ordering of members within the containing
///    parent (generally a record type such as a structure, class or derived type),
///    e.g. struct {int x, float y, double z}, x would be 0, y would be 1, and z
///    would be 2. This aids the mapping.
/// - `bounds`: Used when copying slices of array's, pointers or pointer members of
///    objects (e.g. derived types or classes), indicates the bounds to be copied
///    of the variable. When it's an array slice it is in rank order where rank 0
///    is the inner-most dimension.
/// - 'mapper_id': OpenMP mapper map type modifier for this map capture. It's used to
///    specify a user defined mapper to be used for mapping.
/// - `name`: Holds the name of variable as specified in user clause (including bounds).
/// - `partial_map`: The record type being mapped will not be mapped in its entirety,
///    it may be used however, in a mapping to bind it's mapped components together.
///
/// Generic form only (directive `custom<MapClause>`).
#[mlir::op(
    "omp.map.info",
    custom,
    results(omp_ptr),
    traits(AttrSizedOperandSegments),
    ods(
        "var_ptr_type" = C::Type(None),
        "map_type" = C::Dialect("omp.clause_map_flags"),
        "map_capture_type" = C::DialectCases(
            "omp.variable_capture_kind",
            Pick::OneOf(&[
                "This",
                "ByRef",
                "ByCopy",
                "VLAType"
            ])
        ),
        "var_ptr_ptr_type" = C::Type(None),
        "mapper_id" = C::FlatSymbolRef,
        "name" = C::Str,
        "partial_map" = C::Bool
    ),
    types(
        "var_ptr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "var_ptr_ptr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "members" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ]),
        "bounds" = Tp::Dialect("omp.map_bounds_ty"),
        "omp_ptr" = Tp::Or(&[
            Tp::MemRef,
            Tp::Dialect("llvm.ptr")
        ])
    )
)]
pub struct MapInfoOp<'a> {
    #[slot(var_ptr_ty)]
    pub var_ptr: ValueId,
    #[slot(var_ptr_ptr_ty)]
    pub var_ptr_ptr: Vec<ValueId>,
    #[slot(members_ty)]
    pub members: Vec<ValueId>,
    #[slot(bounds_ty)]
    pub bounds: Vec<ValueId>,
    pub var_ptr_type: Attribute<'a>,
    #[attr(dialect = "omp<clause_map_flags")]
    pub map_type: Attribute<'a>,
    #[attr(dialect = "omp<variable_capture_kind")]
    pub map_capture_type: Attribute<'a>,
    pub var_ptr_ptr_type: Option<Attribute<'a>>,
    pub members_index: Option<Attribute<'a>>,
    pub mapper_id: Option<Attribute<'a>>,
    pub name: Option<Attribute<'a>>,
    #[attr(default = "false")]
    pub partial_map: Option<Attribute<'a>>,
    pub var_ptr_ty: Type<'a>,
    pub var_ptr_ptr_ty: Vec<Type<'a>>,
    pub members_ty: Vec<Type<'a>>,
    #[dtype(is = "!omp.map_bounds_ty")]
    pub bounds_ty: Type<'a>,
    pub omp_ptr: Type<'a>,
}

/// `%x = omp.map.info var_ptr(%p : t, e) map_clauses(to) capture(ByRef) [var_ptr_ptr(..)]
/// [mapper(@m)] [members(%a : [0] : t)] [bounds(%b)] -> t {..}`
impl<'a> crate::Parse<'a> for MapInfoOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut op = MapInfoOp::default();
        p.expect_lit("var_ptr")?;
        p.expect("(")?;
        let (var_ptr, var_ptr_ty) = super::typed(p)?;
        p.expect(",")?;
        op.var_ptr_type = Attribute::Type(p.ty()?);
        p.expect(")")?;
        p.expect_lit("map_clauses")?;
        p.expect("(")?;
        let mut bits = 0u32;
        super::each(p, |p| {
            let w = p.ident()?;
            let set = |f: &str| super::MAP_FLAGS.iter().position(|x| *x == f).map_or(0, |i| 1u32 << i);
            bits |= match w {
                "tofrom" => set("to") | set("from"),
                "delete" => set("del"),
                "private" => set("priv"),
                w => set(w),
            };
            Ok(())
        })?;
        let flags: Vec<&str> = super::MAP_FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect();
        op.map_type = super::attr_of(&alloc::format!("#omp<clause_map_flags {}>", if flags.is_empty() { alloc::string::String::from("none") } else { flags.join("|") }));
        p.expect_lit("capture")?;
        p.expect("(")?;
        let c = p.ident()?;
        op.map_capture_type = super::omp_enum("variable_capture_kind", c, true);
        p.expect(")")?;
        let (mut var_ptr_ptr, mut var_ptr_ptr_ty) = (Vec::new(), Vec::new());
        let (mut members, mut members_ty, mut bounds) = (Vec::new(), Vec::new(), Vec::new());
        loop {
            if p.eat_kw("var_ptr_ptr") {
                p.expect("(")?;
                let (v, t) = super::typed(p)?;
                var_ptr_ptr.push(v);
                var_ptr_ptr_ty.push(t);
                p.expect(",")?;
                op.var_ptr_ptr_type = Some(Attribute::Type(p.ty()?));
                p.expect(")")?;
            } else if p.eat_kw("mapper") {
                p.expect("(")?;
                op.mapper_id = Some(p.attr()?);
                p.expect(")")?;
            } else if p.eat_kw("members") {
                p.expect("(")?;
                members = crate::op::values(p)?;
                p.expect(":")?;
                let mut idx = Vec::new();
                loop {
                    p.expect("[")?;
                    let mut one = Vec::new();
                    while !p.eat("]") {
                        let n: i64 = p.number()?;
                        one.push(alloc::format!("{n}"));
                        p.eat(",");
                    }
                    idx.push(alloc::format!("[{}]", one.join(", ")));
                    if !p.eat(",") {
                        break;
                    }
                }
                op.members_index = Some(super::attr_of(&alloc::format!("[{}]", idx.join(", "))));
                p.expect(":")?;
                members_ty = crate::op::types(p)?;
                p.expect(")")?;
            } else if p.eat_kw("bounds") {
                p.expect("(")?;
                bounds = crate::op::values(p)?;
                p.expect(")")?;
            } else {
                break;
            }
        }
        p.expect("->")?;
        let omp_ptr = p.ty()?;
        let dict = p.opt_dict()?;
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        let bounds_ty = crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read("!omp.map_bounds_ty", |q| q.ty()).map(|t| t.owned())?;
        let parts = MapInfoOpParts { var_ptr, var_ptr_ptr, members, bounds, var_ptr_ty, var_ptr_ptr_ty, members_ty, bounds_ty, omp_ptr };
        Ok((op, MapInfoOp::state(parts.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for MapInfoOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        match self.text(op, p) {
            Some((s, attrs)) => {
                p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
                p.write_str(&s)?;
                p.attr_dict("", &attrs, &[])?;
                p.loc(&None)
            }
            None => p.generic(op),
        }
    }
}

impl<'a> MapInfoOp<'a> {
    /// The custom form's text after the name (up to the dictionary) and the attributes left to it
    fn text<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &crate::Printer<'_, '_, 'a, O>) -> Option<(alloc::string::String, Vec<NamedAttr<'a>>)> {
        let parts = MapInfoOp::parts(p.ssa(), op);
        let Attribute::Type(e) = &self.var_ptr_type else { return None };
        let Attribute::Extended { ext, .. } = &self.map_type else { return None };
        let flags = ext.body.as_deref()?.strip_prefix("<clause_map_flags ")?.strip_suffix('>')?;
        let bits = flags.split('|').map(|f| super::MAP_FLAGS.iter().position(|x| *x == f).map(|i| 1u32 << i).or((f == "none").then_some(0))).sum::<Option<u32>>()?;
        let capture = super::case_of(&self.map_capture_type, "variable_capture_kind")?;
        let t = |x: ValueId| p.value_text(x);
        let mut s = alloc::format!(" var_ptr({} : {}, {e}) map_clauses({}) capture({capture})", t(parts.var_ptr), parts.var_ptr_ty, super::map_words(bits).join(", "));
        if let (Some(x), Some(tx)) = (parts.var_ptr_ptr.first(), parts.var_ptr_ptr_ty.first()) {
            let Some(Attribute::Type(e2)) = &self.var_ptr_ptr_type else { return None };
            s += &alloc::format!(" var_ptr_ptr({} : {tx}, {e2})", t(*x));
        }
        if let Some(m) = &self.mapper_id {
            s += &alloc::format!(" mapper({m})");
        }
        if !parts.members.is_empty() {
            let Some(Attribute::Array(idx)) = &self.members_index else { return None };
            let idx: Vec<alloc::string::String> = idx
                .iter()
                .map(|a| match a {
                    Attribute::Array(xs) => xs.iter().map(|x| x.int().ok().map(|n| alloc::format!("{n}"))).collect::<Option<Vec<_>>>().map(|xs| alloc::format!("[{}]", xs.join(", "))),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            s += &alloc::format!(" members({} : {} : {})", parts.members.iter().map(|x| t(*x)).collect::<Vec<_>>().join(", "), idx.join(", "), crate::Sep(&parts.members_ty, ", "));
        }
        if !parts.bounds.is_empty() {
            s += &alloc::format!(" bounds({})", parts.bounds.iter().map(|x| t(*x)).collect::<Vec<_>>().join(", "));
        }
        s += &alloc::format!(" -> {}", parts.omp_ptr);
        let mut elide = alloc::vec!["operandSegmentSizes", "var_ptr_type", "map_type", "map_capture_type", "var_ptr_ptr_type", "mapper_id", "members_index"];
        if matches!(self.partial_map, Some(Attribute::Bool(false))) {
            elide.push("partial_map");
        }
        Some((s, crate::op::visible(p, op, &elide)))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept map_info_accept_0 {
            input: r#"llvm.func @_QPomp_target_data_region(%a : !llvm.ptr, %i : !llvm.ptr) {
  %1 = omp.map.info var_ptr(%a : !llvm.ptr, !llvm.array<1024 x i32>)   map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
  omp.target_data map_entries(%1 : !llvm.ptr) {
    %2 = llvm.mlir.constant(10 : i32) : i32
    llvm.store %2, %i : i32, !llvm.ptr
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @_QPomp_target_data_region(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.array<1024 x i32>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%0 : !llvm.ptr) {
      %1 = llvm.mlir.constant(10 : i32) : i32
      llvm.store %1, %arg1 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPomp_target_data_region", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.array<1024 x i32>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %1 = "llvm.mlir.constant"() <{value = 10 : i32}> : () -> i32
      "llvm.store"(%1, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept map_info_accept_1 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPomp_target_is_device_ptr(%arg0 : !llvm.ptr) {
    %map = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.ptr)
        map_clauses(is_device_ptr) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target kernel_type(generic) map_entries(%map -> %ptr_arg : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPomp_target_is_device_ptr(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.ptr) map_clauses(is_device_ptr) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.target kernel_type(generic) map_entries(%0 -> %arg1 : !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPomp_target_is_device_ptr", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags is_device_ptr>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.ptr}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%0) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg1: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept map_info_accept_2 {
            input: r#"func.func @omp_target_exit_data_map_iterated(%lb : index, %ub : index, %step : index,
                                              %addr : !llvm.ptr) -> () {
  %it = omp.iterator(%iv: index) = (%lb to %ub step %step) {
    %m = omp.map.info var_ptr(%addr : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
    omp.yield(%m : !llvm.ptr)
  } -> !omp.iterated<!llvm.ptr>

  omp.target_exit_data map_iterated(%it : !omp.iterated<!llvm.ptr>) {}
  return
}
"#,
            custom: r#"module {
  func.func @omp_target_exit_data_map_iterated(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr) {
    %0 = omp.iterator(%arg4: index) = (%arg0 to %arg1 step %arg2) {
      %1 = omp.map.info var_ptr(%arg3 : !llvm.ptr, i32) map_clauses(from) capture(ByRef) -> !llvm.ptr {name = ""}
      omp.yield(%1 : !llvm.ptr)
    } -> !omp.iterated<!llvm.ptr>
    omp.target_exit_data map_iterated(%0 : !omp.iterated<!llvm.ptr>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, index, index, !llvm.ptr) -> (), sym_name = "omp_target_exit_data_map_iterated"}> ({
  ^bb0(%arg0: index, %arg1: index, %arg2: index, %arg3: !llvm.ptr):
    %0 = "omp.iterator"(%arg0, %arg1, %arg2) <{operandSegmentSizes = array<i32: 1, 1, 1>}> ({
    ^bb0(%arg4: index):
      %1 = "omp.map.info"(%arg3) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
      "omp.yield"(%1) : (!llvm.ptr) -> ()
    }) : (index, index, index) -> !omp.iterated<!llvm.ptr>
    "omp.target_exit_data"(%0) <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 1>}> : (!omp.iterated<!llvm.ptr>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept map_info_cover_0 {
            input: r#"module attributes {omp.target_triples = ["dummy-target-triple"]} {
  llvm.func @_QPfoo() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr
    omp.target kernel_type(generic) nowait map_entries(%2 -> %arg0 : !llvm.ptr) {
      %3 = llvm.mlir.constant(2 : i32) : i32
      llvm.store %3, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["dummy-target-triple"]} {
  llvm.func @_QPfoo() {
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.alloca %0 x i32 : (i64) -> !llvm.ptr
    %2 = omp.map.info var_ptr(%1 : !llvm.ptr, i32) map_clauses(implicit) capture(ByCopy) -> !llvm.ptr
    omp.target kernel_type(generic) nowait map_entries(%2 -> %arg0 : !llvm.ptr) {
      %3 = llvm.mlir.constant(2 : i32) : i32
      llvm.store %3, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void ()>, linkage = #llvm.linkage<external>, sym_name = "_QPfoo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %1 = "llvm.alloca"(%0) <{elem_type = i32}> : (i64) -> !llvm.ptr
    %2 = "omp.map.info"(%1) <{map_capture_type = #omp<variable_capture_kind(ByCopy)>, map_type = #omp<clause_map_flags implicit>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    "omp.target"(%2) <{kernel_type = #omp<kernel_type(generic)>, nowait, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0>}> ({
    ^bb0(%arg0: !llvm.ptr):
      %3 = "llvm.mlir.constant"() <{value = 2 : i32}> : () -> i32
      "llvm.store"(%3, %arg0) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["dummy-target-triple"]} : () -> ()

"#,
        }
        accept map_info_cover_1 {
            input: r#"func.func @omp_targets_is_allocatable(%arg0: !llvm.ptr, %arg1: !llvm.ptr) -> () {
  %mapv1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
  %mapv2 = omp.map.info var_ptr(%arg1 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>)   map_clauses(tofrom) capture(ByRef) members(%mapv1 : [0] : !llvm.ptr) -> !llvm.ptr {name = ""}
  omp.target kernel_type(generic) map_entries(%mapv1 -> %arg2, %mapv2 -> %arg3 : !llvm.ptr, !llvm.ptr) {
    omp.terminator
  }
  return
}
"#,
            custom: r#"module {
  func.func @omp_targets_is_allocatable(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, i32) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr {name = ""}
    %1 = omp.map.info var_ptr(%arg1 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>) map_clauses(tofrom) capture(ByRef) members(%0 : [0] : !llvm.ptr) -> !llvm.ptr {name = ""}
    omp.target kernel_type(generic) map_entries(%0 -> %arg2, %1 -> %arg3 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr, !llvm.ptr) -> (), sym_name = "omp_targets_is_allocatable"}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = i32}> : (!llvm.ptr) -> !llvm.ptr
    %1 = "omp.map.info"(%arg1, %0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, members_index = [[0]], name = "", operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%0, %1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept map_info_cover_2 {
            input: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @test_select_gen(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%arg1 : !llvm.ptr, i32) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>) map_clauses(to) capture(ByRef) members(%0 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%0 -> %arg2, %1 -> %arg3 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @test_select_gen(%arg0: !llvm.ptr, %arg1: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>) map_clauses(tofrom) capture(ByRef) var_ptr_ptr(%arg1 : !llvm.ptr, i32) -> !llvm.ptr
    %1 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>) map_clauses(to) capture(ByRef) members(%0 : [0] : !llvm.ptr) -> !llvm.ptr
    omp.target kernel_type(generic) map_entries(%0 -> %arg2, %1 -> %arg3 : !llvm.ptr, !llvm.ptr) {
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr)>, linkage = #llvm.linkage<external>, sym_name = "test_select_gen", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    %0 = "omp.map.info"(%arg0, %arg1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 1, 0, 0>, partial_map = false, var_ptr_ptr_type = i32, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    %1 = "omp.map.info"(%arg0, %0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to>, members_index = [[0]], operandSegmentSizes = array<i32: 1, 0, 1, 0>, partial_map = false, var_ptr_type = !llvm.struct<(ptr, i64, i32, i8, i8, i8, i8)>}> : (!llvm.ptr, !llvm.ptr) -> !llvm.ptr
    "omp.target"(%0, %1) <{kernel_type = #omp<kernel_type(generic)>, operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0>}> ({
    ^bb0(%arg2: !llvm.ptr, %arg3: !llvm.ptr):
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr, !llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.is_target_device = false, omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept map_info_cover_3 {
            input: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_data_region(%0 : !llvm.ptr) {
    %1 = llvm.mlir.constant(1023 : index) : i64
    %2 = llvm.mlir.constant(0 : index) : i64
    %3 = llvm.mlir.constant(1024 : index) : i64
    %4 = llvm.mlir.constant(1 : index) : i64
    %5 = omp.map.bounds   lower_bound(%2 : i64) upper_bound(%1 : i64) extent(%3 : i64) stride(%4 : i64) start_idx(%4 : i64)
    %6 = omp.map.info var_ptr(%0 : !llvm.ptr, !llvm.array<1024 x i32>)   map_clauses(from) capture(ByRef) bounds(%5)  -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%6 : !llvm.ptr) {
      %7 = llvm.mlir.constant(99 : i32) : i32
      %8 = llvm.mlir.constant(1 : i64) : i64
      %9 = llvm.mlir.constant(1 : i64) : i64
      %10 = llvm.mlir.constant(0 : i64) : i64
      %11 = llvm.getelementptr %0[0, %10] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1024 x i32>
      llvm.store %7, %11 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}
"#,
            custom: r#"module attributes {omp.target_triples = ["amdgcn-amd-amdhsa"]} {
  llvm.func @_QPopenmp_target_data_region(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1023 : index) : i64
    %1 = llvm.mlir.constant(0 : index) : i64
    %2 = llvm.mlir.constant(1024 : index) : i64
    %3 = llvm.mlir.constant(1 : index) : i64
    %4 = omp.map.bounds lower_bound(%1 : i64) upper_bound(%0 : i64) extent(%2 : i64) stride(%3 : i64) start_idx(%3 : i64)
    %5 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.array<1024 x i32>) map_clauses(from) capture(ByRef) bounds(%4) -> !llvm.ptr {name = ""}
    omp.target_data map_entries(%5 : !llvm.ptr) {
      %6 = llvm.mlir.constant(99 : i32) : i32
      %7 = llvm.mlir.constant(1 : i64) : i64
      %8 = llvm.mlir.constant(1 : i64) : i64
      %9 = llvm.mlir.constant(0 : i64) : i64
      %10 = llvm.getelementptr %arg0[0, %9] : (!llvm.ptr, i64) -> !llvm.ptr, !llvm.array<1024 x i32>
      llvm.store %6, %10 : i32, !llvm.ptr
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "_QPopenmp_target_data_region", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1023 : index}> : () -> i64
    %1 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %2 = "llvm.mlir.constant"() <{value = 1024 : index}> : () -> i64
    %3 = "llvm.mlir.constant"() <{value = 1 : index}> : () -> i64
    %4 = "omp.map.bounds"(%1, %0, %2, %3, %3) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1>, stride_in_bytes = false}> : (i64, i64, i64, i64, i64) -> !omp.map_bounds_ty
    %5 = "omp.map.info"(%arg0, %4) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags from>, name = "", operandSegmentSizes = array<i32: 1, 0, 0, 1>, partial_map = false, var_ptr_type = !llvm.array<1024 x i32>}> : (!llvm.ptr, !omp.map_bounds_ty) -> !llvm.ptr
    "omp.target_data"(%5) <{operandSegmentSizes = array<i32: 0, 0, 1, 0, 0, 0>}> ({
      %6 = "llvm.mlir.constant"() <{value = 99 : i32}> : () -> i32
      %7 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
      %8 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
      %9 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
      %10 = "llvm.getelementptr"(%arg0, %9) <{elem_type = !llvm.array<1024 x i32>, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: 0, -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
      "llvm.store"(%6, %10) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : (!llvm.ptr) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) {omp.target_triples = ["amdgcn-amd-amdhsa"]} : () -> ()

"#,
        }
        accept map_info_variant_hand_cover_0 {
            input: r#"omp.declare_mapper @m : !llvm.struct<(i32)> {
^bb0(%p: !llvm.ptr):
  %0 = omp.map.info var_ptr(%p : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
  omp.declare_mapper.info map_entries(%0 : !llvm.ptr)
}
func.func @f(%p: !llvm.ptr) {
  %0 = omp.map.info var_ptr(%p : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) mapper(@m) -> !llvm.ptr
  return
}
"#,
            custom: r#"module {
  omp.declare_mapper @m : !llvm.struct<(i32)> {
  ^bb0(%arg0: !llvm.ptr):
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) -> !llvm.ptr
    omp.declare_mapper.info map_entries(%0 : !llvm.ptr)
  }
  func.func @f(%arg0: !llvm.ptr) {
    %0 = omp.map.info var_ptr(%arg0 : !llvm.ptr, !llvm.struct<(i32)>) map_clauses(tofrom) capture(ByRef) mapper(@m) -> !llvm.ptr
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.declare_mapper"() <{sym_name = "m", type = !llvm.struct<(i32)>}> ({
  ^bb0(%arg1: !llvm.ptr):
    %1 = "omp.map.info"(%arg1) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(i32)>}> : (!llvm.ptr) -> !llvm.ptr
    "omp.declare_mapper.info"(%1) <{operandSegmentSizes = array<i32: 1, 0>}> : (!llvm.ptr) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!llvm.ptr) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "omp.map.info"(%arg0) <{map_capture_type = #omp<variable_capture_kind(ByRef)>, map_type = #omp<clause_map_flags to|from>, mapper_id = @m, operandSegmentSizes = array<i32: 1, 0, 0, 0>, partial_map = false, var_ptr_type = !llvm.struct<(i32)>}> : (!llvm.ptr) -> !llvm.ptr
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
