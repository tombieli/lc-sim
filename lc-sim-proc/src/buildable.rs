use crate::utils::{create_phantom_data_type, is_component_field, is_doc_attr, is_input_signal, is_output_signal, is_signal_field, lc_sim_core_prefix};
use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use proc_macro2::{Ident, Span};
use quote::{ToTokens, quote, quote_spanned};
use syn::{Data, DeriveInput, Expr, Field, FieldMutability, Fields, FieldsNamed, GenericArgument, GenericParam, ItemStruct, Meta, MetaList, PathArguments, PathSegment, QSelf, Token, Type, TypePath, Visibility, parse_macro_input, parse_quote, Attribute, ExprLit, Lit, LitStr, parse_quote_spanned};
use syn::{bracketed, spanned::Spanned};
use syn::{
    parse::{Parse, ParseStream},
    token::Bracket,
};
use syn::{punctuated::Punctuated, token};

fn extract_from_type<T>(
    ty: &Type,
    ty_name: &'static str,
    extract_from_generic: impl FnOnce(&PathArguments) -> Option<T>,
) -> Option<T> {
    if let Type::Path(TypePath {
        qself: None::<QSelf>,
        path,
    }) = ty
    {
        let element = path.segments.iter().find(|ps| ps.ident == ty_name);
        if let Some(PathSegment { arguments, .. }) = element {
            return extract_from_generic(arguments);
        }
    }
    None
}

fn extract_from_generics<T>(
    path_arguments: &PathArguments,
    extract_from_type: impl Fn(&Type) -> Option<T>,
) -> Option<T> {
    if let PathArguments::AngleBracketed(rc_gen) = path_arguments {
        rc_gen
            .args
            .iter()
            .filter_map(|ga| {
                if let GenericArgument::Type(ty) = ga {
                    extract_from_type(ty)
                } else {
                    None
                }
            })
            .next()
    } else {
        None
    }
}

#[allow(unused)]
enum SignalBindExpr {
    Single(Ident),
    Array {
        bracket_token: Bracket,
        elems: Punctuated<Ident, Token![,]>,
    },
}

impl Parse for SignalBindExpr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        if input.peek(token::Bracket) {
            let content;
            Ok(Self::Array {
                bracket_token: bracketed!(content in input),
                elems: content.parse_terminated(Ident::parse, Token![,])?,
            })
        } else {
            Ok(Self::Single(input.parse()?))
        }
    }
}

impl SignalBindExpr {
    fn implement_bind(&self) -> TokenStream2 {
        let mut tokens = TokenStream2::new();
        match self {
            SignalBindExpr::Single(ident) => tokens.extend(quote! { (& #ident).into() }),
            SignalBindExpr::Array {
                bracket_token: _,
                elems,
            } => {
                let mut sub_binds = TokenStream2::new();
                for el in elems {
                    sub_binds.extend(quote! { (& #el).into(), })
                }

                tokens.extend(quote! {
                    [
                        #sub_binds
                    ]
                });
            }
        }
        tokens
    }
}

#[allow(unused)]
struct SignalBind(Ident, Token![=>], SignalBindExpr);

impl Parse for SignalBind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left = input.parse()?;
        let arrow = input.parse()?;
        let right = input.parse()?;

        Ok(Self(left, arrow, right))
    }
}

#[allow(unused)]
struct ParamBind(Ident, Token![:], Token![=], Expr);

enum Bind {
    Signal(SignalBind),
    Param(ParamBind),
}

impl Parse for Bind {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let left = input.parse()?;

        if input.peek(token::FatArrow) {
            let arrow = input.parse()?;
            let right = input.parse()?;

            Ok(Self::Signal(SignalBind(left, arrow, right)))
        } else {
            let colon = input.parse()?;
            let eq = input.parse()?;
            let expr = input.parse()?;
            Ok(Self::Param(ParamBind(left, colon, eq, expr)))
        }
    }
}

struct BindingInfo(Punctuated<Bind, Token![,]>);

impl Parse for BindingInfo {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let binding_info = input.call(Punctuated::<_, _>::parse_terminated)?;

        Ok(Self(binding_info))
    }
}

#[derive(thiserror::Error, Debug)]
enum ExtractComponentInfoError {
    #[error("Bad component type, should be Rc<RefCell<...>>, but was: {0}")]
    BadType(String),
    #[error("Syntax error: {0}")]
    SynError(#[from] syn::Error),
    #[error("No \"#[component(...)\" attribute")]
    NoComponentAttribute,
}

fn extract_component_info(
    field: &Field,
) -> Result<(Span, TypePath, BindingInfo), ExtractComponentInfoError> {
    let component_attr = field
        .attrs
        .iter()
        .find(|attr| attr.path().is_ident("component"))
        .ok_or(ExtractComponentInfoError::NoComponentAttribute)?;

    let binding_info = component_attr.parse_args::<BindingInfo>()?;

    let type_opt = extract_from_type(&field.ty, "Rc", |rc_path| {
        extract_from_generics(rc_path, |rc_sub| {
            extract_from_type(rc_sub, "RefCell", |refcell_path| {
                extract_from_generics(refcell_path, |refcell_sub| {
                    if let Type::Path(type_path) = refcell_sub {
                        Some(type_path.clone())
                    } else {
                        None
                    }
                })
            })
        })
    });

    let ty = type_opt.ok_or_else(|| {
        ExtractComponentInfoError::BadType(format!("{}", field.ty.clone().into_token_stream()))
    })?;

    Ok((component_attr.meta.span(), ty, binding_info))
}

fn component_build_expression(
    component_name: &Ident,
    span: &Span,
    ty: &TypePath,
    binding_info: &BindingInfo,
) -> TokenStream2 {
    let builder_name = Ident::new(
        &format!("{}Builder", ty.path.segments.last().unwrap().ident),
        *span,
    );

    let mut bindings = TokenStream2::new();

    for binding in binding_info.0.iter() {
        match binding {
            Bind::Signal(SignalBind(left, _, right)) => {
                let bind_impl = right.implement_bind();

                bindings.extend(quote! {
                    #left: #bind_impl,
                });
            }
            Bind::Param(ParamBind(left, _, _, right)) => {
                bindings.extend(quote! {
                    #left: { #right },
                });
            }
        }
    }

    quote_spanned! { span.clone() =>
        let #component_name = Rc::new(RefCell::new( #builder_name {
            #bindings
            _phantom: Default::default(),
        }.build()));
    }
}

#[derive(thiserror::Error, Debug)]
enum Error {
    #[error("Syntax error: {0}")]
    SynError(#[from] syn::Error),
    #[error("{0}")]
    Other(String),
}

fn parse_fields(ps: ParseStream) -> syn::Result<Punctuated<Field, Token![,]>> {
    Punctuated::parse_terminated_with(ps, Field::parse_named)
}

fn extract_param_field_from_meta_list(list: &MetaList) -> Result<Vec<Field>, Error> {
    let punctuated: Punctuated<Field, Token![,]> = list.parse_args_with(parse_fields)?;
    Ok(punctuated.into_iter().collect())
}

fn extract_doc_content(attribute: &Attribute) -> Result<LitStr, Error> {
    let name_value = attribute.meta.require_name_value()?;
    match &name_value.value {
        Expr::Lit(ExprLit{lit: Lit::Str(str), .. }) => Ok(str.clone()),
        o => Err(Error::Other(format!("String don't found in doc attr. There was: \"{}\"", o.to_token_stream())))
    }
}

fn quote_doc(attribute: &Attribute) -> Result<Attribute, Error> {
    let str = extract_doc_content(attribute)?;
    let quoted_str = format!("> {}", str.value());
    let new_lit = LitStr::new(&quoted_str, str.span());

    let new_attr = parse_quote_spanned!(attribute.span() => #[doc = #new_lit]);

    Ok(new_attr)
}

fn quote_docs(doc_attrs: Vec<&Attribute>) -> Vec<Attribute> {
    if doc_attrs.is_empty() {
        return vec![];
    }

    let quoted = doc_attrs
        .iter()
        .flat_map(|s| quote_doc(s).ok().into_iter());

    let prefix = [
      parse_quote!(#[doc = ""]),
      parse_quote!(#[doc = "Component documentation:"]),
      parse_quote!(#[doc = ""]),
    ];

    let suffix = [parse_quote!(#[doc = ""])];

    let result = prefix.into_iter().chain(quoted).chain(suffix.into_iter()).collect();

    result
}

pub fn derive_buildable_impl(item: TokenStream) -> TokenStream {
    let prefix = lc_sim_core_prefix();
    let input = parse_macro_input!(item as DeriveInput);
    let ty_name = &input.ident;

    let data = match input.data {
        Data::Struct(ref data) => data,
        _ => {
            let msg = format!(
                "{ty_name} is not a struct. Only structs are supported for automatic Buildable derivation."
            );
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let params_res: Result<Vec<_>, Error> = input.attrs.iter()
        .filter(|a| a.path().is_ident("parameters"))
        .map(|a| match &a.meta {
            Meta::List(list) => extract_param_field_from_meta_list(list),
            _ => Err(Error::Other("Please specify attribute in form #[parameters( ident1: Type1, ident2: Type2, ...)]".to_owned()))
        })
        .collect();

    let parameters: Vec<Field> = match params_res {
        Ok(v) => v.into_iter().flat_map(|v| v.into_iter()).collect(),
        Err(e) => {
            let msg = e.to_string();
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let doc_attrs = input.attrs.iter()
        .filter(|a| is_doc_attr(a))
        .collect::<Vec<_>>();

    let mut inputs_and_outputs = vec![];
    let mut signals = vec![];
    let mut components = vec![];
    let mut others = vec![];

    for (no, field) in data.fields.iter().enumerate() {
        if is_input_signal(field) || is_output_signal(field) {
            inputs_and_outputs.push((no, field));
        } else if is_signal_field(field) {
            signals.push((no, field));
        } else if is_component_field(field) {
            components.push((no, field));
        } else {
            others.push((no, field));
        }
    }

    let mut fields_rebind = TokenStream2::new();

    for (no, f) in inputs_and_outputs.iter() {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));
        fields_rebind.extend(quote! {
            let #f_name = self.#f_name;
        })
    }

    for (no, f) in parameters.iter().enumerate() {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));
        fields_rebind.extend(quote! {
            #[allow(unused)]
            let #f_name = self.#f_name;
        })
    }

    let mut signal_creation_statements = TokenStream2::new();

    for (no, f) in &signals {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));

        let ty = &f.ty;

        let init_expr_res = f
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("init"))
            .map_or_else(
                || Ok(parse_quote!(Default::default())),
                |attr| attr.parse_args::<Expr>(),
            );
        match init_expr_res {
            Ok(init_expr) => signal_creation_statements.extend(quote! {
                let #f_name: #ty = { #init_expr };
            }),
            Err(e) => {
                let msg = format!("{e}");
                return TokenStream::from(quote_spanned! { e.span() =>
                    compile_error!(#msg)
                });
            }
        }
    }

    let mut components_bindings = vec![];

    for (no, f) in components {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));

        let (span, ty, binding_info) = match extract_component_info(f) {
            Ok(r) => r,
            Err(e) => {
                let msg = format!("Cannot process field \"{f_name}\" due to error: {e}");
                let span = if let ExtractComponentInfoError::SynError(se) = &e {
                    se.span()
                } else {
                    f.span()
                };

                return TokenStream::from(quote_spanned! { span =>
                    compile_error!(#msg)
                });
            }
        };

        components_bindings.push((no, f, span, ty, binding_info));
    }

    let mut component_creation_statements = TokenStream2::new();

    for (no, f, span, ty, binding_info) in &components_bindings {
        let f_name = f
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), f.ty.span()));

        component_creation_statements.extend(component_build_expression(&f_name, span, ty, binding_info));
    }

    let builder_name = Ident::new(&format!("{}Builder", ty_name), Span::call_site());

    let mut builder_fields: Vec<(Field, bool)> = inputs_and_outputs
        .iter()
        .map(|(_, f)| {
            (
                Field {
                    vis: Visibility::Public(Default::default()),
                    ..Field::clone(f)
                },
                true,
            )
        })
        .collect();

    builder_fields.extend(parameters.iter().map(|f| {
        (
            Field {
                vis: Visibility::Public(Default::default()),
                ..Field::clone(f)
            },
            false,
        )
    }));

    let (impl_gen, type_gen, where_c) = input.generics.split_for_impl();

    builder_fields.push((
        Field {
            attrs: vec![parse_quote!(
                #[doc = "Phantom field meant to capture all possible generic parameters. Always added, even for non-generic components."]
            )],
            vis: Visibility::Public(Default::default()),
            mutability: FieldMutability::None,
            ident: Ident::new("_phantom", Span::call_site()).into(),
            colon_token: None,
            ty: create_phantom_data_type(input.generics.params.iter().filter_map(|g| {
                match g {
                    GenericParam::Type(t) => Type::Path(TypePath {
                        qself: None,
                        path: t.ident.clone().into(),
                    })
                    .into(),
                    _ => None,
                }
            })),
        },
        false,
    ));

    let fields_def = match data.fields {
        Fields::Named(_) => Fields::Named(FieldsNamed {
            brace_token: Default::default(),
            named: Punctuated::from_iter(builder_fields.iter().map(|(orig, _)| Field {
                attrs: orig.attrs.iter().filter(|a| is_doc_attr(a)).cloned().collect(),
                ..orig.clone()
            })),
        }),
        // Fields::Unnamed(_) => Fields::Unnamed(FieldsUnnamed{
        //     paren_token: Default::default(),
        //     unnamed: Punctuated::from_iter(builder_fields.drain(..)),
        // }),
        // Fields::Unit => Fields::Unit
        _ => {
            let msg = format!(
                "{ty_name} is not a struct with named fields. Only structs with named fields are supported for automatic Buildable derivation."
            );
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    };

    let quoted_doc = quote_docs(doc_attrs);
    let doc_head_str = format!("Builder for [`{}`]", ty_name);
    let doc_head = [parse_quote!(#[doc = #doc_head_str])];
    let doc_attrs = doc_head
        .into_iter()
        .chain(quoted_doc)
        .collect();

    let builder_struct = ItemStruct {
        attrs: doc_attrs,
        vis: input.vis.clone(),
        struct_token: Default::default(),
        ident: builder_name.clone(),
        generics: input.generics.clone(),
        fields: fields_def,
        semi_token: None,
    };

    let mut fields_assigment = TokenStream2::new();

    for (no, signal) in &signals {
        let s_name = signal
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), signal.ty.span()));

        fields_assigment.extend(quote! {
           #s_name,
        });
    }

    for (no, other) in &others {
        let f_name = other
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), other.ty.span()));

        let init_expr_res = other
            .attrs
            .iter()
            .find(|attr| attr.path().is_ident("init"))
            .map_or_else(
                || Ok(parse_quote!(Default::default())),
                |attr| attr.parse_args::<Expr>(),
            );
        match init_expr_res {
            Ok(init_expr) => fields_assigment.extend(quote! {
               #f_name: { #init_expr },
            }),
            Err(e) => {
                let msg = format!("{e}");
                return TokenStream::from(quote_spanned! { e.span() =>
                    compile_error!(#msg)
                });
            }
        }
    }

    for field in builder_fields
        .iter()
        .filter(|(_, from_base)| *from_base)
        .map(|(f, _)| f)
    {
        if let Some(ident) = &field.ident {
            fields_assigment.extend(quote! {
                #ident,
            })
        } else {
            let msg = "Cannot obtain name of field!";
            return TokenStream::from(quote! {
                compile_error!(#msg)
            });
        }
    }

    for (no, field, _, _, _) in components_bindings {
        let f_name = field
            .ident
            .clone()
            .unwrap_or_else(|| Ident::new(&format!("{no}"), field.ty.span()));
        fields_assigment.extend(quote! {
                #f_name,
        })
    }

    let default_impl = if inputs_and_outputs.is_empty() && parameters.is_empty() {
        quote! {
            #[automatically_derived]
            impl #impl_gen Default for #ty_name #type_gen #where_c {
                fn default() -> Self {
                    #builder_name { _phantom: Default::default() }. build()
                }
            }
        }
    } else {
        quote! {}
    };

    let builder_definition = quote! {
        #builder_struct

        #[automatically_derived]
        impl #impl_gen #prefix::Builder< #ty_name #type_gen > for #builder_name #type_gen #where_c {
            fn build(self) -> #ty_name #type_gen {
                #fields_rebind
                #signal_creation_statements
                #component_creation_statements

                #ty_name {
                    #fields_assigment
                }
            }
        }

        #[automatically_derived]
        impl #impl_gen #prefix::Buildable for #ty_name #type_gen #where_c {
            type ComponentBuilder = #builder_name #type_gen;
        }

        #default_impl
    };

    builder_definition.into()
}
