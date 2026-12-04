//! `ArgAndResultAttrsOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/CallInterfaces.td` defines it.

/// An operation that has argument and result attributes. This interface
/// provides functions to access and modify the argument and result
/// attributes of the operation.
///
pub trait ArgAndResultAttrsOpInterface<'a, C: Context>: OpInterface<'a> {
    /// Get the array of argument attribute dictionaries. The method should
    /// return an array attribute containing only dictionary attributes equal in
    /// number to the number of arguments. Alternatively, the method can
    /// return null to indicate that there are no argument attributes.
    ///
    fn get_arg_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Get the array of result attribute dictionaries. The method should return
    /// an array attribute containing only dictionary attributes equal in number
    /// to the number of results. Alternatively, the method can return
    /// null to indicate that there are no result attributes.
    ///
    fn get_res_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Set the array of argument attribute dictionaries.
    ///
    fn set_arg_attrs_attr(&mut self, attrs: Attribute<'a>);

    /// Set the array of result attribute dictionaries.
    ///
    fn set_res_attrs_attr(&mut self, attrs: Attribute<'a>);

    /// Remove the array of argument attribute dictionaries. This is the same as
    /// setting all argument attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    fn remove_arg_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;

    /// Remove the array of result attribute dictionaries. This is the same as
    /// setting all result attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    fn remove_res_attrs_attr(&self, cx: &C::Ir<'a>, op: OpId) -> Attribute<'a>;
}

impl<C: Context> Interface for dyn ArgAndResultAttrsOpInterface<'static, C> {
    type Dyn<'a> = dyn ArgAndResultAttrsOpInterface<'a, C> + 'a;
}
