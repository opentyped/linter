//! What a word of a spec is, said by the points of its description that name it.

#[test]
fn a_word_is_what_names_it() {
    let tests = spec::word("tests").unwrap_or_default();
    assert!(tests.contains("`tests` says what more is test code"), "{tests}");
    assert!(spec::word("except").unwrap_or_default().contains("leaves files out of it"));
    assert_eq!(spec::word("nothing"), None);
}
