use crate::utils::{is_component_field, is_input_signal, is_output_signal, is_signal_field, lc_sim_core_prefix, span_for_field};
use proc_macro::TokenStream;
use proc_macro2::{Ident, Span, TokenStream as TokenStream2};
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{
    Data, DeriveInput, GenericParam, Lifetime, LifetimeParam, Path, PathSegment, Token, TraitBound,
    TraitBoundModifier, Type, TypeParam, TypeParamBound, parse_macro_input,
};
use syn::{TypePath, punctuated::Punctuated};

pub fn derive_introspectable_impl(item: TokenStream) -> TokenStream {
    let prefix = lc_sim_core_prefix();
    let input = parse_macro_input!(item as DeriveInput);
    let ty_name = &input.ident;

    let component_lt = Lifetime::new("'__lc_component_lt", Span::call_site());
    let introspection_listener_ident = Ident::new("__IL", Span::call_site());
    let mut il_segments = prefix.segments.iter().cloned().collect::<Vec<_>>();
    il_segments.push(PathSegment::from(Ident::new(
        "IntrospectionListener",
        Span::call_site(),
    )));
    let introspection_listener_gp = GenericParam::Type(TypeParam {
        attrs: vec![],
        ident: introspection_listener_ident.clone(),
        colon_token: Some(Token![:](Span::call_site())),
        bounds: Punctuated::from_iter([TypeParamBound::Trait(TraitBound {
            paren_token: None,
            modifier: TraitBoundModifier::None,
            lifetimes: None,
            path: Path {
                leading_colon: None,
                segments: Punctuated::from_iter(il_segments.drain(..)),
            },
        })]),
        eq_token: None,
        default: None,
    });
    let (_, type_gen, where_c) = input.generics.split_for_impl();
    let mut impl_gen = input.generics.clone();

    impl_gen.params.push(introspection_listener_gp);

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
                "{ty_name} is not a struct. Only structs are supported for automatic Introspectable derivation."
            );
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let mut signals = vec![];
    let mut components = vec![];

    for (no, field) in data.fields.iter().enumerate() {
        if is_input_signal(field) || is_signal_field(field) {
            signals.push((no, field, false));
        }
        else if is_output_signal(field) {
            signals.push((no, field, true));
        }
        else if is_component_field(field) {
            components.push((no, field));
        }
    }

    let mut signal_registrations = TokenStream2::new();
    let mut signal_processes = TokenStream2::new();

    let signals_empty = signals.is_empty();

    let readable_helper = Ident::new("ReadableSignalIntrospectionHelper", Span::call_site());
    let output_helper = Ident::new("OutputSignalIntrospectionHelper", Span::call_site());

    for (no, field, is_output) in signals {
        let f_span = span_for_field(field);
        let f_name = field
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), field.ty.span()));
        let f_name_str = f_name.to_string();

        let is_array_type = match &field.ty {
            Type::Array(_) => true,
            Type::Path(TypePath { path, .. }) if path.segments.iter().any(|s| s.ident == "Vec") => {
                true
            }
            _ => false,
        };

        let helper = if is_output { &output_helper } else { &readable_helper};

        if is_array_type {
            signal_registrations.extend(quote_spanned! { f_span =>
                for (no, s) in component.#f_name.iter().enumerate() {
                    #prefix::#helper::new_signal_created(
                        introspection_listener.deref_mut(),
                        simulation_api.get_current_context(),
                        format!("{}_{}",#f_name_str, no),
                        s
                    );
                }
            });

            signal_processes.extend(quote_spanned! { f_span =>
                for no in 0..component.borrow().#f_name.len() {
                    simulation_api.spawn_process(
                        #prefix::box_future(
                            #prefix::#helper::introspection_process_for_signal(
                                component.clone(),
                                move |c| &c.#f_name[no],
                                simulation_api.clone(),
                                introspection_listener.clone(),
                                format!("{}_{}",#f_name_str, no)
                            )
                        )
                    );
                }
            })
        } else {
            signal_registrations.extend(quote_spanned! { f_span =>
                #prefix::#helper::new_signal_created(
                    introspection_listener.deref_mut(),
                    simulation_api.get_current_context(),
                    #f_name_str,
                    &component.#f_name
                );
            });

            signal_processes.extend(quote_spanned! { f_span =>
                simulation_api.spawn_process(
                    #prefix::box_future(
                        #prefix::#helper::introspection_process_for_signal(
                            component.clone(),
                            |c| &c.#f_name,
                            simulation_api.clone(),
                            introspection_listener.clone(),
                            #f_name_str
                        )
                    )
                );
            })
        }
    }

    let mut component_registrations = TokenStream2::new();

    for (no, field) in components {
        let f_span = span_for_field(field);
        let f_name = field
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), field.ty.span()));
        let f_name_str = f_name.to_string();
        component_registrations.extend(quote_spanned! { f_span =>
            {
                let sub = component.borrow().#f_name.clone();
                #prefix::Introspectable::register_introspection(
                    sub,
                    simulation_api.sub_context(#f_name_str),
                    introspection_listener.clone()
                );
            }
        })
    }

    let signals_statements = if !signals_empty {
        quote! {
            #signal_processes
            {
                let mut introspection_listener = introspection_listener.borrow_mut();
                let component = component.borrow();
                #signal_registrations
            }
        }
    } else {
        TokenStream2::new()
    };

    TokenStream::from(quote! {
        #[automatically_derived]
        impl #impl_gen #prefix::Introspectable<#component_lt, #introspection_listener_ident> for #ty_name #type_gen #where_c {
            fn register_introspection(
                component: std::rc::Rc<std::cell::RefCell<Self>>,
                simulation_api: #prefix::SimulationApi<#component_lt>,
                introspection_listener: std::rc::Rc<std::cell::RefCell<#introspection_listener_ident>>,
            ) {
                use std::ops::DerefMut;
                use #prefix::IntrospectionHelperExt;
                {
                    let mut introspection_listener = introspection_listener.borrow_mut();
                    introspection_listener.initializing_new_component(simulation_api.get_current_context());
                }
                #signals_statements
                #component_registrations
                let mut introspection_listener = introspection_listener.borrow_mut();
                introspection_listener.new_component_initialized(simulation_api.get_current_context());
            }
        }
    })
}
