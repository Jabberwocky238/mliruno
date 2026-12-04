//! Calls and callables, through `CallOpInterface` and `CallableOpInterface`.

use alloc::vec::Vec;

use mlirformat::interfaces::call_interfaces::{CallOpInterface, CallableOpInterface};
use mlirformat::interfaces::types::Callable;
use mlirformat::{Attribute, Str};

use crate::{Body, BodyCx, OpId, RegionId, ValueId};

/// Implements `ArgAndResultAttrsOpInterface` for op structs whose argument and result attributes
/// are the fields `arg_attrs` and `res_attrs` (`Option<Attribute>`)
#[macro_export]
macro_rules! arg_and_result_attrs {
    ($($op:ident),+ $(,)?) => {$(
        impl<'a> mlirformat::interfaces::call_interfaces::ArgAndResultAttrsOpInterface<'a, $crate::BodyCx> for $op<'a> {
            fn get_arg_attrs_attr(&self, _: &$crate::Body<'a>, _: mlirformat::OpId) -> mlirformat::Attribute<'a> {
                self.arg_attrs.clone().unwrap_or_else(|| mlirformat::Attribute::Array(alloc::vec::Vec::new()))
            }

            fn get_res_attrs_attr(&self, _: &$crate::Body<'a>, _: mlirformat::OpId) -> mlirformat::Attribute<'a> {
                self.res_attrs.clone().unwrap_or_else(|| mlirformat::Attribute::Array(alloc::vec::Vec::new()))
            }

            fn set_arg_attrs_attr(&mut self, attrs: mlirformat::Attribute<'a>) {
                self.arg_attrs = Some(attrs);
            }

            fn set_res_attrs_attr(&mut self, attrs: mlirformat::Attribute<'a>) {
                self.res_attrs = Some(attrs);
            }

            fn remove_arg_attrs_attr(&self, b: &$crate::Body<'a>, op: mlirformat::OpId) -> mlirformat::Attribute<'a> {
                self.get_arg_attrs_attr(b, op)
            }

            fn remove_res_attrs_attr(&self, b: &$crate::Body<'a>, op: mlirformat::OpId) -> mlirformat::Attribute<'a> {
                self.get_res_attrs_attr(b, op)
            }
        }
    )+};
}

/// The callee a symbol-ref attribute names: `Callable::Symbol` of its path, `None` for another
/// attribute
pub fn symbol_callee<'a>(callee: &Attribute<'a>) -> Option<Callable<'a>> {
    match callee {
        Attribute::SymbolRef(path) => Some(Callable::Symbol(path.to_vec())),
        _ => None,
    }
}

impl<'a> Body<'a> {
    /// Whether `op` is a call: its struct implements `CallOpInterface`
    pub fn is_call(&self, op: OpId) -> bool {
        self.implements::<dyn CallOpInterface<'static, BodyCx>>(op)
    }

    /// Whether `op` is a callable: its struct implements `CallableOpInterface`
    pub fn is_callable(&self, op: OpId) -> bool {
        self.implements::<dyn CallableOpInterface<'static, BodyCx>>(op)
    }

    /// What call `op` calls: a symbol, or an SSA value (an indirect call)
    pub fn callee_of(&self, call: OpId) -> Option<Callable<'a>> {
        Some(self.iface::<dyn CallOpInterface<'static, BodyCx>>(call)?.get_callable_for_callee(self, call))
    }

    /// The operands call `op` passes the callee's arguments
    pub fn call_args(&self, call: OpId) -> Vec<ValueId> {
        self.iface::<dyn CallOpInterface<'static, BodyCx>>(call).map(|c| c.get_arg_operands(self, call)).unwrap_or_default()
    }

    /// The operand indices call `op` passes the callee's arguments from: a contiguous run
    pub fn call_arg_range(&self, call: OpId) -> core::ops::Range<usize> {
        let Some(c) = self.iface::<dyn CallOpInterface<'static, BodyCx>>(call) else { return 0..0 };
        let at: Vec<usize> = c.get_arg_operands_mutable(self, call).into_iter().map(|(_, i)| i).collect();
        match (at.first(), at.last()) {
            (Some(s), Some(e)) => *s..*e + 1,
            _ => 0..0,
        }
    }

    /// The region of callable `op` a call runs, if it has a body
    pub fn callable_region(&self, op: OpId) -> Option<RegionId> {
        self.iface::<dyn CallableOpInterface<'static, BodyCx>>(op)?.get_callable_region(self, op).filter(|r| !self[*r].blocks.is_empty())
    }

    /// The op call `op` calls: the def of an indirect callee, or the symbol its path names from
    /// the nearest symbol table
    pub fn resolve_call(&self, call: OpId) -> Option<OpId> {
        match self.callee_of(call)? {
            Callable::Value(v) => self.def_op(v),
            Callable::Symbol(path) => self.lookup_nearest(call, &path),
        }
    }

    /// The op `path` names from the nearest symbol table above `from`
    pub fn lookup_nearest(&self, from: OpId, path: &[Str<'_>]) -> Option<OpId> {
        let mut t = self.parent_op(from);
        while let Some(o) = t {
            if self.is_symbol_table(o) {
                return self.lookup_path(o, path)?.last().copied();
            }
            t = self.parent_op(o);
        }
        None
    }
}
