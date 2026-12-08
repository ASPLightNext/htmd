//! Tests of the "Subscript" section of `translation_approach.md`. Every
//! conversion here is htmd's own output. Where a test also renders that output,
//! it reads it back with pulldown-cmark 0.13.4 and
//! `ENABLE_SUBSCRIPT | ENABLE_STRIKETHROUGH`, the reader the section assumes;
//! a block fallback is checked once more by parsing the rendered HTML into a
//! DOM, since a `<p>` the renderer writes around a block can rearrange it.

use htmd::{
    HtmlToMarkdown,
    options::{Options, TranslationMode},
};
use pulldown_cmark::Options as CommonMarkOptions;
use scraper::Html;

use crate::common::{convert_faithful, convert_pure, render_markdown};

mod basic;
mod basic_faithful;

fn convert_pure_options(html: &str, options: Options) -> String {
    HtmlToMarkdown::builder()
        .options(Options {
            translation_mode: TranslationMode::Pure,
            ..options
        })
        .build()
        .convert(html)
        .unwrap()
}

/// `markdown` read back by the reader the section assumes.
fn render(markdown: &str) -> String {
    render_markdown(
        markdown,
        CommonMarkOptions::ENABLE_SUBSCRIPT | CommonMarkOptions::ENABLE_STRIKETHROUGH,
    )
}

/// The `<body>` of the DOM an HTML5 parser builds from `html`.
fn dom(html: &str) -> String {
    let document = Html::parse_document(html);
    let body = scraper::Selector::parse("body").unwrap();
    document.select(&body).next().unwrap().inner_html()
}

fn faithful(html: &str) -> String {
    convert_faithful(html).unwrap()
}

fn pure(html: &str) -> String {
    convert_pure(html).unwrap()
}

/// The section's table, row by row: HTML in, faithful expected, pure expected.
const TABLE: [(&str, &str, &str); 16] = [
    ("x<sub> a </sub>y", "x ~a~ y", "x ~a~ y"),
    ("<sub>a</sub>", "<sub>a</sub>", "a"),
    ("x <sub>i</sub> y", "x <sub>i</sub> y", "x i y"),
    ("H<sub>2</sub>O", "H<sub>2</sub>O", "H2O"),
    ("H<sub> 2</sub>O", "H<sub> 2</sub>O", "H 2O"),
    ("H<sub>2 </sub>O", "H<sub>2 </sub>O", "H2 O"),
    ("a~b", r"a\~b", r"a\~b"),
    ("x<sub> a~b </sub>y", r"x ~a\~b~ y", r"x ~a\~b~ y"),
    ("a<sub> </sub>b", "a<sub> </sub>b", "a b"),
    ("a<sub></sub>b", "a<sub></sub>b", "ab"),
    (
        r#"x<sub class="c"> a </sub>y"#,
        r#"x<sub class="c"> a </sub>y"#,
        "x ~a~ y",
    ),
    ("x<sub> <em>a</em> </sub>y", "x ~*a*~ y", "x ~*a*~ y"),
    (
        "x<sub> <sub>a</sub> </sub>y",
        "x ~<sub>a</sub>~ y",
        "x ~a~ y",
    ),
    (
        "x<sub> <sub> a </sub> </sub>y",
        "x<sub> ~a~ </sub>y",
        "x ~a~ y",
    ),
    ("<sub>a</sub><sub>b</sub>", "<sub>a</sub><sub>b</sub>", "ab"),
    (
        "<sub><p>a</p><p>b</p></sub>",
        "<sub>\n<p>a</p><p>b</p></sub>",
        "a\n\nb",
    ),
];
