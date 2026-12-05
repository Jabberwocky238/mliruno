#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.mlir.alias`: LLVM dialect alias.
///
/// `llvm.mlir.alias` is a top level operation that defines a global alias for
/// global variables and functions. The operation is always initialized by
/// using a initializer region which could be a direct map to another global
/// value or contain some address computation on top of it.
///
/// It uses a symbol for its value, which will be uniqued by the module
/// with respect to other symbols in it.
///
/// Similarly to functions and globals, they can also have a linkage attribute.
/// This attribute is placed between `llvm.mlir.alias` and the symbol name. If
/// the attribute is omitted, `external` linkage is assumed by default.
///
/// Examples:
///
/// ```mlir
/// // Global alias use @-identifiers.
/// llvm.mlir.alias external @foo_alias {addr_space = 0 : i32} : !llvm.ptr {
///   %0 = llvm.mlir.addressof @some_function : !llvm.ptr
///   llvm.return %0 : !llvm.ptr
/// }
///
/// // More complex initialization.
/// llvm.mlir.alias linkonce_odr hidden @glob
/// {addr_space = 0 : i32, dso_local} : !llvm.array<32 x i32> {
///   %0 = llvm.mlir.constant(1234 : i64) : i64
///   %1 = llvm.mlir.addressof @glob.private : !llvm.ptr
///   %2 = llvm.ptrtoint %1 : !llvm.ptr to i64
///   %3 = llvm.add %2, %0 : i64
///   %4 = llvm.inttoptr %3 : i64 to !llvm.ptr
///   llvm.return %4 : !llvm.ptr
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "llvm.mlir.alias",
    custom,
    traits(
        IsIsolatedFromAbove,
        SingleBlock,
        SingleBlockImplicitTerminator = ReturnOp
    ),
    ods(
        "alias_type" = C::Type(None),
        "sym_name" = C::Str,
        "dso_local" = C::Unit,
        "thread_local_" = C::Unit,
        "unnamed_addr" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        },
        "visibility_" = C::Int {
            width: 64,
            sign: Sign::Signless,
            min: None,
            cases: Some(&[
                0,
                1,
                2
            ])
        }
    )
)]
pub struct AliasOp<'a> {
    pub alias_type: Attribute<'a>,
    pub sym_name: Attribute<'a>,
    #[attr(dialect = "llvm.linkage")]
    pub linkage: Attribute<'a>,
    pub dso_local: bool,
    pub thread_local_: bool,
    #[attr(int = "i64")]
    pub unnamed_addr: Option<UnnamedAddr>,
    #[attr(int = "i64", default = "0")]
    pub visibility_: Option<Visibility>,
    pub initializer: RegionId,
}

/// `llvm.mlir.alias linkage? visibility? thread_local? unnamed_addr? @x attr-dict : type region`
impl<'a> crate::Parse<'a> for AliasOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let mut props = alloc::vec::Vec::new();
        parse_common(p, &mut props, false)?;
        let sym = p.sym_name()?;
        let mut dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.ty()?;
        let initializer = p.region()?;
        props.push(crate::op::named("sym_name", Attribute::Str { lit: crate::Str::Owned(sym), ty: None }));
        props.push(crate::op::named("alias_type", Attribute::Type(ty)));
        dict.extend(props);
        let mut op = AliasOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, AliasOp::state(AliasOpParts { initializer, __lifetime: core::marker::PhantomData }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for AliasOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = AliasOp::parts(p.ssa(), op);
        let (Some(sym), Attribute::Type(ty)) = (crate::op::str_of(&self.sym_name), &self.alias_type) else { return p.generic(op) };
        let attrs = crate::op::visible(p, op, &["sym_name", "alias_type", "linkage", "unnamed_addr", "thread_local_", "visibility_"]);
        match print_common(op, p) {
            Some(r) => r?,
            None => return p.generic(op),
        }
        p.sym_name(sym)?;
        p.attr_dict("", &attrs, &[])?;
        write!(p, " : {ty} ")?;
        p.region(parts.initializer, false)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mlir_alias_accept_0 {
            input: r#"llvm.mlir.global private @g30(0 : i32) {dso_local} : i32

llvm.mlir.alias private thread_local unnamed_addr @a30 {dso_local} : i32 {
  %0 = llvm.mlir.addressof @g30 : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.mlir.global private @g30(0 : i32) {addr_space = 0 : i32, dso_local} : i32
  llvm.mlir.alias private thread_local unnamed_addr @a30 {dso_local} : i32 {
    %0 = llvm.mlir.addressof @g30 : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, dso_local, global_type = i32, linkage = #llvm.linkage<private>, sym_name = "g30", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i32, dso_local, linkage = #llvm.linkage<private>, sym_name = "a30", thread_local_, unnamed_addr = 2 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @g30}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_alias_accept_1 {
            input: r#"llvm.mlir.global external @v1(0 : i32) : i32
llvm.mlir.alias external @a3 : i32 {
  %0 = llvm.mlir.addressof @v1 : !llvm.ptr
  %1 = llvm.addrspacecast %0 : !llvm.ptr to !llvm.ptr<2>
  llvm.return %1 : !llvm.ptr<2>
}
"#,
            custom: r#"module {
  llvm.mlir.global external @v1(0 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias external @a3 : i32 {
    %0 = llvm.mlir.addressof @v1 : !llvm.ptr
    %1 = llvm.addrspacecast %0 : !llvm.ptr to !llvm.ptr<2>
    llvm.return %1 : !llvm.ptr<2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<external>, sym_name = "v1", unnamed_addr = 0 : i64, value = 0 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i32, linkage = #llvm.linkage<external>, sym_name = "a3", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @v1}> : () -> !llvm.ptr
    %1 = "llvm.addrspacecast"(%0) : (!llvm.ptr) -> !llvm.ptr<2>
    "llvm.return"(%1) : (!llvm.ptr<2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mlir_alias_accept_2 {
            input: r#"llvm.mlir.global weak_odr @zed(42 : i32) : i32

llvm.mlir.alias weak_odr @foo : i32 {
  %0 = llvm.mlir.addressof @zed : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}

llvm.mlir.alias weak_odr @foo2 : i16 {
  %0 = llvm.mlir.addressof @zed : !llvm.ptr
  llvm.return %0 : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.mlir.global weak_odr @zed(42 : i32) {addr_space = 0 : i32} : i32
  llvm.mlir.alias weak_odr @foo : i32 {
    %0 = llvm.mlir.addressof @zed : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
  llvm.mlir.alias weak_odr @foo2 : i16 {
    %0 = llvm.mlir.addressof @zed : !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.mlir.global"() <{addr_space = 0 : i32, global_type = i32, linkage = #llvm.linkage<weak_odr>, sym_name = "zed", unnamed_addr = 0 : i64, value = 42 : i32, visibility_ = 0 : i64}> ({
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i32, linkage = #llvm.linkage<weak_odr>, sym_name = "foo", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %1 = "llvm.mlir.addressof"() <{global_name = @zed}> : () -> !llvm.ptr
    "llvm.return"(%1) : (!llvm.ptr) -> ()
  }) : () -> ()
  "llvm.mlir.alias"() <{alias_type = i16, linkage = #llvm.linkage<weak_odr>, sym_name = "foo2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.addressof"() <{global_name = @zed}> : () -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

impl<'a> crate::SymbolOpInterface<'a> for AliasOp<'a> {}
