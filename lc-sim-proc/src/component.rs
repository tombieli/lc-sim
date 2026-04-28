use super::lc_sim_core_prefix;
use crate::utils::{is_component_field, span_for_field};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use proc_macro2::{Ident, Span};
use quote::{quote, quote_spanned};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parse_macro_input, Data, DeriveInput, GenericParam, Lifetime, LifetimeParam, Meta, MetaList,
    Path, PathSegment, Token, TypeParamBound,
};

#[derive(thiserror::Error, Debug)]
enum Error {
    #[error("Syntax error: {0}")]
    SynError(#[from] syn::Error),
    #[error("{0}")]
    Other(String),
}

fn extract_symbols_from_meta_list(list: &MetaList) -> Result<Vec<Path>, Error> {
    let punctuated: Punctuated<Path, Token![,]> =
        list.parse_args_with(Punctuated::parse_terminated)?;
    Ok(punctuated.into_iter().collect())
}

pub fn derive_component_impl(item: TokenStream) -> TokenStream {
    let prefix = lc_sim_core_prefix();
    let input = parse_macro_input!(item as DeriveInput);
    let ty_name = &input.ident;
    let component_lt = Lifetime::new("'__lc_component_lt", Span::call_site());
    let (_, type_gen, where_c) = input.generics.split_for_impl();
    let mut impl_gen = input.generics.clone();

    for gen_ty in impl_gen.params.iter_mut() {
        if let GenericParam::Type(t) = gen_ty {
            t.bounds
                .push(TypeParamBound::Lifetime(component_lt.clone()));
        }
    }

    impl_gen
        .params
        .push(GenericParam::Lifetime(LifetimeParam::new(
            component_lt.clone(),
        )));

    let data = match input.data {
        Data::Struct(ref data) => data,
        _ => {
            let msg = format!(
                "{ty_name} is not a struct. Only structs are supported for automatic Component derivation."
            );
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let processes_res: Result<Vec<_>, Error> = input.attrs.iter()
        .filter(|a| a.path().is_ident("processes"))
        .map(|a| match &a.meta {
            Meta::List(list) => extract_symbols_from_meta_list(list),
            _ => Err(Error::Other("Please specify attribute in form #[processes(process_ident_1, process_ident_2, ...)]".to_owned()))
        })
        .collect();

    let processes: Vec<Path> = match processes_res {
        Ok(v) => v.into_iter().flat_map(|v| v.into_iter()).collect(),
        Err(e) => {
            let msg = e.to_string();
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let mut component_statements = TokenStream2::new();
    for (no, f) in data
        .fields
        .iter()
        .enumerate()
        .filter(|(_, f)| is_component_field(f))
    {
        let f_span = span_for_field(f);
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));
        let f_name_str = f_name.to_string();

        component_statements.extend(quote_spanned! { f_span =>
            {
                let sub = component.borrow().#f_name.clone();
                #prefix::Component::register_processes(sub, simulation_api.sub_context(#f_name_str));
            }
        });
    }

    let mut processes_statements = TokenStream2::new();
    for proc in processes {
        let proc_span = proc.span();
        let proc = if proc.segments.len() == 1 {
            let mut new_segments = Punctuated::<PathSegment, Token![::]>::new();
            new_segments.push(PathSegment::from(ty_name.clone()));
            new_segments.extend(proc.segments.clone().into_iter());
            Path {
                leading_colon: None,
                segments: new_segments,
            }
        } else {
            proc
        };
        processes_statements.extend(quote_spanned! { proc_span =>
            simulation_api.spawn_process(
                #prefix::box_future( #proc (component.clone(), simulation_api.clone()))
            );
        });
    }

    TokenStream::from(quote! {
        #[automatically_derived]
        impl #impl_gen #prefix::Component<#component_lt> for #ty_name #type_gen #where_c {
            fn register_processes(component: std::rc::Rc<std::cell::RefCell<Self>>, simulation_api: #prefix::SimulationApi<#component_lt>) {
                #processes_statements
                #component_statements
            }
        }
    })
}
