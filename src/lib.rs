//! # NaN Default Derive Macro
//!
//! A macro which lets you create structs whose floating-point members
//! (f32, f64) are initialized as `NAN` rather than `0.0` by default.
//! That is all.
//!
//! This can be convenient when using this special state of a floating
//! point number to designate it as invalid or uninitialized, rather
//! than wrapping it in an `Option`.
//!
//! # Example
//! ```
//! use nan_default::NanDefault;
//!
//! #[derive(NanDefault)]
//! struct Data {
//!     a: f32,
//!     b: f64,
//!     c: i32,
//! }
//!
//! fn basic() {
//!     let data = Data::default();
//!     assert!(data.a.is_nan());
//!     assert!(data.b.is_nan());
//!     assert_eq!(data.c, 0);
//! }
//! ```
//!
//! # TODO:
//! * Support arrays of floats
//! * Possibly support struct-in-enums or other interesting types

use proc_macro2::TokenStream;
use quote::{quote, ToTokens};
use syn::{parse::Error, parse_macro_input, DeriveInput};

fn get_defaults(body: &syn::Fields) -> Result<TokenStream, Error> {
    match body {
        syn::Fields::Named(ref fields) => {
            let defaults = fields
                .named
                .iter()
                .map(|field| {
                    // TODO: find better way to get the type info
                    let ee = field
                        .ty
                        .to_token_stream()
                        .into_iter()
                        .map(|e| e.to_string())
                        .filter(|e| e == "f32" || e == "f64")
                        .collect::<Vec<_>>();

                    let name = field.ident.as_ref().unwrap().to_string();
                    if !ee.is_empty() {
                        let ty = ee[0].as_str();
                        Ok(format!("{name} : {ty}::NAN")
                            .parse::<TokenStream>()?)
                    } else {
                        Ok(format!("{name} : Default::default()")
                            .parse::<TokenStream>()?)
                    }
                })
                .collect::<Result<Vec<_>, Error>>()?;

            Ok(quote! {
                #( #defaults ),*
            })
        }
        syn::Fields::Unnamed(ref _fields) => Ok(quote! {}),
        &syn::Fields::Unit => Ok(quote! {}),
    }
}

fn impl_nan_derive(input: &DeriveInput) -> Result<TokenStream, Error> {
    let name = &input.ident;

    let (impl_generics, ty_generics, where_clause) =
        input.generics.split_for_impl();

    match input.data {
        syn::Data::Struct(ref body) => {
            let defaults = get_defaults(&body.fields)?;

            let output = quote! {
                #[automatically_derived]
                impl #impl_generics Default for #name #ty_generics #where_clause {
                    fn default() -> Self {
                        Self {
                            #defaults
                        }
                    }
                }
            };
            Ok(output)
        }
        _ => Err(Error::new(name.span(), "Unsupported type")),
    }
}

#[proc_macro_derive(NanDefault)]
pub fn derive_nan_default(
    input: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match impl_nan_derive(&input) {
        Ok(output) => output.into(),
        Err(error) => error.to_compile_error().into(),
    }
}
