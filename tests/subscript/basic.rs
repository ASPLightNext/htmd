use htmd::options::{BrStyle, Options};
use pretty_assertions::assert_eq;

use super::{TABLE, convert_pure_options, pure, render};

#[test]
fn table_rows_pure() {
    for (html, _, expected) in TABLE {
        assert_eq!(expected, pure(html), "row {html:?}");
    }
}

/// Without whitespace at both ends, the element is written as its content.
#[test]
fn no_neighbor_lookup() {
    assert_eq!("a bc", pure("<p>a <sub> b</sub>c</p>"));
}

/// A hard break at either end moves out with the whitespace, so
/// neither tilde meets a line ending or a space.
#[test]
fn pure_hard_breaks_move_outside() {
    let two_spaces = Options::default();
    let backslash = Options {
        br_style: BrStyle::Backslash,
        ..Default::default()
    };
    assert_eq!(
        "x ~a~  \ny",
        convert_pure_options("<p>x<sub> a<br></sub>y</p>", two_spaces.clone())
    );
    assert_eq!(
        "x ~a~\\\ny",
        convert_pure_options("<p>x<sub> a<br></sub>y</p>", backslash.clone())
    );
    assert_eq!(
        "x  \n~a~ y",
        convert_pure_options("<p>x<sub><br>a </sub>y</p>", two_spaces)
    );
    assert_eq!(
        "x \\\n~a~ y",
        convert_pure_options("<p>x <sub><br>a </sub>y</p>", backslash.clone())
    );
    // Every break at the end moves out, not just the last one.
    let breaks = convert_pure_options("<p>x<sub> a<br><br> </sub>y</p>", backslash.clone());
    assert_eq!("x ~a~\\\n\\\n y", breaks);
    assert_eq!("<p>x <sub>a</sub><br />\n<br />\ny</p>\n", render(&breaks));
    assert_eq!(
        "x ~a~ \\\n\\\ny",
        convert_pure_options("<p>x<sub> a <br><br></sub>y</p>", backslash)
    );
}

/// An inner subscript's tildes drop the outer subscript's.
#[test]
fn nesting() {
    assert_eq!(" ~ab~", pure("<sub> a<sub>b</sub> </sub>"));
}

/// Nothing to subscript, or a `~` the content cannot escape.
#[test]
fn empty_and_unescapable_content() {
    assert_eq!("a b", pure("a<sub>  </sub>b"));
    assert_eq!("ab", pure("a<sub></sub>b"));
    assert_eq!("x `a~` y", pure("x<sub> <code>a~</code> </sub>y"));
}

/// Adjacent subscripts are an adjacent-element run, which pure mode combines
/// into one subscript.
#[test]
fn adjacent_subscripts() {
    for (html, expected) in [
        ("<sub>a</sub><sub>b</sub>", "ab"),
        ("<sub>a</sub><sub>b</sub><sub>c</sub>", "abc"),
        ("x<sub> a</sub><sub>b </sub>y", "x ~ab~ y"),
        ("<sub><em>a</em></sub><sub>b</sub>", "*a*b"),
    ] {
        assert_eq!(expected, pure(html), "{html:?}");
    }
    assert_eq!(
        "<p>x <sub>ab</sub> y</p>\n",
        render(&pure("x<sub> a</sub><sub>b </sub>y"))
    );
}

/// Pure step 1 drops the delimiters of a subscript holding a block and
/// translates its children where the subscript is.
#[test]
fn block_descendants_pure() {
    assert_eq!("a\n\nb", pure("<sub><p>a</p><p>b</p></sub>"));
    assert_eq!("a\n\nb", pure("<sub><p>a</p></sub><sub>b</sub>"));
    assert_eq!("> a", pure("<blockquote><sub><p>a</p></sub></blockquote>"));
    // In an inline context the children are inline too, written like a
    // `<span>`'s.
    assert_eq!("# xa", pure("<h1>x<sub><p>a</p></sub></h1>"));
    assert_eq!(
        pure("<h1>x<span><p>a</p></span></h1>"),
        pure("<h1>x<sub><p>a</p></sub></h1>")
    );
}

/// A subscript inside code is written as the code's text.
#[test]
fn subscript_inside_code() {
    assert_eq!("x `i`", pure("<p>x <code><sub>i</sub></code></p>"));
}
