use super::lc_sim_core_prefix;
use crate::utils::lc_sim_prefix;
use proc_macro::TokenStream;
use proc_macro2::{Ident, Span};
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::token::Bracket;
use syn::*;

struct RangeIndexExpr {
    ident: Ident,
    bracket_token: Bracket,
    range_expr: ExprRange,
}

impl ToTokens for RangeIndexExpr {
    fn to_tokens(&self, tokens: &mut proc_macro2::TokenStream) {
        self.ident.to_tokens(tokens);
        self.bracket_token
            .surround(tokens, |t| self.range_expr.to_tokens(t));
    }
}

enum SensitivityExpr {
    Single(Ident),
    RangeIndex(RangeIndexExpr),
}

impl Parse for SensitivityExpr {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ident: Ident = input.parse()?;
        if input.peek(token::Bracket) {
            let content;
            let bracket_token = bracketed!(content in input);
            let range_expr = content.parse()?;

            Ok(SensitivityExpr::RangeIndex(RangeIndexExpr {
                ident,
                bracket_token,
                range_expr,
            }))
        } else {
            Ok(SensitivityExpr::Single(ident))
        }
    }
}

struct SensitivityList {
    sensitivity_exprs: Punctuated<SensitivityExpr, Token![,]>,
}

impl Parse for SensitivityList {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let signals = input.call(Punctuated::<_, _>::parse_separated_nonempty)?;
        Ok(Self {
            sensitivity_exprs: signals,
        })
    }
}

fn validate_type(
    ty: &Type,
    ty_name: &'static str,
    generics_validator: impl FnOnce(&PathArguments) -> bool,
) -> bool {
    if let Type::Path(TypePath {
        qself: None::<QSelf>,
        path,
    }) = ty
    {
        let element = path.segments.iter().find(|ps| ps.ident == ty_name);
        if let Some(PathSegment { arguments, .. }) = element {
            return generics_validator(arguments);
        }
    }
    false
}

fn validate_generics(
    path_arguments: &PathArguments,
    type_validator: impl Fn(&Type) -> bool,
) -> bool {
    if let PathArguments::AngleBracketed(rc_gen) = path_arguments {
        rc_gen.args.iter().any(|ga| {
            if let GenericArgument::Type(ty) = ga {
                type_validator(ty)
            } else {
                false
            }
        })
    } else {
        false
    }
}

fn is_component_type_valid(component_pat_type: &PatType) -> bool {
    if let Pat::Ident(_) = component_pat_type.pat.as_ref() {
        //NOP
    } else {
        return false;
    }

    let ty = component_pat_type.ty.as_ref();

    validate_type(ty, "Rc", |rc_path| {
        validate_generics(rc_path, |rc_sub| {
            validate_type(rc_sub, "RefCell", |refcell_path| {
                validate_generics(refcell_path, |refcell_sub| {
                    validate_type(refcell_sub, "Self", |_| true)
                })
            })
        })
    })
}

fn extract_component_arg_name(component_fn_arg: &FnArg) -> Option<Ident> {
    if let FnArg::Typed(component_pat_type) = component_fn_arg {
        if let Pat::Ident(PatIdent { ident, .. }) = component_pat_type.pat.as_ref() {
            return Some(ident.clone());
        }
    }
    None
}

fn is_api_arg_type_valid(api_arg_type: &PatType) -> bool {
    let ty = api_arg_type.ty.as_ref();

    validate_type(ty, "SimulationApi", |_| true)
}

pub fn process_impl(attr: TokenStream, item: TokenStream) -> TokenStream {
    let sensitivity_list = parse_macro_input!(attr as SensitivityList);
    let function = parse_macro_input!(item as ImplItemFn);
    let args = function.sig.inputs.iter().collect::<Vec<_>>();
    let base_prefix = lc_sim_prefix();
    let core_prefix = lc_sim_core_prefix();

    let lifetime = function.sig.generics.params.iter().find_map(|gp| match gp {
        GenericParam::Lifetime(ltp) => Some(&ltp.lifetime),
        _ => None,
    });

    let (lifetime, need_to_append_lt) = if let Some(l) = lifetime {
        (l.clone(), false)
    } else {
        (Lifetime::new("'a", Span::call_site()), true)
    };

    let (component_arg, api_arg, api_used) = match *args.as_slice() {
        [
            ca @ FnArg::Typed(component_pat_type),
            aa @ FnArg::Typed(api_arg_type),
        ] if is_component_type_valid(component_pat_type) && is_api_arg_type_valid(api_arg_type) => {
            (ca.clone(), aa.clone(), true)
        }
        [ca @ FnArg::Typed(component_pat_type)] if is_component_type_valid(component_pat_type) => {
            let aa: FnArg = parse_quote! { _: #core_prefix :: SimulationApi<#lifetime> };
            (ca.clone(), aa, false)
        }
        _ => {
            let msg = "Process function should have one of following signatures: fn some_process(component: Rc<RefCell<Self>>) or fn some_process(component: Rc<RefCell<Self>>, simulation_api: SimulationApi)";
            return quote! {
                compile_error!(#msg)
            }
            .into();
        }
    };

    let component_arg_name = extract_component_arg_name(&component_arg)
        .expect("Component arg name should be obtainable");

    let wait_list: Punctuated<Expr, Token![,]> = sensitivity_list
        .sensitivity_exprs
        .iter()
        .filter_map(|expr| match expr {
            SensitivityExpr::Single(sn) => Some(sn),
            _ => None,
        })
        .map(|sn| {
            let res: Expr = parse_quote! { #base_prefix :: core::ReadableSignal::subscribers (& rc_cloned.borrow().#sn) };
            res
        })
        .collect();

    let chains: Punctuated<ExprCall, Token![.]> = sensitivity_list
        .sensitivity_exprs
        .into_iter()
        .filter_map(|expr| match expr {
            SensitivityExpr::RangeIndex(rexp) => Some(rexp),
            _ => None,
        })
        .map(|rexpr| {
            let res: ExprCall = parse_quote! { chain( #base_prefix :: core::ReadableSignalsIterable::subscribers( & rc_cloned.borrow().#rexpr )) };
            res
        })
        .collect();

    let first_dot: Option<Token![.]> = if !chains.is_empty() {
        Some(Default::default())
    } else {
        None
    };

    let internal_fun_name = Ident::new(&format!("___impl_{}", function.sig.ident),  Span::call_site());

    let internal_fun_call: Stmt = if api_used {
        let internal_fun_name = internal_fun_name.clone();
        let api_arg_name = extract_component_arg_name(&api_arg)
            .expect("Api arg name should be obtainable");
        parse_quote!( Self::#internal_fun_name ( #component_arg_name.clone(), #api_arg_name.clone() ).await; )
    } else {
        let internal_fun_name = internal_fun_name.clone();
        parse_quote!( Self::#internal_fun_name ( #component_arg_name.clone() ).await; )
    };

    let refined_block: Block = parse_quote! {
        {
            loop {
                {
                    let rc_cloned = #component_arg_name.clone();
                    let f = #base_prefix :: core::SignalSubscribers::wait_for_event_on_any(
                        [#wait_list].into_iter() #first_dot #chains
                    );
                    f.await
                }
                #internal_fun_call
            }
        }
    };

    let async_token = Token![async](Span::call_site());

    let generic_ext = if need_to_append_lt {
        Some(GenericParam::Lifetime(LifetimeParam {
            attrs: vec![],
            lifetime,
            colon_token: None,
            bounds: Default::default(),
        }))
    } else {
        None
    };

    let base_fun = function.clone();
    let base_sig = base_fun.sig.clone();

    let refined_fun = ImplItemFn {
        attrs: vec![],
        sig: Signature {
            asyncness: Some(async_token.clone()),
            inputs: [component_arg, api_arg].into_iter().collect(),
            generics: Generics {
                params: base_sig
                    .generics
                    .params
                    .into_iter()
                    .chain(generic_ext)
                    .collect(),
                ..base_sig.generics
            },
            ..base_sig
        },
        block: refined_block,
        ..base_fun
    };

    let internal_fun = ImplItemFn {
        attrs: vec![],
        sig: Signature {
            asyncness: Some(async_token),
            ident: internal_fun_name,
            ..function.sig
        },
        ..function
    };

    let result_ts = quote! {
        #refined_fun

        #internal_fun
    };

    result_ts.into()
}
