extern crate proc_macro;
use crate::buildable::derive_buildable_impl;
use crate::component::derive_component_impl;
use crate::process::process_impl;
use crate::switchable::derive_switchable_impl;
use proc_macro::TokenStream;
pub(crate) use utils::*;
use crate::introspectable::derive_introspectable_impl;

mod buildable;
mod component;
mod process;
mod switchable;
mod utils;
mod introspectable;

#[proc_macro_derive(Switchable, attributes(signal, component))]
pub fn derive_switchable(item: TokenStream) -> TokenStream {
    derive_switchable_impl(item)
}

#[proc_macro_derive(Component, attributes(component, processes))]
pub fn derive_component(item: TokenStream) -> TokenStream {
    derive_component_impl(item)
}

#[proc_macro_derive(Buildable, attributes(signal, component, init, input, output, parameters))]
pub fn derive_buildable(item: TokenStream) -> TokenStream {
    derive_buildable_impl(item)
}

#[proc_macro_derive(Introspectable, attributes(signal, component, init, input, output))]
pub fn derive_introspectable(item: TokenStream) -> TokenStream {
    derive_introspectable_impl(item)
}

#[proc_macro_attribute]
pub fn process(attr: TokenStream, item: TokenStream) -> TokenStream {
    process_impl(attr, item)
}
