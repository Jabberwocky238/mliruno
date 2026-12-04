#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "llvm.bitcast",
    format = "$arg attr-dict `:` type($arg) `to` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "arg" = Tp::Not(&Tp::Or(&[
            Tp::Dialect("llvm.struct"),
            Tp::Dialect("llvm.array")
        ])),
        "res" = Tp::Not(&Tp::Or(&[
            Tp::Dialect("llvm.struct"),
            Tp::Dialect("llvm.array")
        ]))
    )
)]
pub struct BitcastOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub arg_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept bitcast_accept_0 {
            input: r#"llvm.func @fold_bitcast(%x : !llvm.ptr) -> !llvm.ptr {
  %c = llvm.bitcast %x : !llvm.ptr to !llvm.ptr
  llvm.return %c : !llvm.ptr
}
"#,
            custom: r#"module {
  llvm.func @fold_bitcast(%arg0: !llvm.ptr) -> !llvm.ptr {
    %0 = llvm.bitcast %arg0 : !llvm.ptr to !llvm.ptr
    llvm.return %0 : !llvm.ptr
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<ptr (ptr)>, linkage = #llvm.linkage<external>, sym_name = "fold_bitcast", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr):
    %0 = "llvm.bitcast"(%arg0) : (!llvm.ptr) -> !llvm.ptr
    "llvm.return"(%0) : (!llvm.ptr) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_1 {
            input: r#"llvm.func @fold_bitcast2(%x : i32) -> i32 {
  %c = llvm.bitcast %x : i32 to f32
  %d = llvm.bitcast %c : f32 to i32
  llvm.return %d : i32
}
"#,
            custom: r#"module {
  llvm.func @fold_bitcast2(%arg0: i32) -> i32 {
    %0 = llvm.bitcast %arg0 : i32 to f32
    %1 = llvm.bitcast %0 : f32 to i32
    llvm.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 (i32)>, linkage = #llvm.linkage<external>, sym_name = "fold_bitcast2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.bitcast"(%arg0) : (i32) -> f32
    %1 = "llvm.bitcast"(%0) : (f32) -> i32
    "llvm.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept bitcast_accept_2 {
            input: r#"llvm.func @fold_bitcast_chain(%x : i32) -> vector<2xi16> {
  %c = llvm.bitcast %x : i32 to f32
  %d = llvm.bitcast %c : f32 to vector<2xi16>
  llvm.return %d : vector<2xi16>
}
"#,
            custom: r#"module {
  llvm.func @fold_bitcast_chain(%arg0: i32) -> vector<2xi16> {
    %0 = llvm.bitcast %arg0 : i32 to f32
    %1 = llvm.bitcast %0 : f32 to vector<2xi16>
    llvm.return %1 : vector<2xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<2xi16> (i32)>, linkage = #llvm.linkage<external>, sym_name = "fold_bitcast_chain", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: i32):
    %0 = "llvm.bitcast"(%arg0) : (i32) -> f32
    %1 = "llvm.bitcast"(%0) : (f32) -> vector<2xi16>
    "llvm.return"(%1) : (vector<2xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
