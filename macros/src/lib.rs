//! Procedural macros for [`maybe_send_sync`](https://docs.rs/maybe_send_sync).
//!
//! Do not depend on this crate directly; enable the `async_trait` feature of `maybe_send_sync`
//! and use `#[maybe_send_sync::async_trait]`.
#![forbid(unsafe_code)]

use proc_macro::{Delimiter, Group, Ident, Literal, Punct, Spacing, Span, TokenStream, TokenTree};

/// Forwards the item to `::maybe_send_sync::__async_trait!`, which applies `#[async_trait]` or
/// `#[async_trait(?Send)]` according to the mode `maybe_send_sync` was compiled with.
#[proc_macro_attribute]
pub fn async_trait(args: TokenStream, item: TokenStream) -> TokenStream {
    if let Some(arg) = args.into_iter().next() {
        return compile_error(
            "`#[maybe_send_sync::async_trait]` takes no arguments; `maybe_send_sync` selects `?Send`",
            arg.span(),
        );
    }
    path(&["maybe_send_sync", "__async_trait"])
        .into_iter()
        .chain([
            TokenTree::Punct(Punct::new('!', Spacing::Alone)),
            TokenTree::Group(Group::new(Delimiter::Brace, item)),
        ])
        .collect()
}

/// `::a::b` with call-site spans.
fn path(segments: &[&str]) -> Vec<TokenTree> {
    let mut tokens = Vec::with_capacity(segments.len() * 3);
    for segment in segments {
        tokens.push(TokenTree::Punct(Punct::new(':', Spacing::Joint)));
        tokens.push(TokenTree::Punct(Punct::new(':', Spacing::Alone)));
        tokens.push(TokenTree::Ident(Ident::new(segment, Span::call_site())));
    }
    tokens
}

/// `::core::compile_error! { "message" }` spanned at `span`.
fn compile_error(message: &str, span: Span) -> TokenStream {
    let mut tokens = path(&["core", "compile_error"]);
    tokens.push(TokenTree::Punct(Punct::new('!', Spacing::Alone)));
    let mut literal = Literal::string(message);
    literal.set_span(span);
    tokens.push(TokenTree::Group(Group::new(
        Delimiter::Brace,
        TokenStream::from(TokenTree::Literal(literal)),
    )));
    tokens
        .into_iter()
        .map(|mut token| {
            token.set_span(span);
            token
        })
        .collect()
}
