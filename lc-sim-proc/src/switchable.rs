use super::lc_sim_core_prefix;
use proc_macro::TokenStream;
use proc_macro2::{Ident, TokenStream as TokenStream2};
use quote::quote;
use syn::spanned::Spanned;
use syn::{parse_macro_input, Data, DeriveInput, Field};

fn switchable_test(field: &Field) -> bool {
    for attr in field.attrs.iter() {
        if attr.path().is_ident("signal") || attr.path().is_ident("component") {
            return true;
        }
    }

    false
}

pub fn derive_switchable_impl(item: TokenStream) -> TokenStream {
    let prefix = lc_sim_core_prefix();
    let input = parse_macro_input!(item as DeriveInput);
    let ty_name = &input.ident;
    let (impl_gen, type_gen, where_c) = input.generics.split_for_impl();

    let data = match input.data {
        Data::Struct(ref data) => data,
        _ => {
            let msg = format!(
                "{ty_name} is not a struct. Only structs are supported for automatic Switchable derivation."
            );
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let mut statements = TokenStream2::new();
    for (no, f) in data
        .fields
        .iter()
        .enumerate()
        .filter(|(_, f)| switchable_test(f))
    {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));
        statements.extend(quote! {
            self.#f_name.switch();
        });
    }

    let expanded = quote! {
        #[automatically_derived]
        impl #impl_gen #prefix::Switchable for #ty_name #type_gen #where_c {
            fn switch(&self) {
                #statements
            }
        }
    };

    TokenStream::from(expanded)
}
