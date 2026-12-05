#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.private`: Provides declaration of [first]private logic.
///
/// This operation provides a declaration of how to implement the
/// [first]privatization of a variable. The dialect users should provide
/// which type should be allocated for this variable. The allocated (usually by
/// alloca) variable is passed to the initialization region which does everything
/// else (e.g. initialization of Fortran runtime descriptors). Information about
/// how to initialize the copy from the original item should be given in the
/// copy region, and if needed, how to deallocate memory (allocated by the
/// initialization region) in the dealloc region.
///
/// Examples:
///
/// * `private(x)` would not need any regions because no initialization is
///   required by the standard for i32 variables and this is not firstprivate.
/// ```mlir
/// omp.private {type = private} @x.privatizer : i32
/// ```
///
/// * `firstprivate(x)` would be emitted as:
/// ```mlir
/// omp.private {type = firstprivate} @x.privatizer : i32 copy {
/// ^bb0(%arg0: !fir.ref<i32>, %arg1: !fir.ref<i32>):
/// // %arg0 is the original host variable.
/// // %arg1 represents the memory allocated for this private variable.
/// ... copy from host to the privatized clone ....
/// omp.yield(%arg1 : !fir.ref<i32>)
/// }
/// ```
///
/// * `private(x)` for "allocatables" would be emitted as:
/// ```mlir
/// omp.private {type = private} @x.privatizer : !some.type init {
/// ^bb0(%arg0: !some.pointer<!some.type>, %arg1: !some.pointer<!some.type>):
/// // initialize %arg1, using %arg0 as a mold for allocations.
/// // For example if %arg0 is a heap allocated array with a runtime determined
/// // length and !some.type is a runtime type descriptor, the init region
/// // will read the array length from %arg0, and heap allocate an array of the
/// // right length and initialize %arg1 to contain the array allocation and
/// // length.
/// omp.yield(%arg1 : !some.pointer<!some.type>)
/// } dealloc {
/// ^bb0(%arg0: !some.pointer<!some.type>):
/// // ... deallocate memory allocated by the init region...
/// // In the example above, this will free the heap allocated array data.
/// omp.yield
/// }
/// ```
///
/// There are no restrictions on the body except for:
/// - The `dealloc` regions has a single argument.
/// - The `init` & `copy` regions have 2 arguments.
/// - All three regions are terminated by `omp.yield` ops.
/// The above restrictions and other obvious restrictions (e.g. verifying the
/// type of yielded values) are verified by the custom op verifier. The actual
/// contents of the blocks inside all regions are not verified.
///
/// Instances of this op would then be used by ops that model directives that
/// accept data-sharing attribute clauses.
///
/// The `sym_name` attribute provides a symbol by which the privatizer op can be
/// referenced by other dialect ops.
///
/// The `type` attribute is the type of the value being privatized. This type
/// will be implicitly allocated in MLIR->LLVMIR conversion and passed as the
/// second argument to the init region. Therefore the type of arguments to
/// the regions should be a type which represents a pointer to `type`.
///
/// The `data_sharing_type` attribute specifies whether privatizer corresponds
/// to a `private` or a `firstprivate` clause.
#[mlir::op(
    "omp.private",
    custom,
    format = "$data_sharing_type $sym_name `:` $type (`init` $init_region^)? (`copy` $copy_region^)? (`dealloc` $dealloc_region^)? attr-dict",
    traits(IsIsolatedFromAbove),
    ods(
        "sym_name" = C::Str,
        "data_sharing_type" = C::DialectCases(
            "omp.data_sharing_type",
            Pick::OneOf(&[
                "private",
                "firstprivate"
            ])
        )
    ),
    types("type" = Tp::Not(&Tp::Token))
)]
pub struct PrivateClauseOp<'a> {
    #[attr(symbol)]
    pub sym_name: Attribute<'a>,
    #[attr(name = "type")]
    pub type_: Attribute<'a>,
    pub data_sharing_type: Attribute<'a>,
    pub init_region: RegionId,
    pub copy_region: RegionId,
    pub dealloc_region: RegionId,
}

/// `omp.private {type = private} @sym : t [init { }] [copy { }] [dealloc { }]`
impl<'a> crate::Parse<'a> for PrivateClauseOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        p.expect("{")?;
        p.expect_lit("type")?;
        p.expect("=")?;
        let kind = p.ident()?;
        p.expect("}")?;
        let sym = p.sym_name()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let mut regions = Vec::new();
        for kw in ["init", "copy", "dealloc"] {
            regions.push(if p.eat_kw(kw) { p.region()? } else { p.empty_region() });
        }
        let [init_region, copy_region, dealloc_region] = <[RegionId; 3]>::try_from(regions).unwrap_or_else(|_| unreachable!());
        let mut op = PrivateClauseOp {
            data_sharing_type: super::attr_of(&alloc::format!("#omp<data_sharing_type{{type = {kind}}}>")),
            sym_name: Attribute::str(&sym),
            type_: Attribute::Type(ty),
            ..Default::default()
        };
        let dict = p.opt_dict()?;
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, PrivateClauseOp::state(PrivateClauseOpParts { init_region, copy_region, dealloc_region, __lifetime: core::marker::PhantomData }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for PrivateClauseOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = PrivateClauseOp::parts(p.ssa(), op);
        let kind = match &self.data_sharing_type {
            Attribute::Extended { ext, .. } => ext.body.as_deref().and_then(|b| b.strip_prefix("<data_sharing_type{type = ")?.strip_suffix("}>")),
            _ => None,
        };
        let (Some(kind), Some(sym), Attribute::Type(ty)) = (kind, crate::op::str_of(&self.sym_name), &self.type_) else { return p.generic(op) };
        let attrs = crate::op::visible(p, op, &["data_sharing_type", "sym_name", "type"]);
        p.op_name(<Self as mlircontext::Op>::SPEC.name)?;
        write!(p, " {{type = {kind}}} ")?;
        p.sym_name(sym)?;
        write!(p, " : {ty}")?;
        for (kw, r) in [("init", parts.init_region), ("copy", parts.copy_region), ("dealloc", parts.dealloc_region)] {
            if !p.region_empty(r) {
                write!(p, " {kw} ")?;
                p.region(r, true)?;
            }
        }
        p.attr_dict("", &attrs, &[])?;
        p.loc(&None)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept private_accept_0 {
            input: r#"omp.private {type = firstprivate} @y.privatizer : index copy {
^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
  omp.yield(%arg0 : !llvm.ptr)
}
"#,
            custom: r#"module {
  omp.private {type = firstprivate} @y.privatizer : index copy {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    omp.yield(%arg0 : !llvm.ptr)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = firstprivate}>, sym_name = "y.privatizer", type = index}> ({
  }, {
  ^bb0(%arg0: !llvm.ptr, %arg1: !llvm.ptr):
    "omp.yield"(%arg0) : (!llvm.ptr) -> ()
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_accept_1 {
            input: r#"omp.private {type = private} @x.privatizer : memref<?xf32> init {
^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
  omp.yield(%arg0 : memref<?xf32>)
}
"#,
            custom: r#"module {
  omp.private {type = private} @x.privatizer : memref<?xf32> init {
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    omp.yield(%arg0 : memref<?xf32>)
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "x.privatizer", type = memref<?xf32>}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: memref<?xf32>):
    "omp.yield"(%arg0) : (memref<?xf32>) -> ()
  }, {
  }, {
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept private_accept_2 {
            input: r#"omp.private {type = private} @x_private_i32 : i32

llvm.func @scope_private(%x_ptr: !llvm.ptr) {
  %c1 = llvm.mlir.constant(1 : i32) : i32
  omp.parallel {
    omp.scope private(@x_private_i32 %x_ptr -> %arg0 : !llvm.ptr) {
      llvm.store %c1, %arg0 : i32, !llvm.ptr
      omp.terminator
    }
    omp.terminator
  }
  llvm.return
}
"#,
            custom: r#"module {
  omp.private {type = private} @x_private_i32 : i32
  llvm.func @scope_private(%arg0: !llvm.ptr) {
    %0 = llvm.mlir.constant(1 : i32) : i32
    omp.parallel {
      omp.scope private(@x_private_i32 %arg0 -> %arg1 : !llvm.ptr) {
        llvm.store %0, %arg1 : i32, !llvm.ptr
        omp.terminator
      }
      omp.terminator
    }
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "omp.private"() <{data_sharing_type = #omp<data_sharing_type{type = private}>, sym_name = "x_private_i32", type = i32}> ({
  }, {
  }, {
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr)>, linkage = #llvm.linkage<external>, sym_name = "scope_private", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.mlir.constant"() <{value = 1 : i32}> : () -> i32
    "omp.parallel"() <{operandSegmentSizes = array<i32: 0, 0, 0, 0, 0, 0>}> ({
      "omp.scope"(%arg0) <{operandSegmentSizes = array<i32: 0, 0, 1, 0>, private_syms = [@x_private_i32]}> ({
      ^bb0(%arg1: !llvm.ptr):
        "llvm.store"(%0, %arg1) <{ordering = 0 : i64}> : (i32, !llvm.ptr) -> ()
        "omp.terminator"() : () -> ()
      }) : (!llvm.ptr) -> ()
      "omp.terminator"() : () -> ()
    }) : () -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for PrivateClauseOp<'a> {}
