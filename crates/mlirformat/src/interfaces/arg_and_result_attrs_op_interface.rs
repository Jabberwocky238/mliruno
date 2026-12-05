//! `ArgAndResultAttrsOpInterface`

use super::*;

// As upstream's `mlir/Interfaces/CallInterfaces.td` defines it.

/// An operation that has argument and result attributes. This interface
/// provides functions to access and modify the argument and result
/// attributes of the operation.
///
pub trait ArgAndResultAttrsOpInterface<'a>: Op<'a> {
    /// Get the array of argument attribute dictionaries. The method should
    /// return an array attribute containing only dictionary attributes equal in
    /// number to the number of arguments. Alternatively, the method can
    /// return null to indicate that there are no argument attributes.
    ///
    fn get_arg_attrs_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a> {
        let _ = (ssa, op);
        crate::Op::prop(self, "arg_attrs").unwrap_or(Attribute::Array(Vec::new()))
    }

    /// Get the array of result attribute dictionaries. The method should return
    /// an array attribute containing only dictionary attributes equal in number
    /// to the number of results. Alternatively, the method can return
    /// null to indicate that there are no result attributes.
    ///
    fn get_res_attrs_attr<O: crate::Registry<'a>>(&self, ssa: &SSA<'a, O>, op: OpId) -> Attribute<'a> {
        let _ = (ssa, op);
        crate::Op::prop(self, "res_attrs").unwrap_or(Attribute::Array(Vec::new()))
    }

    /// Set the array of argument attribute dictionaries.
    ///
    fn set_arg_attrs_attr(&mut self, attrs: Attribute<'a>) {
        let _ = crate::Op::set_prop(self, "arg_attrs", Some(attrs));
    }

    /// Set the array of result attribute dictionaries.
    ///
    fn set_res_attrs_attr(&mut self, attrs: Attribute<'a>) {
        let _ = crate::Op::set_prop(self, "res_attrs", Some(attrs));
    }

    /// Remove the array of argument attribute dictionaries. This is the same as
    /// setting all argument attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    /// mlirformat: on the struct (`&mut self`), the attribute taken away returned
    fn remove_arg_attrs_attr(&mut self) -> Option<Attribute<'a>> {
        let old = crate::Op::prop(self, "arg_attrs");
        let _ = crate::Op::set_prop(self, "arg_attrs", None);
        old
    }

    /// Remove the array of result attribute dictionaries. This is the same as
    /// setting all result attributes to an empty dictionary. The method should
    /// return the removed attribute.
    ///
    /// mlirformat: on the struct (`&mut self`), the attribute taken away returned
    fn remove_res_attrs_attr(&mut self) -> Option<Attribute<'a>> {
        let old = crate::Op::prop(self, "res_attrs");
        let _ = crate::Op::set_prop(self, "res_attrs", None);
        old
    }
}
