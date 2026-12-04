#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `rocdl.load.async.to.lds`: Gathering load to LDS that requires explicit async memory tracking
///
/// Load `size` bytes (the valid sizes vary by architecture) from the global memory
/// pointed to by `globalPtr` and put them at `ldsPtr`, concantenating (and applying
/// padding for sizes less than 4 bytes, along with padding out 12-byte reads
/// to 16-byte writes). The value of `globalPtr` can vary between lanes, while
/// `sharedPtr` must be subgroup-uniform (the values from each lane are concatentated
/// before being written to LDS with appropriate padding applied.)
///
/// `offset` is a constant offset applied to **both** pointers, and `aux` sets the cache
/// policy. Unlike `rocdl.load.to.lds`, the compiler will not automatically inserts waits
/// for this load to complete at the point it thinks you're using a region of LDS you've
/// stored values to - you need to use the `rocdl.asyncmark` and `rocdl.wait.asyncmark`
/// operations to explicitly group these operations and wait for their completion.
///
/// Available on gfx10 and earlier with varying suppported values of `size`.
///
/// Example:
/// ```mlir
/// // Async load 4 bytes from global pointer to LDS.
/// rocdl.load.async.to.lds %global, %shared, 4, 0, 0 : !llvm.ptr<1>, !llvm.ptr<3>
///
/// // Async load 4 bytes from fat buffer pointer to LDS.
/// rocdl.load.async.to.lds %fatBuffer, %shared, 4, 0, 0 : !llvm.ptr<7>, !llvm.ptr<3>
/// ```
#[mlir::op(
    "rocdl.load.async.to.lds",
    format = "$globalPtr `,` $ldsPtr `,` $size `,` $offset `,` custom<CachePolicy>($aux) attr-dict `:` qualified(type($globalPtr)) `,` qualified(type($ldsPtr))",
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
pub struct LoadAsyncToLDSOp<'a> {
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
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept load_async_to_lds_written {
            input: r#"func.func @f(%a0: !llvm.ptr<3>, %a1: !llvm.ptr<3>) {
  "rocdl.load.async.to.lds"(%a0, %a1) <{size = 0 : i32, offset = 0 : i32}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    rocdl.load.async.to.lds %arg0, %arg1, 0, 0, 0 : !llvm.ptr<3>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 0 : i32}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_async_to_lds_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 0 : i32, alias_scopes = []}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    rocdl.load.async.to.lds %arg0, %arg1, 0, 0, 0 {alias_scopes = []} : !llvm.ptr<3>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{alias_scopes = [], aux = 0 : i32, offset = 0 : i32, size = 0 : i32}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_async_to_lds_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 0 : i32, noalias_scopes = []}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    rocdl.load.async.to.lds %arg0, %arg1, 0, 0, 0 {noalias_scopes = []} : !llvm.ptr<3>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, noalias_scopes = [], offset = 0 : i32, size = 0 : i32}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept load_async_to_lds_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 0 : i32, tbaa = []}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>) {
    rocdl.load.async.to.lds %arg0, %arg1, 0, 0, 0 {tbaa = []} : !llvm.ptr<3>, !llvm.ptr<3>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!llvm.ptr<3>, !llvm.ptr<3>) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !llvm.ptr<3>, %arg1: !llvm.ptr<3>):
    "rocdl.load.async.to.lds"(%arg0, %arg1) <{aux = 0 : i32, offset = 0 : i32, size = 0 : i32, tbaa = []}> : (!llvm.ptr<3>, !llvm.ptr<3>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
