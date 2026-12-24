use std::{fs, path::Path, process::Command};

use tmpl::{State, state::applied_paths};

fn render(template: &Path, destination: &Path, account: &str) -> State {
    let output = Command::new(env!("CARGO_BIN_EXE_tmpl"))
        .arg("--template-root")
        .arg(template)
        .arg("--dest")
        .arg(destination)
        .args([
            "apply",
            "--project-name",
            "smoke-test",
            "--project-owner",
            account,
            "--project-description",
            "Template verification",
        ])
        .output()
        .expect("run actual template CLI");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    State::load(&destination.join(".template/state.toml")).expect("rendered state")
}

fn check_placeholders(directory: &Path) {
    for entry in fs::read_dir(directory).expect("rendered directory") {
        let entry = entry.expect("rendered entry");
        if entry.file_name() == ".template" {
            continue;
        }
        let kind = entry.file_type().expect("rendered file kind");
        assert!(
            !kind.is_symlink(),
            "rendered content must not escape the fixture"
        );
        if kind.is_dir() {
            check_placeholders(&entry.path());
        } else {
            let bytes = fs::read(entry.path()).expect("rendered bytes");
            for position in bytes
                .windows(2)
                .enumerate()
                .filter_map(|(index, pair)| (pair == b"__").then_some(index))
            {
                let remainder = &bytes[position + 2..];
                if let Some(end) = remainder.windows(2).position(|pair| pair == b"__") {
                    let name = &remainder[..end];
                    assert!(
                        name.is_empty()
                            || !name
                                .iter()
                                .all(|byte| byte.is_ascii_uppercase() || *byte == b'_'),
                        "unresolved template placeholder in {}",
                        entry.path().display()
                    );
                }
            }
        }
    }
}

#[test]
fn bundled_cli_render_is_nonempty_reproducible_and_resolves_all_placeholders() {
    let template = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("template directory");
    let first = tempfile::tempdir().expect("first destination");
    let second = tempfile::tempdir().expect("second destination");
    let first_state = render(template, first.path(), "34dipity");
    let second_state = render(template, second.path(), "34dipity");
    assert!(
        !first_state.applied.is_empty(),
        "the full render must cover bundled layers"
    );
    assert!(
        !applied_paths(&first_state).is_empty(),
        "the full render must produce files"
    );
    assert_eq!(
        first_state.merkle_root, second_state.merkle_root,
        "CLI renders must have identical content identities"
    );
    check_placeholders(first.path());
    check_placeholders(second.path());
}

#[test]
fn the_example_of_a_source_template_names_the_repository_of_the_engine() {
    let output = Command::new(env!("CARGO_BIN_EXE_tmpl"))
        .args(["new", "--help"])
        .output()
        .expect("print the help of the command");
    let help = String::from_utf8(output.stdout).expect("readable help");
    let repository = env!("CARGO_PKG_REPOSITORY").replace("https://github.com/", "gh:");
    assert!(help.contains(&repository));
}

#[test]
fn contact_routes_follow_the_project_account() {
    let template = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("template directory");
    let documents = |account: &str| {
        let dest = tempfile::tempdir().expect("destination");
        render(template, dest.path(), account);
        ["README.md", "SECURITY.md"]
            .map(|file| fs::read_to_string(dest.path().join(file)).expect("rendered document"))
    };
    let [readme, policy] = documents("34dipity");
    assert!(readme.contains("## Contact"));
    let paragraph = |document: &str, heading: &str| {
        document
            .split_once(heading)
            .expect("section heading")
            .1
            .trim_start()
            .split_once("\n\n")
            .expect("section paragraph")
            .0
            .to_owned()
    };
    insta::assert_snapshot!(paragraph(&readme, "## Contact"), @r"
    Report bugs and request features in [GitHub Issues](https://github.com/34dipity/smoke-test/issues).
    For private inquiries or questions about multiple projects, email [hi@yasunobu.dev](mailto:hi@yasunobu.dev).
    Follow the [security policy](SECURITY.md) to report a vulnerability.
    ");
    insta::assert_snapshot!(paragraph(&policy, "## Reporting a vulnerability"), @r"
    If available, use [GitHub's private reporting form](https://github.com/34dipity/smoke-test/security/advisories/new).
    You can also email [security@yasunobu.dev](mailto:security@yasunobu.dev).
    Keep vulnerability details out of public issues.
    ");
    let [readme, policy] = documents("another-account");
    assert!(!readme.contains("yasunobu.dev"));
    assert!(!policy.contains("yasunobu.dev"));
    assert!(policy.contains("private vulnerability reporting"));
}
