//! What a word of a spec is, said by the points of its glossary that speak of it.

use spec::Glossary;

#[test]
fn source_directives_are_discoverable_by_diagnostic_or_comment_name() {
    let glossary = Glossary::default();
    for word in ["allow", "stopslop:allow", "stopslop:allow-file"] {
        let help = glossary.about(word).unwrap_or_default();
        assert!(help.starts_with("Source comments"), "{help}");
        assert!(help.contains("stopslop:allow <rule> -- <reason>"), "{help}");
        assert!(help.contains("stopslop:allow-file <rule> -- <reason>"), "{help}");
        assert!(help.contains("cannot be suppressed"), "{help}");
    }
}

#[test]
fn a_word_is_what_speaks_of_it() {
    let glossary = Glossary::default();
    let tests = glossary.about("tests").unwrap_or_default();
    assert!(tests.contains("`tests` says what more is test code"), "{tests}");
    assert!(tests.contains("has all of them.\n\n- "), "{tests}");
    assert!(glossary.about("except").unwrap_or_default().contains("leaves files out of it"));
    let connect = glossary.about("connect").unwrap_or_default();
    for term in ["via=\"cli\"", "runtime call", "resolved import", "`uses` grants permission"] {
        assert!(connect.contains(term), "{connect}");
    }
    assert_eq!(glossary.about("nothing"), None);
    assert!(glossary.text().starts_with("`.stopslop/stopslop.spec` defines the architecture"));
}
