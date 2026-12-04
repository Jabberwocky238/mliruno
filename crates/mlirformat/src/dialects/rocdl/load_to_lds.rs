#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.load.to.lds",
    format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` custom<CachePolicy>($aux) attr-dict `:` type($globalPtr)",
    effects(
        read(operand = 0),
        write(operand = 1)
    ),
    ods(
        "size" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "offset" = C::Int {
            width: 32,
            sign: Sign::Signless,
            min: None,
            cases: None
        },
        "aux" = C::AnyOf(&[
            C::Dialect("rocdl.pre_gfx12_cache_policy"),
            C::Dialect("rocdl.gfx942_cache_policy"),
            C::Int {
                width: 32,
                sign: Sign::Signless,
                min: None,
                cases: None
            }
        ])
    ),
    types(
        "globalPtr" = Tp::Dialect("llvm.ptr"),
        "ldsPtr" = Tp::And(&[
            Tp::Dialect("llvm.ptr"),
            Tp::AddressSpace(3)
        ])
    )
)]
pub struct LoadToLDSOp<'a> {
    #[slot(global_ptr_ty, name = "globalPtr")]
    pub global_ptr: ValueId,
    #[slot(lds_ptr_ty, name = "ldsPtr")]
    pub lds_ptr: ValueId,
    #[attr(int = "i32")]
    pub size: Attribute<'a>,
    #[attr(int = "i32")]
    pub offset: Attribute<'a>,
    #[attr(int = "i32", default = "0")]
    pub aux: Option<Attribute<'a>>,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(strip = "llvm.ptr")]
    pub global_ptr_ty: Type<'a>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub lds_ptr_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_to_lds_accept_0 {
            input: r#"llvm.func @foreign_op(%g: !llvm.ptr<1>, %l: !llvm.ptr<3>) {
  rocdl.load.to.lds %g, %l, 4, 0, 0 {llvm.mmra = #llvm.mmra_tag<"fake":"example">} : !llvm.ptr<1>
  llvm.return
}
"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
module {
  llvm.func @foreign_op(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.load.to.lds %arg0, %arg1, 4, 0, 0 {llvm.mmra = #mmra_tag} : <1>
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_to_lds_cover_0 {
            input: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32, alias_scopes = []}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
module {
  llvm.func @foreign_op(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.load.to.lds %arg0, %arg1, 4, 0, 0 {alias_scopes = [], llvm.mmra = #mmra_tag} : <1>
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{alias_scopes = [], aux = 0 : i32, offset = 0 : i32, size = 4 : i32}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_to_lds_cover_1 {
            input: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32, noalias_scopes = []}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
module {
  llvm.func @foreign_op(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.load.to.lds %arg0, %arg1, 4, 0, 0 {llvm.mmra = #mmra_tag, noalias_scopes = []} : <1>
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, noalias_scopes = [], offset = 0 : i32, size = 4 : i32}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_to_lds_cover_2 {
            input: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32, tbaa = []}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
module {
  llvm.func @foreign_op(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>) {
    rocdl.load.to.lds %arg0, %arg1, 4, 0, 0 {llvm.mmra = #mmra_tag, tbaa = []} : <1>
    llvm.return
  }
}

"#,
            generic: r#"#mmra_tag = #llvm.mmra_tag<"fake":"example">
"builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, ptr<3>)>, linkage = #llvm.linkage<external>, sym_name = "foreign_op", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: !llvm.ptr<3>):
    "rocdl.load.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 4 : i32, tbaa = []}> {llvm.mmra = #mmra_tag} : (!llvm.ptr<1>, !llvm.ptr<3>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
