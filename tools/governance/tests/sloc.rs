use noumena_governance::sloc::count_sloc;

#[test]
fn blank_and_comment_only_lines_do_not_count() {
    assert_eq!(count_sloc("\n// a\n/// doc\n//! inner\n\n"), 0);
}

#[test]
fn code_with_trailing_comment_counts_once() {
    assert_eq!(count_sloc("let a = 1; // c\n"), 1);
}

#[test]
fn nested_block_comments() {
    assert_eq!(count_sloc("/* a /* b */ still */\nfn f() {}\n"), 1);
}

#[test]
fn code_after_block_comment_end_counts() {
    assert_eq!(count_sloc("/*\n x\n*/ let a = 1;\n"), 1);
}

#[test]
fn comment_markers_inside_strings_are_code() {
    assert_eq!(
        count_sloc("let s = \"// no\";\nlet t = \"/* no\";\nlet u = 1;\n"),
        3
    );
}

#[test]
fn raw_strings() {
    assert_eq!(count_sloc("let s = r#\"\" // \"#;\nlet x = 2;\n"), 2);
    assert_eq!(count_sloc("let s = r\"\n// in string\n\";\n"), 3);
}

#[test]
fn char_literals_and_lifetimes() {
    assert_eq!(count_sloc("let q = '\"';\n// after\nlet z = 3;\n"), 2);
    assert_eq!(count_sloc("fn f<'a>(x: &'a str) {}\nlet c = '/';\n"), 2);
}

#[test]
fn byte_and_escaped_strings() {
    assert_eq!(count_sloc("let b = b\"\\\"//\";\nlet d = 4;\n"), 2);
}
