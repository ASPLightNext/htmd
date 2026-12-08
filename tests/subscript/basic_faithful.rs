use htmd::options::{CodeBlockStyle, HeadingStyle, LinkStyle, Options};
use pretty_assertions::assert_eq;

use super::{TABLE, dom, faithful, render};
use crate::common::convert_faithful_options;

#[test]
fn table_rows_faithful() {
    for (html, expected, _) in TABLE {
        assert_eq!(expected, faithful(html), "row {html:?}");
    }
}

/// Each faithful row reads back as the `<sub>` it came from: a Markdown
/// subscript, or the serialized element.
#[test]
fn table_rows_render() {
    for (html, rendered) in [
        ("x<sub> a </sub>y", "<p>x <sub>a</sub> y</p>\n"),
        ("<sub>a</sub>", "<p><sub>a</sub></p>\n"),
        ("x <sub>i</sub> y", "<p>x <sub>i</sub> y</p>\n"),
        ("H<sub>2</sub>O", "<p>H<sub>2</sub>O</p>\n"),
        ("H<sub> 2</sub>O", "<p>H<sub> 2</sub>O</p>\n"),
        ("a~b", "<p>a~b</p>\n"),
        ("x<sub> a~b </sub>y", "<p>x <sub>a~b</sub> y</p>\n"),
        (
            "x<sub> <em>a</em> </sub>y",
            "<p>x <sub><em>a</em></sub> y</p>\n",
        ),
        (
            "x<sub> <sub>a</sub> </sub>y",
            "<p>x <sub><sub>a</sub></sub> y</p>\n",
        ),
    ] {
        assert_eq!(rendered, render(&faithful(html)), "row {html:?}");
    }
}

/// Moving whitespace outside both tildes is safe whatever the element's
/// neighbors: a letter, a parent's delimiter, or another subscript.
#[test]
fn edge_whitespace_needs_no_neighbors() {
    for html in [
        "<p>a<sub> i </sub>b</p>",
        "<p>(<sub> i </sub>)</p>",
        "<p><em>x<sub> i </sub>y</em></p>",
        "<p>x<sub> i </sub><span>O</span></p>",
    ] {
        let markdown = faithful(html);
        assert!(!markdown.contains("<sub>"), "{html:?}: {markdown:?}");
        assert_eq!(
            2 * html.matches("<sub>").count(),
            render(&markdown).matches("sub>").count(),
            "{html:?}: {markdown:?}"
        );
    }
    // Adjacent equal subscripts are a run, which faithful mode serializes.
    assert_eq!(
        "a<sub> i </sub><sub> j </sub>b",
        faithful("<p>a<sub> i </sub><sub> j </sub>b</p>")
    );
    // A non-breaking space is whitespace too.
    assert_eq!(
        "a\u{a0}~i~\u{a0}b",
        faithful("<p>a<sub>&nbsp;i&nbsp;</sub>b</p>")
    );
    assert_eq!(
        "<p>a\u{a0}<sub>i</sub>\u{a0}b</p>\n",
        render(&faithful("<p>a<sub>&nbsp;i&nbsp;</sub>b</p>"))
    );
    // At a paragraph's start the moved whitespace stays, as emphasis's does.
    assert_eq!(" *a* b", faithful("<p><em> a</em> b</p>"));
    assert_eq!(" ~a~ b", faithful("<p><sub> a </sub>b</p>"));
}

/// Without whitespace at both ends, the element is serialized whatever its
/// neighbors, with its edge whitespace inside.
#[test]
fn no_neighbor_lookup() {
    for html in [
        "<p>x <sub>i</sub> y</p>",
        "<p>x, <sub>i</sub>, y</p>",
        "<h1><sub>i</sub></h1>",
        r#"<p><a href="u"><sub>i</sub></a></p>"#,
        "<p>a <sub> b</sub>c</p>",
        "<p>a<sub>b </sub> c</p>",
    ] {
        let markdown = faithful(html);
        assert!(markdown.contains("<sub>"), "{html:?}: {markdown:?}");
        assert!(render(&markdown).contains("<sub>"), "{html:?}");
    }
    assert_eq!("a <sub> b</sub>c", faithful("<p>a <sub> b</sub>c</p>"));
}

/// Faithful mode writes a `<br>` at either end as a tag, which is content.
#[test]
fn hard_break_is_content() {
    assert_eq!("x ~a<br>~ y", faithful("<p>x<sub> a<br> </sub>y</p>"));
    assert_eq!("<p>x <sub>a<br></sub> y</p>\n", render("x ~a<br>~ y"));
}

/// Faithful step 2: attributes. A subscript inside a subscript follows emphasis
/// inside emphasis: the inner one is translated, and the outer one is
/// serialized when the inner one's tildes are in its content.
#[test]
fn attributes_and_nesting() {
    assert_eq!("<em>*a*</em>", faithful("<em><em>a</em></em>"));
    assert_eq!(
        "x<sub> ~a~ </sub>y",
        faithful("x<sub> <sub> a </sub> </sub>y")
    );
    assert_eq!(
        "<p>x<sub> <sub>a</sub> </sub>y</p>\n",
        render(&faithful("x<sub> <sub> a </sub> </sub>y"))
    );
    assert_eq!(
        r#"x <sub title="t">a</sub> y"#,
        faithful(r#"x <sub title="t">a</sub> y"#)
    );
    assert_eq!(" ~a<sub>b</sub>~", faithful("<sub> a<sub>b</sub> </sub>"));
    assert_eq!(
        " ~a.<sub>.b</sub> c~",
        faithful("<sub> a.<sub>.b</sub> c </sub>")
    );
    assert_eq!(
        "<p><sub>a.<sub>.b</sub> c</sub></p>\n",
        render(&faithful("<sub> a.<sub>.b</sub> c </sub>"))
    );
}

/// Nothing to subscript, or a `~` the content cannot escape.
#[test]
fn empty_and_unescapable_content() {
    // The walk collapses the whitespace of a text node, as for any element.
    assert_eq!("a<sub> </sub>b", faithful("a<sub>  </sub>b"));
    // A code span's tilde is literal, so the element falls back.
    assert_eq!(
        "x<sub> `a~` </sub>y",
        faithful("x<sub> <code>a~</code> </sub>y")
    );
}

/// Adjacent subscripts are an adjacent-element run, which faithful mode
/// serializes element by element.
#[test]
fn adjacent_subscripts() {
    for (html, expected) in [
        ("<sub>a</sub><sub>b</sub>", "<sub>a</sub><sub>b</sub>"),
        (
            "<sub>a</sub><sub>b</sub><sub>c</sub>",
            "<sub>a</sub><sub>b</sub><sub>c</sub>",
        ),
        (
            "x<sub> a</sub><sub>b </sub>y",
            "x<sub> a</sub><sub>b </sub>y",
        ),
        (
            "<sub><em>a</em></sub><sub>b</sub>",
            "<sub>*a*</sub><sub>b</sub>",
        ),
    ] {
        assert_eq!(expected, faithful(html), "{html:?}");
    }
}

/// Faithful step 1's block fallback: in a block context, faithful mode writes a
/// subscript holding a block as an HTML block. The rendered HTML parses back to
/// the source's structure, with a line ending added at the start of `<sub>`.
#[test]
fn block_descendants_faithful() {
    let html = "<sub><p>a</p><p>b</p></sub>";
    let markdown = faithful(html);
    assert_eq!("<sub>\n<p>a</p><p>b</p></sub>", markdown);
    let rendered = render(&markdown);
    assert_eq!("<sub>\n<p>a</p><p>b</p></sub>", rendered);
    assert_eq!(dom(html), dom(&rendered).replacen("<sub>\n", "<sub>", 1));

    // With attributes, inside a blockquote, beside text, and holding a `<pre>`.
    assert_eq!(
        "<sub class=\"x\">\n<p>a</p></sub>",
        faithful(r#"<sub class="x"><p>a</p></sub>"#)
    );
    let quoted = "<blockquote><sub><p>a</p></sub></blockquote>";
    assert_eq!("> <sub>\n> <p>a</p></sub>", faithful(quoted));
    assert_eq!(
        dom(quoted),
        dom(&render(&faithful(quoted)))
            .replace("<sub>\n", "<sub>")
            .replace("\n", "")
    );
    let beside = "x<sub><p>a</p></sub>y";
    assert_eq!("x\n\n<sub>\n<p>a</p></sub>\n\ny", faithful(beside));
    assert_eq!(
        "<p>x</p>\n<sub>\n<p>a</p></sub>\n<p>y</p>\n",
        render(&faithful(beside))
    );
    assert_eq!(
        "<sub>\n<pre>a</pre></sub>",
        faithful("<sub><pre>a</pre></sub>")
    );

    // An inline context needs no block: a heading's raw HTML holds the `<p>`.
    assert_eq!(
        "# x<sub><p>a</p></sub>",
        faithful("<h1>x<sub><p>a</p></sub></h1>")
    );
    assert_eq!(
        dom("<h1>x<sub><p>a</p></sub></h1>"),
        dom(&render(&faithful("<h1>x<sub><p>a</p></sub></h1>"))).trim_end()
    );
}

/// Why faithful step 1 needs a block, read by the parser alone (handwritten
/// Markdown, not an htmd conversion): written as a subscript, or as a raw HTML
/// inline, the element sits in the paragraph the renderer writes, and the HTML
/// parser closes that paragraph at the inner `<p>`, leaving the `<sub>` empty.
#[test]
fn block_descendant_breaks_a_paragraph_parser_only() {
    for markdown in ["~<p>a</p><p>b</p>~", "<sub><p>a</p><p>b</p></sub>"] {
        assert_eq!(
            "<p><sub></sub></p><p>a</p><p>b</p><p></p>",
            dom(&render(markdown)).trim_end(),
            "{markdown:?}"
        );
    }
}

/// Literal tildes: a run of one or two is escaped anywhere in a text node; a
/// longer run at a text node's start and inside subscript content, every tilde
/// of it.
#[test]
fn literal_tilde_runs() {
    assert_eq!(r"a\~b \~\~c", faithful("<p>a~b ~~c</p>"));
    assert_eq!("<p>a~b ~~c</p>\n", render(r"a\~b \~\~c"));
    assert_eq!(r"\~\~\~ foo", faithful("<p>~~~ foo</p>"));
    assert_eq!(
        "A sentence containing ~~~",
        faithful("<p>A sentence containing ~~~</p>")
    );
    // At a text node's start mid-line, every tilde: escaping only the first
    // would leave a `~~` that pairs into a strikethrough.
    let html = "<p><em>a</em>~~~b c~~~<em>d</em>~~~e</p>";
    assert_eq!(r"*a*\~\~\~b c~~~*d*\~\~\~e", faithful(html));
    assert_eq!(
        "<p><em>a</em>~~~b c~~~<em>d</em>~~~e</p>\n",
        render(&faithful(html))
    );
    assert!(render(r"*a*\~~~b c~~~*d*\~~~e").contains("<del>"));
    // Inside subscript content.
    assert_eq!(r"x ~a\~\~b~ y", faithful("<p>x<sub> a~~b </sub>y</p>"));
    assert_eq!(r"x ~a \~\~\~ b~ y", faithful("x<sub> a ~~~ b </sub>y"));
    assert_eq!(
        "<p>x <sub>a ~~~ b</sub> y</p>\n",
        render(&faithful("x<sub> a ~~~ b </sub>y"))
    );
    // An image description escapes a run of one or two.
    assert_eq!(
        r"![a\~b~~~c](i)",
        faithful(r#"<img src="i" alt="a~b~~~c">"#)
    );
}

/// Code spans, code blocks, math, autolinks, and link destinations keep their
/// tildes as written.
#[test]
fn literal_contexts_keep_tildes() {
    assert_eq!("`a~b`", faithful("<p><code>a~b</code></p>"));
    assert_eq!(
        "```\n~~~\na~b\n```",
        convert_faithful_options(
            "<pre><code>~~~\na~b</code></pre>",
            Options {
                code_block_style: CodeBlockStyle::Fenced,
                ..Default::default()
            }
        )
        .unwrap()
    );
    assert_eq!(
        "$a~b$",
        faithful(r#"<p><span class="math math-inline">a~b</span></p>"#)
    );
    assert_eq!(
        "<https://x.org/~u>",
        convert_faithful_options(
            r#"<p><a href="https://x.org/~u">https://x.org/~u</a></p>"#,
            Options {
                link_style: LinkStyle::InlinedPreferAutolinks,
                ..Default::default()
            }
        )
        .unwrap()
    );
    assert_eq!(
        "[t](https://x.org/~u)",
        faithful(r#"<p><a href="https://x.org/~u">t</a></p>"#)
    );
    // A subscript inside code stays code: faithful mode serializes the code.
    assert_eq!(
        "x <code><sub>i</sub></code>",
        faithful("<p>x <code><sub>i</sub></code></p>")
    );
}

/// Column widths and setext underlines count the subscript's tildes.
#[test]
fn widths_count_tildes() {
    assert_eq!(
        "| h      |\n| ------ |\n| ab ~i~ |",
        faithful(
            "<table><thead><tr><th>h</th></tr></thead><tbody><tr><td>ab<sub> i </sub></td></tr></tbody></table>"
        )
    );
    assert_eq!(
        "x ~i~\n=====",
        convert_faithful_options(
            "<h1>x<sub> i </sub></h1>",
            Options {
                heading_style: HeadingStyle::Setex,
                ..Default::default()
            }
        )
        .unwrap()
    );
}

/// A fallback reuses the content already walked, so a referenced link inside
/// is collected once.
#[test]
fn fallback_collects_a_referenced_link_once() {
    let options = Options {
        link_style: LinkStyle::Referenced,
        ..Default::default()
    };
    assert_eq!(
        "H<sub>[a][1]</sub>O\n\n[1]: u",
        convert_faithful_options(r#"<p>H<sub><a href="u">a</a></sub>O</p>"#, options).unwrap()
    );
}

/// A `^` is not special to this section: it is left as written.
#[test]
fn carets_are_left_alone() {
    assert_eq!("x ~a^ b~ y", faithful("x<sub> a^ b </sub>y"));
    assert_eq!("a^ b", faithful("<p>a^ b</p>"));
}
