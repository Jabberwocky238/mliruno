#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `nvvm.tensormap.replace`: Modifies a field of the tensor-map object
///
/// The `nvvm.tensormap.replace` replaces the specified field of the tensor-map
/// object at the location specified by `addr` with a new value (specified by
/// `new_value` or `new_value_attr`).
///
/// The `field` argument specifies the field of the tensor-map object to
/// replace.
///
/// `new_value` is an `i32`/`i64` argument that specifies the new value to
/// replace the `field` with for the `global_address`, `rank`, `box_dim`,
/// `global_dim`, `global_stride`, and `element_stride` fields. It must be an
/// `i64` for the `global_address` and `global_stride` fields and `i32` for the
/// remaining fields.
///
/// For `rank`, `new_value` must be one less than the desired tensor rank as
/// this field uses zero-based numbering.
///
/// `new_value_attr` is an attribute that specifies the new value to replace
/// the `field` with for the `elemtype`, `interleave_layout`, `swizzle_mode`,
/// `swizzle_atomicity`, and `fill_mode` fields. It takes the place of
/// `new_value` for these fields. It must be a valid attribute corresponding to
/// the `field` type.
///
/// The ordinal `ord` is an immediate integer argument that specifies the
/// ordinal of the `field` across the tensor which needs to be replaced and is
/// required only for the `box_dim`, `global_dim`, `global_stride`, and
/// `element_stride` fields.
///
/// [For more information, see PTX ISA.](https://docs.nvidia.com/cuda/parallel-thread-execution/#data-movement-and-conversion-instructions-tensormap-replace)
#[mlir::op(
    "nvvm.tensormap.replace",
    verifier,
    format = "`field` `=` $field (`[` $ord^ `]`)? `,` `new_value` `=` ($new_value_attr^):($new_value)? `in` $addr attr-dict `:` type($addr, $new_value)",
    traits(NVVMRequiresSM = [
        903,
        1033,
        1002,
        1012,
        1102,
        1202
    ]),
    ods(
        "field" = C::Dialect("nvvm.tensormap_field"),
        "new_value_attr" = C::AnyOf(&[
            C::Dialect("nvvm.tensormap_elemtype"),
            C::Dialect("nvvm.tensormap_interleave_layout"),
            C::Dialect("nvvm.tensormap_swizzle_mode"),
            C::Dialect("nvvm.tensormap_swizzle_atomicity"),
            C::Dialect("nvvm.tensormap_fill_mode")
        ])
    ),
    types(
        "addr" = Tp::Or(&[
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(1)
            ]),
            Tp::And(&[
                Tp::Dialect("llvm.ptr"),
                Tp::AddressSpace(3)
            ])
        ]),
        "new_value" = Tp::Or(&[
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            )
        ])
    )
)]
pub struct TensormapReplaceOp<'a> {
    #[slot(addr_ty)]
    pub addr: ValueId,
    #[slot(new_value_ty)]
    pub new_value: Vec<ValueId>,
    #[attr(dialect = "nvvm<tensormap_field")]
    pub field: Attribute<'a>,
    #[attr(int = "i32")]
    pub ord: Option<Attribute<'a>>,
    pub new_value_attr: Option<Attribute<'a>>,
    pub addr_ty: Type<'a>,
    pub new_value_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for TensormapReplaceOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let field = crate::Op::prop(self, "field").map(|a| a.to_string()).unwrap_or_default();
            let field = field.rsplit(['<', ' ']).next().unwrap_or("").trim_end_matches('>').trim().to_string();
            let ord = crate::Op::prop(self, "ord").is_some();
            let value = (super::Rules::group_len(ssa, op, "new_value").unwrap_or(0) > 0).then(|| ssa.operands(op).get(1).map(|v| ssa.value_type(*v))).flatten();
            let int = |w: u32| matches!(value, Some(Type::Integer { width, .. }) if *width == w);
            let bad_value = |t: &str| Err(alloc::format!("new_value must be specified and must be an {t} for {field} field"));
            let ordinal = matches!(&*field, "box_dim" | "global_dim" | "global_stride" | "element_stride");
            if ord && !ordinal {
                return Err(alloc::format!("ordinal is not supported for {field} field"));
            }
            match &*field {
                "global_address" if !int(64) => return bad_value("i64"),
                "rank" if !int(32) => return bad_value("i32"),
                "global_stride" if !ord => return Err("ordinal is required for global_stride field".into()),
                "global_stride" if !int(64) => return bad_value("i64"),
                "box_dim" | "global_dim" | "element_stride" if !ord => return Err(alloc::format!("ordinal is required for {field} field")),
                "box_dim" | "global_dim" | "element_stride" if !int(32) => return bad_value("i32"),
                "elemtype" | "interleave_layout" | "swizzle_mode" | "swizzle_atomicity" | "fill_mode" => {
                    let want = alloc::format!("tensormap_{field}");
                    let ok = crate::Op::prop(self, "new_value_attr").is_some_and(|a| a.to_string().contains(&*want));
                    if !ok {
                        return Err(alloc::format!("new_value_attr must be specified and must be a valid {field} attribute for {field} field"));
                    }
                }
                _ => {}
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify tensormap_replace_reject_verify_0 {
            input: r#"llvm.func @tensormap_replace_missing_new_val(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = rank, new_value = in %addr : !llvm.ptr<1>
  llvm.return
}
"#,
            error: r#"'nvvm.tensormap.replace' op new_value must be specified and must be an i32 for rank field"#,
        }
        reject_verify tensormap_replace_reject_verify_1 {
            input: r#"llvm.func @tensormap_replace_missing_new_val_attr(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = elemtype, new_value = in %addr : !llvm.ptr<1>
  llvm.return
}
"#,
            error: r#"'nvvm.tensormap.replace' op new_value_attr must be specified and must be a valid elemtype attribute for elemtype field"#,
        }
        accept tensormap_replace_cover_0 {
            input: r#"llvm.func @tensormap_replace_rank(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = rank, new_value = %new_val in %addr : !llvm.ptr<1>, i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tensormap_replace_rank(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = rank, new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_rank", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "nvvm.tensormap.replace"(%arg0, %arg1) <{field = #nvvm<tensormap_field rank>}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensormap_replace_cover_1 {
            input: r#"llvm.func @tensormap_replace_box_dim(%addr : !llvm.ptr<1>, %new_val : i32) {
  nvvm.tensormap.replace field = box_dim[1], new_value = %new_val in %addr : !llvm.ptr<1>, i32

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tensormap_replace_box_dim(%arg0: !llvm.ptr<1>, %arg1: i32) {
    nvvm.tensormap.replace field = box_dim[1], new_value = %arg1 in %arg0 : !llvm.ptr<1>, i32
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_box_dim", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>, %arg1: i32):
    "nvvm.tensormap.replace"(%arg0, %arg1) <{field = #nvvm<tensormap_field box_dim>, ord = 1 : i32}> : (!llvm.ptr<1>, i32) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tensormap_replace_cover_2 {
            input: r#"llvm.func @tensormap_replace_fill_mode(%addr : !llvm.ptr<1>) {
  nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<zero> in %addr : !llvm.ptr<1>

  nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<oob_nan> in %addr : !llvm.ptr<1>

  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @tensormap_replace_fill_mode(%arg0: !llvm.ptr<1>) {
    nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<zero> in %arg0 : !llvm.ptr<1>
    nvvm.tensormap.replace field = fill_mode, new_value = #nvvm.tensormap_fill_mode<oob_nan> in %arg0 : !llvm.ptr<1>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr<1>)>, linkage = #llvm.linkage<external>, sym_name = "tensormap_replace_fill_mode", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: !llvm.ptr<1>):
    "nvvm.tensormap.replace"(%arg0) <{field = #nvvm<tensormap_field fill_mode>, new_value_attr = #nvvm.tensormap_fill_mode<zero>}> : (!llvm.ptr<1>) -> ()
    "nvvm.tensormap.replace"(%arg0) <{field = #nvvm<tensormap_field fill_mode>, new_value_attr = #nvvm.tensormap_fill_mode<oob_nan>}> : (!llvm.ptr<1>) -> ()
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
