#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "rocdl.ds.read.tr16.b64",
    format = "$ptr attr-dict `:` type($ptr) `->` type($res)",
    results(res),
    effects(read(operand = 0)),
    types("ptr" = Tp::And(&[
        Tp::Dialect("llvm.ptr"),
        Tp::AddressSpace(3)
    ]))
)]
pub struct ds_read_tr16_b64<'a> {
    #[slot(ptr_ty)]
    pub ptr: ValueId,
    pub alias_scopes: Option<Attribute<'a>>,
    pub noalias_scopes: Option<Attribute<'a>>,
    pub tbaa: Option<Attribute<'a>>,
    #[dtype(is = "!llvm.ptr<3>", strip = "llvm.ptr")]
    pub ptr_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept ds_read_tr16_b64_written {
            input: r#"func.func @f(%a0: !llvm.ptr<3>) {
  %r = "rocdl.ds.read.tr16.b64"(%a0) : (!llvm.ptr<3>) -> !llvm.ptr<3>
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.ds.read.tr16.b64 %arg0 : <3> -> !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_read_tr16_b64_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.ds.read.tr16.b64 %arg0 {alias_scopes = []} : <3> -> !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{alias_scopes = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_read_tr16_b64_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.ds.read.tr16.b64 %arg0 {noalias_scopes = []} : <3> -> !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{noalias_scopes = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept ds_read_tr16_b64_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{tbaa = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>) {
    %0 = rocdl.ds.read.tr16.b64 %arg0 {tbaa = []} : <3> -> !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>):
    %0 = "rocdl.ds.read.tr16.b64"(%arg0) <{tbaa = []}> : (!llvm.ptr<3>) -> !llvm.ptr<3>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
