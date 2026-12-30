use super::*;

use mlircontext::{Attr, Context, TypeTrait};

#[mlir::op(
    "llvm.cmpxchg",
    format = "(`weak` $weak^)? (`volatile` $volatile_^)? $ptr `,` $cmp `,` $val (`syncscope` `(` $syncscope^ `)`)? $success_ordering $failure_ordering attr-dict `:` qualified(type($ptr)) `,` type($val)",
    traits(AllTypesMatch(cmp, val), StrAttr(syncscope), I64Attr(alignment))
)]
pub struct AtomicCmpXchgOp {
    pub ptr: ValueId,
    pub cmp: ValueId,
    pub val: ValueId,
    pub success_ordering: AtomicOrdering,
    pub failure_ordering: AtomicOrdering,
    pub syncscope: Option<Attr>,
    #[attr(int = "i64")]
    pub alignment: Option<Attr>,
    pub weak: bool,
    pub volatile_: bool,
    pub access_groups: Option<Attr>,
    pub alias_scopes: Option<Attr>,
    pub noalias_scopes: Option<Attr>,
    pub tbaa: Option<Attr>,
    #[dtype(map(val, cmpxchg_result))]
    pub res: Ty,
}

/// 结果类型 `!llvm.struct<(T, i1)>`（MLIR `getValAndBoolStructType`）：`T` 是 `val` 的类型
fn cmpxchg_result(ctx: &Context, t: Ty) -> Ty {
    super::LlvmStruct { name: None, packed: false, opaque: false, fields: Some(alloc::vec![t, Ty::I1]) }.ty(ctx)
}

/// 结果类型由 `val` 推出（custom 形式里不写），generic / custom 读写都同 mlir-opt
#[test]
fn result_type_inferred() {
    use crate::Dialects;
    let generic = r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, i64, i64, ptr)>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr, %arg1: i64, %arg2: i64, %arg3: !llvm.ptr):
    %0 = "llvm.cmpxchg"(%arg0, %arg1, %arg2) <{alignment = 8 : i64, failure_ordering = 7 : i64, success_ordering = 7 : i64}> : (!llvm.ptr, i64, i64) -> !llvm.struct<(i64, i1)>
    %1 = "llvm.cmpxchg"(%arg0, %arg3, %arg3) <{failure_ordering = 2 : i64, success_ordering = 4 : i64, weak}> : (!llvm.ptr, !llvm.ptr, !llvm.ptr) -> !llvm.struct<(ptr, i1)>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()
"#;
    let custom = r#"module {
  llvm.func @f(%arg0: !llvm.ptr, %arg1: i64, %arg2: i64, %arg3: !llvm.ptr) {
    %0 = llvm.cmpxchg %arg0, %arg1, %arg2 seq_cst seq_cst {alignment = 8 : i64} : !llvm.ptr, i64
    %1 = llvm.cmpxchg weak %arg0, %arg3, %arg3 acquire monotonic : !llvm.ptr, !llvm.ptr
    llvm.return
  }
}
"#;
    let mut d = Dialects::new();
    d.add(crate::dialects::builtin::BuiltinDialect::all());
    d.add(LlvmDialect::all());
    let mut ctx = Context::new();
    d.declare(&mut ctx);
    for (what, src) in [("generic", generic), ("custom", custom)] {
        let mut cfg = d.parse((&crate::test_exec(), &ctx), src).unwrap_or_else(|e| panic!("parse {what}: {e}"));
        let ssa = StaticSingleAssignment::new(&mut cfg);
        assert_eq!(d.print((&crate::test_exec(), &ctx), &ssa, true), generic, "{what} -> generic");
        assert_eq!(d.print((&crate::test_exec(), &ctx), &ssa, false), custom, "{what} -> custom");
    }
}
