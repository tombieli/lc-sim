use proc_macro2::{Ident, Span};
use proc_macro_crate::{crate_name, FoundCrate};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{AngleBracketedGenericArguments, Attribute, Field, GenericArgument, Path, PathArguments, PathSegment, Type, TypePath, TypeTuple};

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

pub(crate) fn create_phantom_data_type(generic_arguments: impl IntoIterator<Item = Type>) -> Type {
    let type_tuple = Type::Tuple(TypeTuple{
        paren_token: Default::default(),
        elems: Punctuated::from_iter(generic_arguments),
    });
    
    let segments = [
        PathSegment::from(Ident::new("std", Span::call_site())),
        PathSegment::from(Ident::new("marker", Span::call_site())),
        PathSegment {
            ident: Ident::new("PhantomData", Span::call_site()),
            arguments: PathArguments::AngleBracketed(AngleBracketedGenericArguments {
                colon2_token: None,
                lt_token: Default::default(),
                args: Punctuated::from_iter([GenericArgument::Type(type_tuple)]),
                gt_token: Default::default(),
            }),
        },
    ];

    Type::Path(TypePath {
        qself: None,
        path: Path {
            leading_colon: None,
            segments: Punctuated::from_iter(segments),
        },
    })
}

pub(crate) fn field_has_attribute(field: &Field, test: impl Fn(&Attribute) -> bool) -> bool {
    for attr in field.attrs.iter() {
        if test(attr) {
            return true;
        }
    }

    false
}

pub(crate) fn is_component_field(field: &Field) -> bool {
    field_has_attribute(field, |attr| attr.path().is_ident("component"))
}

pub(crate) fn is_signal_field(field: &Field) -> bool {
    field_has_attribute(field, |attr| attr.path().is_ident("signal"))
}

pub(crate) fn is_switchable_field(field: &Field) -> bool {
    field_has_attribute(field, |attr| attr.path().is_ident("signal") || attr.path().is_ident("component"))
}

pub(crate) fn is_input_signal(field: &Field) -> bool {
    if let Type::Path(path) = &field.ty {
        if let Some(last_segment) = path.path.segments.last() {
            return last_segment.ident == "InputSignal";
        }
    }
    
    field_has_attribute(field, |attr| attr.path().is_ident("input"))
}

pub(crate) fn is_output_signal(field: &Field) -> bool {
    if let Type::Path(path) = &field.ty {
        if let Some(last_segment) = path.path.segments.last() {
            return last_segment.ident == "OutputSignal";
        }
    }

    field_has_attribute(field, |attr| attr.path().is_ident("output"))
}

pub(crate) fn is_doc_attr(attr: &Attribute) -> bool {
    let path = attr.path();
    if let Some(last_seg) = path.segments.last() {
        return last_seg.ident == "doc";
    }
    false
}

pub(crate) fn span_for_field(field: &Field) -> Span {
    field.ident
        .as_ref()
        .map(|i| i.span())
        .unwrap_or_else(|| field.ty.span())
}