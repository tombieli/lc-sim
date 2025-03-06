use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    ConstParam, GenericParam, Generics, Lifetime, LifetimeParam, Path, PathSegment, Token,
    TypeParam,
};

pub(crate) fn generics_anonymisation(generics: &Generics) -> Generics {
    let anon_list: Punctuated<GenericParam, Token![,]> = generics
        .params
        .iter()
        .map(|p| match p {
            GenericParam::Lifetime(ltp) => GenericParam::Lifetime(LifetimeParam {
                attrs: vec![],
                lifetime: Lifetime::new("'_", ltp.lifetime.span()),
                colon_token: None,
                bounds: Default::default(),
            }),
            GenericParam::Type(tp) => GenericParam::Type(TypeParam {
                attrs: vec![],
                ident: Ident::new("_", tp.span()),
                colon_token: None,
                bounds: Default::default(),
                eq_token: None,
                default: None,
            }),
            GenericParam::Const(cp) => GenericParam::Const(ConstParam {
                attrs: vec![],
                const_token: Default::default(),
                ident: Ident::new("_", cp.span()),
                colon_token: Default::default(),
                ty: cp.ty.clone(),
                eq_token: None,
                default: None,
            }),
        })
        .collect();

    Generics {
        lt_token: generics.lt_token.clone(),
        params: anon_list,
        gt_token: generics.gt_token.clone(),
        where_clause: None,
    }
}

pub(crate) fn lc_sim_prefix_with_custom_segments(
    segments: impl IntoIterator<Item = PathSegment>,
) -> Path {
    let lc_sim_crate = crate_name("lc-sim").expect("lc-sim is present in `Cargo.toml`");

    let (prefix, base_segment) = match lc_sim_crate {
        FoundCrate::Itself => (
            None,
            PathSegment::from(Ident::new("crate", Span::call_site())),
        ),
        FoundCrate::Name(lc_sim_name) => (
            Some(Default::default()),
            PathSegment::from(Ident::new(&lc_sim_name, Span::call_site())),
        ),
    };

    Path {
        leading_colon: prefix,
        segments: [base_segment].into_iter().chain(segments).collect(),
    }
}

pub(crate) fn lc_sim_core_prefix() -> Path {
    lc_sim_prefix_with_custom_segments([PathSegment::from(Ident::new("core", Span::call_site()))])
}

pub(crate) fn lc_sim_prefix() -> Path {
    lc_sim_prefix_with_custom_segments([])
}
