//! HIL fix cycle `20261201-agent-models-and-agents-tab`: a Codex agent keeps the agent's model
//! and effort. Named after ACH3-NN / ECH3-NN in docs/agent-models-and-agents-tab/.

mod support;

use std::fs;
use support::{Env, KILO_CODEX};

fn machine() -> Env {
    let env = Env::new();
    env.native();
    env.codex();
    env.kilo_codex();
    env.agents_dir();
    env.ok(&["init"]);
    env.set_harnesses(&[
        ("claude", "claude", "~/.claude"),
        ("codex", "codex", "~/.codex"),
        ("kilo-codex", "codex", &format!("~/{KILO_CODEX}")),
        ("agents", "agents", "~/.agents"),
    ]);
    env
}

fn parse(path: &std::path::Path) -> toml::Table {
    toml::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

/// ACH3-05 (docs/agent-models-and-agents-tab): a Codex agent written without the model is
/// rewritten with it on the next sync, once.
#[test]
fn ach3_05_codex_agents_are_rewritten_with_their_model() {
    let env = machine();
    let md = env.source.join("agents/worker.md");
    fs::write(&md, "---\nname: worker\ndescription: Works\n---\nWork.\n").unwrap();
    env.ok(&["sync"]);
    let toml = env.home.join(KILO_CODEX).join("agents/worker.toml");
    assert!(!parse(&toml).contains_key("model"));
    fs::write(
        &md,
        "---\nname: worker\ndescription: Works\nmodel: minimax/minimax-m3.1-flash\neffort: max\n---\nWork.\n",
    )
    .unwrap();
    env.ok(&["sync"]);
    for profile in [env.home.join(".codex"), env.home.join(KILO_CODEX)] {
        let t = parse(&profile.join("agents/worker.toml"));
        assert_eq!(t["model"].as_str(), Some("minimax/minimax-m3.1-flash"));
        assert_eq!(t["model_reasoning_effort"].as_str(), Some("max"));
    }
    let before = fs::read(&toml).unwrap();
    env.ok(&["sync"]);
    assert_eq!(fs::read(&toml).unwrap(), before);
    assert_eq!(
        env.item_state("kilo-codex", "agent", "worker").as_deref(),
        Some("ok")
    );
}
