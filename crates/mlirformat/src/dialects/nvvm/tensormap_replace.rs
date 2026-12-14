use super::*;

/// Modifies a field of the tensor-map object
#[mlir::op(
    "nvvm.tensormap.replace",
    format = "`field` `=` $field (`[` $ord^ `]`)? `,` `new_value` `=` ($new_value_attr^):($new_value)? `in` $addr attr-dict `:` type(operands)",
    traits(ConfinedAttr<I32Attr, (IntMinValue<0>, IntMaxValue<4>)>(ord), AnyTypeOf<(LLVM_PointerInAddressSpace<1>, LLVM_PointerInAddressSpace<3>)>(addr), AnyTypeOf<(I64, I32)>(new_value), TensormapReplace(field, new_value, ord, new_value_attr))
)]
pub struct TensormapReplaceOp {
    #[attr(dialect = "nvvm<tensormap_field")]
    pub field: Attribute<'static>,
    pub addr: ValueId,
    pub new_value: Option<ValueId>,
    #[attr(int = "i32")]
    pub ord: Option<Attribute<'static>>,
    pub new_value_attr: Option<Attribute<'static>>,
}
