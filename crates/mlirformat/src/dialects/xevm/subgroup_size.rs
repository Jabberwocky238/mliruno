#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[mlir::op(
    "xevm.subgroup_size",
    format = "(`range` $range^)? attr-dict `:` type($res)",
    results(res),
    types("res" = Tp::Or(&[
        Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        Tp::Int(
            Some(64),
            Some(Sign::Signless)
        )
    ]))
)]
pub struct SubgroupSizeOp<'a> {
    #[attr(dialect = "llvm.constant_range")]
    pub range: Option<Attribute<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_size_accept_0 {
            input: r#"llvm.func @subgroup_size() -> i32 {
  %1 = xevm.subgroup_size : i32
  llvm.return %1 : i32
}
"#,
            custom: r#"module {
  llvm.func @subgroup_size() -> i32 {
    %0 = xevm.subgroup_size : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "subgroup_size", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "xevm.subgroup_size"() : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_size_accept_1 {
            input: r#"llvm.func @xevm_special_ids() -> i32 {
  %1 = xevm.local_id.x : i32
  %2 = xevm.local_id.y : i32
  %3 = xevm.local_id.z : i32
  %4 = xevm.local_size.x : i32
  %5 = xevm.local_size.y : i32
  %6 = xevm.local_size.z : i32
  %7 = xevm.group_id.x : i32
  %8 = xevm.group_id.y : i32
  %9 = xevm.group_id.z : i32
  %10 = xevm.group_count.x : i32
  %11 = xevm.group_count.y : i32
  %12 = xevm.group_count.z : i32
  %14 = xevm.lane_id : i32
  %39 = xevm.subgroup_size : i32
  %40 = xevm.subgroup_id : i32
  llvm.return %1 : i32
}
"#,
            custom: r#"module {
  llvm.func @xevm_special_ids() -> i32 {
    %0 = xevm.local_id.x : i32
    %1 = xevm.local_id.y : i32
    %2 = xevm.local_id.z : i32
    %3 = xevm.local_size.x : i32
    %4 = xevm.local_size.y : i32
    %5 = xevm.local_size.z : i32
    %6 = xevm.group_id.x : i32
    %7 = xevm.group_id.y : i32
    %8 = xevm.group_id.z : i32
    %9 = xevm.group_count.x : i32
    %10 = xevm.group_count.y : i32
    %11 = xevm.group_count.z : i32
    %12 = xevm.lane_id : i32
    %13 = xevm.subgroup_size : i32
    %14 = xevm.subgroup_id : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "xevm_special_ids", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "xevm.local_id.x"() : () -> i32
    %1 = "xevm.local_id.y"() : () -> i32
    %2 = "xevm.local_id.z"() : () -> i32
    %3 = "xevm.local_size.x"() : () -> i32
    %4 = "xevm.local_size.y"() : () -> i32
    %5 = "xevm.local_size.z"() : () -> i32
    %6 = "xevm.group_id.x"() : () -> i32
    %7 = "xevm.group_id.y"() : () -> i32
    %8 = "xevm.group_id.z"() : () -> i32
    %9 = "xevm.group_count.x"() : () -> i32
    %10 = "xevm.group_count.y"() : () -> i32
    %11 = "xevm.group_count.z"() : () -> i32
    %12 = "xevm.lane_id"() : () -> i32
    %13 = "xevm.subgroup_size"() : () -> i32
    %14 = "xevm.subgroup_id"() : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_size_hand_cover_0 {
            input: r#"llvm.func @f() -> i32 {
  %0 = xevm.subgroup_size range <i32, 0, 64> : i32
  llvm.return %0 : i32
}
"#,
            custom: r#"module {
  llvm.func @f() -> i32 {
    %0 = xevm.subgroup_size range <i32, 0, 64> : i32
    llvm.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "f", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "xevm.subgroup_size"() <{range = #llvm.constant_range<i32, 0, 64>}> : () -> i32
    "llvm.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
