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
#[mlir::op("nvvm.tensormap.replace", format = "`field` `=` $field (`[` $ord^ `]`)? `,` `new_value` `=` ($new_value_attr^):($new_value)? `in` $addr attr-dict `:` type($addr, $new_value)", traits(NVVMRequiresSM = [903, 1033, 1002, 1012, 1102, 1202]), ods("field" = C::Dialect("nvvm.tensormap_field"), "new_value_attr" = C::AnyOf(&[C::Dialect("nvvm.tensormap_elemtype"), C::Dialect("nvvm.tensormap_interleave_layout"), C::Dialect("nvvm.tensormap_swizzle_mode"), C::Dialect("nvvm.tensormap_swizzle_atomicity"), C::Dialect("nvvm.tensormap_fill_mode")])))]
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
    }
}
