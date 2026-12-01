//! Checks on the repository itself: the release pipeline, the user docs, and traceability from
//! every acceptance criterion and edge case to a test named after it.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn ac_33_publish_builds_attested_archives_for_both_targets() {
    let publish = read(".github/workflows/publish.yml");
    for needle in [
        "aarch64-apple-darwin",
        "x86_64-unknown-linux-gnu",
        "actions/attest",
        "colctl-$TARGET.tar.gz",
        "gh release upload",
    ] {
        assert!(publish.contains(needle), "publish.yml lacks {needle}");
    }
    let release = read(".github/workflows/release.yml");
    assert!(
        release.contains("gh workflow run publish.yml"),
        "release.yml must start publish.yml on a new tag"
    );
}

#[test]
fn ac2_22_docs_cover_codex_and_the_agents_folder() {
    let config = read("docs/reference/config.md");
    for needle in [
        "kind = \"codex\"",
        "kind = \"agents\"",
        "[codex.marketplaces]",
        "[codex.plugins]",
        "openai-curated",
    ] {
        assert!(
            config.contains(needle),
            "reference/config.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/add.md").contains("--codex"));
    assert!(read("docs/reference/rm.md").contains("--codex"));
    assert!(read("docs/reference/status.md").contains("linked-elsewhere"));
    assert!(read("docs/reference/status.md").contains("origin_changed"));
    assert!(read("docs/reference/adopt.md").contains("refresh"));
    assert!(read("docs/reference/init.md").contains("~/.agents"));
    assert!(read("docs/reference/commands.md").contains("COLCTL_TOOL_TIMEOUT_SECS"));
    assert!(read("docs/reference/commands.md").contains("refresh"));
    assert!(read("README.md").contains("Codex"));
}

#[test]
fn ac_34_docs_exist_for_everything_shipped() {
    let pages = [
        "docs/tutorials/first-sync.md",
        "docs/how-to/add-a-claude-profile.md",
        "docs/how-to/adopt-what-you-have.md",
        "docs/how-to/add-a-plugin.md",
        "docs/reference/commands.md",
        "docs/reference/init.md",
        "docs/reference/status.md",
        "docs/reference/sync.md",
        "docs/reference/add.md",
        "docs/reference/rm.md",
        "docs/reference/adopt.md",
        "docs/reference/config.md",
        "docs/reference/exit-codes.md",
        "docs/reference/state.md",
        "docs/explanation/links-not-copies.md",
        "docs/explanation/ownership.md",
        // Cycle 2 (AC2-22)
        "docs/reference/refresh.md",
        "docs/how-to/add-codex.md",
        "docs/how-to/take-over-skills-a-tool-installed.md",
        "docs/explanation/codex-and-the-shared-skills-folder.md",
        // Cycle 3 (AC3-27)
        "docs/reference/update.md",
        "docs/how-to/move-a-plugin-to-its-source.md",
        "docs/how-to/update-plugins.md",
        "docs/explanation/plugins-from-source.md",
        // Cycle 4 (AC4-32)
        "docs/reference/review.md",
        "docs/reference/approve.md",
        "docs/reference/reject.md",
        "docs/how-to/review-an-update.md",
        "docs/explanation/quarantine.md",
        // Cycle 5 (AC5-27)
        "docs/reference/search.md",
        "docs/reference/show.md",
        "docs/reference/developers.md",
        "docs/reference/marketplace.md",
        "docs/reference/connectors.md",
        "docs/how-to/find-and-add-a-plugin.md",
        "docs/explanation/catalogs.md",
        // Cycle 6 (AC6-29)
        "docs/reference/output.md",
        "docs/explanation/how-colctl-talks.md",
        // Cycle 7
        "docs/reference/convert.md",
        "docs/how-to/use-a-claude-only-plugin-in-codex.md",
        "docs/explanation/converting-plugins.md",
    ];
    for page in pages {
        assert!(read(page).starts_with("# "), "{page} needs a title");
    }
    // Every relative link in the README and docs points at a file that exists.
    let mut files = vec![repo().join("README.md")];
    collect_md(&repo().join("docs"), &mut files);
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        for target in links(&text) {
            let resolved = file.parent().unwrap().join(&target);
            assert!(
                resolved.exists(),
                "{} links to missing {target}",
                file.display()
            );
        }
    }
}

fn collect_md(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_md(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

/// Relative Markdown link targets, without anchors.
fn links(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("](") {
        rest = &rest[start + 2..];
        let Some(end) = rest.find(')') else { break };
        let target = rest[..end]
            .split('#')
            .next()
            .unwrap_or_default()
            .to_string();
        if !target.is_empty() && !target.contains("://") && !target.starts_with("mailto:") {
            out.push(target);
        }
        rest = &rest[end..];
    }
    out
}

/// IDs defined in a cycle's acceptance criteria and edge cases: `AC-07`/`EC-14` for cycle 1,
/// `AC2-07`/`EC2-14` for cycle 2, and so on.
fn defined_ids() -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for (dir, ac, ec) in [
        ("claude-profile-sync", "AC", "EC"),
        ("codex-cli-support", "AC2", "EC2"),
        ("plugins-from-source", "AC3", "EC3"),
        ("quarantine", "AC4", "EC4"),
        ("discovery", "AC5", "EC5"),
        ("cli-output-design", "AC6", "EC6"),
        ("convert", "AC7", "EC7"),
        ("tui", "AC8", "EC8"),
        ("reserved-marketplace-names", "ACH1", "ECH1"),
        ("solid", "AC9", "EC9"),
        ("colctl-marketplace-names", "ACH2", "ECH2"),
        ("whole-setup", "AC10", "EC10"),
    ] {
        for (file, prefix, id) in [
            ("acceptance-criteria.md", format!("**{ac}-"), ac),
            ("edge-cases.md", format!("| {ec}-"), ec),
        ] {
            for line in read(&format!("docs/{dir}/{file}")).lines() {
                if let Some(rest) = line.strip_prefix(&prefix) {
                    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                    ids.insert(format!("{id}-{digits}"));
                }
            }
        }
    }
    ids
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// IDs named by test functions (`fn ac_09_ac_10_…`, `fn ec_14_…`) in src/ and tests/.
fn tested_ids() -> BTreeSet<String> {
    let mut files = Vec::new();
    for dir in ["src", "tests"] {
        collect_rs(&repo().join(dir), &mut files);
    }
    let mut ids = BTreeSet::new();
    for file in files {
        for line in fs::read_to_string(file).unwrap().lines() {
            let Some(name) = line.trim().strip_prefix("fn ") else {
                continue;
            };
            let name: String = name
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            let parts: Vec<&str> = name.split('_').collect();
            for pair in parts.windows(2) {
                if [
                    "ac", "ec", "ac2", "ec2", "ac3", "ec3", "ac4", "ec4", "ac5", "ec5", "ac6",
                    "ec6", "ac7", "ec7", "ac8", "ec8", "ach1", "ech1", "ac9", "ec9", "ach2",
                    "ech2", "ac10", "ec10",
                ]
                .contains(&pair[0])
                    && pair[1].len() == 2
                    && pair[1].chars().all(|c| c.is_ascii_digit())
                {
                    ids.insert(format!("{}-{}", pair[0].to_uppercase(), pair[1]));
                }
            }
        }
    }
    ids
}

#[test]
fn ac_35_ac2_23_ac3_28_ac4_33_ac5_28_ac6_30_ac8_31_every_criterion_and_edge_case_has_a_named_test()
{
    let defined = defined_ids();
    for (prefix, count) in [
        ("AC-", 35),
        ("EC-", 31),
        ("AC2-", 28),
        ("EC2-", 28),
        ("AC3-", 30),
        ("EC3-", 19),
        ("AC4-", 33),
        ("EC4-", 23),
        ("AC5-", 28),
        ("EC5-", 24),
        ("AC6-", 36),
        ("EC6-", 23),
        ("AC7-", 17),
        ("EC7-", 20),
        ("AC8-", 40),
        ("EC8-", 29),
        ("ACH1-", 2),
        ("ECH1-", 1),
        ("AC9-", 30),
        ("EC9-", 17),
        ("ACH2-", 3),
        ("ECH2-", 4),
        ("AC10-", 32),
        ("EC10-", 30),
    ] {
        assert_eq!(
            defined.iter().filter(|i| i.starts_with(prefix)).count(),
            count,
            "{prefix}: {defined:?}"
        );
    }
    let tested = tested_ids();
    let untested: Vec<&String> = defined.difference(&tested).collect();
    assert!(untested.is_empty(), "no test named after: {untested:?}");
}

#[test]
fn ac2_21_the_cycle_1_suite_is_still_complete() {
    // Cycle 2 must not drop or skip any of cycle 1's end-to-end tests.
    let cli = read("tests/cli.rs");
    assert_eq!(cli.matches("#[test]").count(), 55);
    assert!(!cli.contains("#[ignore"));
}

#[test]
fn ac3_27_docs_cover_source_plugins() {
    let config = read("docs/reference/config.md");
    for needle in ["[[source]]", "rev =", "replaces", "sources/<name>"] {
        assert!(
            config.contains(needle),
            "reference/config.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/add.md").contains("add source"));
    assert!(read("docs/reference/rm.md").contains("rm source"));
    assert!(read("docs/reference/update.md").contains("--check"));
    assert!(read("docs/reference/adopt.md").contains("source plugin"));
    let status = read("docs/reference/status.md");
    for needle in ["outdated", "unsupported", "from-aggregator", "\"sources\""] {
        assert!(
            status.contains(needle),
            "reference/status.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/state.md").contains("sources"));
    assert!(read("docs/reference/commands.md").contains("colctl update"));
    assert!(read("README.md").contains("source"));
}

#[test]
fn ac3_26_ac4_33_ac5_28_ac6_30_earlier_suites_are_still_complete() {
    for (file, count) in [
        ("tests/cli.rs", 55),
        ("tests/codex.rs", 19),
        ("tests/takeover.rs", 16),
        ("tests/sources.rs", 17),
        ("tests/source_commands.rs", 17),
        ("tests/quarantine.rs", 51),
        ("tests/discovery.rs", 29),
    ] {
        let text = read(file);
        assert_eq!(text.matches("#[test]").count(), count, "{file}");
        assert!(!text.contains("#[ignore"), "{file}");
    }
}

#[test]
fn ac4_32_docs_cover_quarantine() {
    let review = read("docs/reference/review.md");
    for needle in [
        "--json",
        "hook",
        "mcp",
        "allowed-tools",
        "inline-shell",
        "goes back",
        "\"warning\"",
    ] {
        assert!(
            review.contains(needle),
            "reference/review.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/approve.md").contains("--all"));
    assert!(read("docs/reference/reject.md").contains("rejected"));
    assert!(read("docs/reference/update.md").contains("held for review"));
    assert!(read("docs/reference/refresh.md").contains(".state/quarantine"));
    let status = read("docs/reference/status.md");
    for needle in ["pending-review", "unreviewed", "\"quarantine\""] {
        assert!(
            status.contains(needle),
            "reference/status.md lacks {needle}"
        );
    }
    let state = read("docs/reference/state.md");
    assert!(state.contains("## quarantine") && state.contains("## rejected"));
    let commands = read("docs/reference/commands.md");
    for needle in ["colctl review", "colctl approve", "colctl reject"] {
        assert!(
            commands.contains(needle),
            "reference/commands.md lacks {needle}"
        );
    }
    assert!(read("README.md").contains("Quarantine"));
}

#[test]
fn ac5_27_docs_cover_discovery() {
    let search = read("docs/reference/search.md");
    for needle in [
        "--developer",
        "--installed",
        "--limit",
        "\"matched\"",
        "Merging",
    ] {
        assert!(
            search.contains(needle),
            "reference/search.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/add.md").contains("add source <repo-or-id>"));
    assert!(read("docs/reference/marketplace.md").contains("## refresh"));
    assert!(read("docs/reference/connectors.md").contains("plugin list --available --json"));
    let commands = read("docs/reference/commands.md");
    for needle in [
        "colctl search",
        "colctl show",
        "colctl developers",
        "colctl marketplace list",
        "colctl connectors",
    ] {
        assert!(
            commands.contains(needle),
            "reference/commands.md lacks {needle}"
        );
    }
    assert!(read("README.md").contains("Discovery"));
}

#[test]
fn ac6_29_docs_cover_the_output_design() {
    let output = read("docs/reference/output.md");
    for needle in [
        "--color",
        "NO_COLOR",
        "CLICOLOR_FORCE",
        "--no-pager",
        "Needs attention",
        "may change in any release",
        "colctl completions",
    ] {
        assert!(
            output.contains(needle),
            "reference/output.md lacks {needle}"
        );
    }
    assert!(read("docs/reference/status.md").contains("✓ All 5 profiles in sync"));
    assert!(read("docs/reference/review.md").contains("Risk flags come first"));
    assert!(read("docs/reference/sync.md").contains("✓ Synced 5 profiles"));
    assert!(read("docs/reference/commands.md").contains("colctl completions"));
    assert!(read("README.md").contains("Readable output"));
}

#[test]
fn ac8_31_docs_cover_the_tui() {
    let tui = read("docs/reference/tui.md");
    for needle in [
        "stdin and stdout are terminals",
        "TERM",
        "CI",
        "NO_COLOR",
        "COLCTL_REDUCED_MOTION",
        "Ctrl-C",
        "Mouse",
        "60 columns by 20 rows",
        "101",
    ] {
        assert!(tui.contains(needle), "reference/tui.md lacks {needle}");
    }
    // Every key in the keymap is documented.
    for b in colctl::tui::keys::KEYMAP {
        let key = match b.key {
            "esc" => "Esc",
            "tab" => "Tab",
            "⇧tab" => "⇧Tab",
            "pgup" => "PgUp",
            "pgdn" => "PgDn",
            "home" => "Home",
            "end" => "End",
            "1" | "2" | "3" | "4" | "5" | "6" => "1–6",
            k => k,
        };
        assert!(tui.contains(key), "reference/tui.md lacks the key {key}");
    }
    assert!(read("docs/tutorials/a-first-look-around-the-tui.md").contains("colctl"));
    assert!(read("docs/explanation/the-tui-and-the-cli.md").contains("CLI first"));
    assert!(read("docs/reference/search.md").contains("letters appear in that order"));
    assert!(read("docs/reference/commands.md").contains("[tui](tui.md)"));
    assert!(read("README.md").contains("full-screen view"));
}

#[test]
fn ac9_01_ac9_32_the_measure_is_recorded_and_the_docs_cover_what_changed() {
    let review = read("docs/solid/cycle-review.md");
    assert!(review.contains("2 227"), "the git processes counted");
    assert!(review.contains("14.9 s"), "the time before");
    let tui = read("docs/reference/tui.md");
    assert!(tui.contains("as of 3 min ago"));
    assert!(tui.contains("all actions"));
    let r = read("docs/reference/review.md");
    assert!(r.contains("## Saved checks"));
    assert!(r.contains("allowed-tools ("));
    assert!(read("docs/explanation/saved-checks.md").contains("Never stale"));
    assert!(read("README.md").contains("docs/explanation/saved-checks.md"));
}

#[test]
fn ac10_70_ac10_71_ec10_16_the_smoke_test_is_recorded_and_the_docs_cover_the_whole_setup() {
    let review = read("docs/whole-setup/cycle-review.md");
    assert!(
        review.contains("unchanged in all four"),
        "toolport compared"
    );
    assert!(review.contains("0 changes"), "the second sync");
    for page in [
        "docs/reference/hooks.md",
        "docs/how-to/share-an-mcp-server.md",
        "docs/how-to/keep-a-secret-out-of-colctl.md",
        "docs/explanation/hooks-travel-as-a-plugin.md",
    ] {
        assert!(repo().join(page).is_file(), "{page}");
        assert!(read("README.md").contains(page), "README links {page}");
    }
    let add = read("docs/reference/add.md");
    assert!(add.contains("## add mcp") && add.contains("## add command"));
    assert!(read("docs/reference/rm.md").contains("rm mcp"));
    assert!(read("docs/reference/rm.md").contains("rm command"));
    assert!(read("docs/reference/config.md").contains("## MCP servers"));
    assert!(read("docs/reference/sync.md").contains("--replace-mcp"));
    assert!(read("docs/reference/adopt.md").contains("colctl adopt mcp <name>"));
    assert!(read("docs/reference/status.md").contains("`taken`"));
    // EC10-16: a running session picks up a changed server when it starts again.
    assert!(
        read("docs/how-to/share-an-mcp-server.md").contains("Start a new Claude or Codex session")
    );
}
