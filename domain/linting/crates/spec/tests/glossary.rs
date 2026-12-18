//! What a word of a spec is, said by the points of its glossary that speak of it.

use spec::Glossary;

#[test]
fn a_word_is_what_speaks_of_it() {
    let glossary = Glossary::default();
    let tests = glossary.about("tests").unwrap_or_default();
    assert!(tests.contains("`tests` says what more is test code"), "{tests}");
    assert!(tests.contains("has all of them.\n\n- "), "{tests}");
    assert!(glossary.about("except").unwrap_or_default().contains("leaves files out of it"));
    assert_eq!(glossary.about("nothing"), None);
    assert!(glossary.text().starts_with("`arch.spec`: what a repository is held to"));
}
