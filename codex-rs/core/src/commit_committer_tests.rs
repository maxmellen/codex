use super::CommitterIdentity;
use pretty_assertions::assert_eq;

#[test]
fn parse_committer_identity_trims_and_normalizes() {
    let identity =
        CommitterIdentity::parse("  Codex Bot <noreply@example.com>  ").expect("valid identity");

    assert_eq!(identity.to_string(), "Codex Bot <noreply@example.com>");
    assert_eq!(
        identity.committer_env(),
        std::collections::HashMap::from([
            ("GIT_COMMITTER_NAME".to_string(), "Codex Bot".to_string()),
            (
                "GIT_COMMITTER_EMAIL".to_string(),
                "noreply@example.com".to_string(),
            ),
        ])
    );
}

#[test]
fn parse_committer_identity_rejects_invalid_values() {
    for (value, expected) in [
        ("Codex Bot", "must use `Name <email>` format"),
        ("<noreply@example.com>", "name must not be empty"),
        ("Codex Bot <>", "email must not be empty"),
        (
            "Codex Bot <noreply@example.com",
            "must use `Name <email>` format",
        ),
        (
            "Codex <Bot> <noreply@example.com>",
            "must use `Name <email>` format",
        ),
    ] {
        let err = CommitterIdentity::parse(value).expect_err("identity should be invalid");
        assert_eq!(err, expected, "unexpected parse result for {value:?}");
    }
}
