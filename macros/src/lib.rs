//! Procedural macros for [`maybe_send_sync`](https://docs.rs/maybe_send_sync).
//!
//! Do not depend on this crate directly; enable the `async_trait` feature of `maybe_send_sync`
//! and use `#[maybe_send_sync::async_trait]`.
#![forbid(unsafe_code)]

use proc_macro::{Delimiter, Group, Literal, Span, TokenStream, TokenTree};

/// Applies `#[async_trait]` when `MaybeSend` requires `Send`, or `#[async_trait(?Send)]`
/// otherwise.
///
/// Takes no arguments. Requires `maybe_send_sync` to be a direct dependency under its default
/// name with the `async_trait` feature enabled.
#[proc_macro_attribute]
pub fn async_trait(args: TokenStream, item: TokenStream) -> TokenStream {
    if let Some(arg) = args.into_iter().next() {
        return compile_error(
            "`#[maybe_send_sync::async_trait]` takes no arguments; `maybe_send_sync` selects `?Send`",
            arg.span(),
        );
    }
    macro_call("::maybe_send_sync::__async_trait!", item)
}

/// `path! { body }`, with call-site spans on `path!`.
fn macro_call(path: &str, body: TokenStream) -> TokenStream {
    let mut tokens: TokenStream = path.parse().expect("valid macro path");
    tokens.extend([TokenTree::Group(Group::new(Delimiter::Brace, body))]);
    tokens
}

/// `::core::compile_error! { "message" }` spanned at `span`.
fn compile_error(message: &str, span: Span) -> TokenStream {
    let mut literal = Literal::string(message);
    literal.set_span(span);
    macro_call("::core::compile_error!", TokenTree::Literal(literal).into())
        .into_iter()
        .map(|mut token| {
            token.set_span(span);
            token
        })
        .collect()
}
