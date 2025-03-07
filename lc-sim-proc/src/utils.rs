use proc_macro_crate::{FoundCrate, crate_name};
use proc_macro2::{Ident, Span};
use syn::{Path, PathSegment};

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
