//! Turning an agent written for Claude Code (`agents/<name>.md`: YAML frontmatter + a Markdown
//! body) into a Codex custom agent (`agents/<name>.toml`). Pure: text in, text out.

use toml_edit::{DocumentMut, value};
use yaml_rust2::{Yaml, YamlLoader};

/// The parts of an agent every harness needs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    pub name: String,
    pub description: String,
    pub body: String,
    /// The model to run on, if the frontmatter names one that isn't a Claude alias (ACH3-01/02).
    pub model: Option<String>,
    /// The frontmatter's effort, as written (ACH3-03).
    pub effort: Option<String>,
}

/// Parses an agent file. `stem` is the file name without `.md`, used when the frontmatter has
/// no `name`. Errors say why the agent can't be converted (AC2-11).
pub fn parse_agent(markdown: &str, stem: &str) -> Result<Agent, String> {
    let text = markdown.replace("\r\n", "\n");
    let mut lines = text.split('\n');
    if lines.next() != Some("---") {
        return Err("no frontmatter: the file must start with a --- line".into());
    }
    let mut yaml = Vec::new();
    let mut closed = false;
    for line in lines.by_ref() {
        if line == "---" {
            closed = true;
            break;
        }
        yaml.push(line);
    }
    if !closed {
        return Err("no frontmatter: no closing --- line".into());
    }
    let docs = YamlLoader::load_from_str(&yaml.join("\n"))
        .map_err(|e| format!("frontmatter isn't valid YAML: {e}"))?;
    let doc = docs.into_iter().next().unwrap_or(Yaml::Null);
    let map = match doc {
        Yaml::Hash(map) => map,
        Yaml::Null => Default::default(),
        _ => return Err("frontmatter must be a mapping of keys to values".into()),
    };
    let text_field = |key: &str| -> Result<Option<String>, String> {
        match map.get(&Yaml::String(key.into())) {
            None | Some(Yaml::Null) => Ok(None),
            Some(Yaml::String(s)) => Ok(Some(s.clone())),
            Some(_) => Err(format!("{key} must be text")),
        }
    };
    let description = text_field("description")?
        .filter(|d| !d.trim().is_empty())
        .ok_or("no description in the frontmatter")?;
    let name = text_field("name")?
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| stem.to_string());
    let model = text_field("model")?
        .map(|m| m.trim().to_string())
        .filter(|m| !m.is_empty() && !is_claude_alias(m));
    // A non-text effort is not an error: it is simply not carried (ECH3-08).
    let effort = match map.get(&Yaml::String("effort".into())) {
        Some(Yaml::String(e)) => Some(e.trim().to_string()).filter(|e| !e.is_empty()),
        _ => None,
    };

    let rest: Vec<&str> = lines.collect();
    let first = rest.iter().position(|l| !l.trim().is_empty());
    let last = rest.iter().rposition(|l| !l.trim().is_empty());
    let body = match (first, last) {
        (Some(a), Some(b)) => rest[a..=b].join("\n"),
        _ => return Err("empty body: there are no instructions after the frontmatter".into()),
    };
    Ok(Agent {
        name,
        description,
        body,
        model,
        effort,
    })
}

/// The Codex `model_reasoning_effort` for a Claude effort level, if Codex has one (ACH3-03).
pub fn codex_effort(effort: Option<&str>) -> Option<&'static str> {
    match effort? {
        "low" => Some("low"),
        "medium" => Some("medium"),
        "high" => Some("high"),
        "xhigh" => Some("xhigh"),
        // The owner's decision (interfaces.md): passed through, for Kilo models that list it.
        "max" => Some("max"),
        _ => None,
    }
}

/// Claude Code's model aliases, which no other harness resolves (ACH3-02).
fn is_claude_alias(model: &str) -> bool {
    ["sonnet", "opus", "haiku", "fable", "inherit"]
        .iter()
        .any(|a| a.eq_ignore_ascii_case(model))
}

/// The Codex TOML for `agent`, with a header pointing at its source (interfaces.md).
pub fn render_codex(agent: &Agent, source_display: &str, stem: &str) -> String {
    let mut doc = DocumentMut::new();
    doc["name"] = value(agent.name.as_str());
    doc["description"] = value(agent.description.as_str());
    if let Some(model) = &agent.model {
        doc["model"] = value(model.as_str());
    }
    if let Some(effort) = codex_effort(agent.effort.as_deref()) {
        doc["model_reasoning_effort"] = value(effort);
    }
    doc["developer_instructions"] = value(agent.body.as_str());
    format!(
        "# Managed by colctl. Edit {source_display}/agents/{stem}.md instead; this file is regenerated.\n{doc}"
    )
}

/// `parse_agent` then `render_codex`, as bytes ready to write.
pub fn codex_agent(markdown: &str, stem: &str, source_display: &str) -> Result<Vec<u8>, String> {
    let agent = parse_agent(markdown, stem)?;
    Ok(render_codex(&agent, source_display, stem).into_bytes())
}

/// A slash command as a skill for `~/.agents` (cycle 10, T5; EC10-18): the command's description
/// (frontmatter `description:`, else its first line, else "Command <name>") and its text, with
/// `$ARGUMENTS` as "the user's request".
pub fn command_skill(markdown: &str, name: &str) -> Vec<u8> {
    let (front, body) = match markdown
        .strip_prefix("---\n")
        .and_then(|r| r.split_once("\n---\n"))
    {
        Some((front, body)) => (Some(front), body),
        None => (None, markdown),
    };
    let from_front = front.and_then(|f| {
        f.lines().find_map(|l| {
            l.strip_prefix("description:")
                .map(|d| d.trim().trim_matches('"').to_string())
        })
    });
    let first_line = body
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_string);
    let description = from_front
        .filter(|d| !d.is_empty())
        .or(first_line)
        .unwrap_or_else(|| format!("Command {name}"))
        .replace('\n', " ");
    let body = body.replace("$ARGUMENTS", "the user's request");
    format!("---\nname: {name}\ndescription: {description}\n---\n{body}").into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    const REVIEWER: &str = "---\nname: reviewer\ndescription: Reviews diffs\nmodel: opus\ntools: Read, Grep\ncolor: blue\n---\n\nYou review diffs.\n\nBe brief.\n\n";

    fn parse_toml(text: &str) -> toml::Table {
        toml::from_str(text).unwrap_or_else(|e| panic!("{e}\n{text}"))
    }

    #[test]
    fn ac2_08_renders_the_generated_toml() {
        let out =
            String::from_utf8(codex_agent(REVIEWER, "reviewer", "~/.colctl").unwrap()).unwrap();
        assert!(
            out.starts_with(
                "# Managed by colctl. Edit ~/.colctl/agents/reviewer.md instead; this file is regenerated.\n"
            ),
            "{out}"
        );
        let t = parse_toml(&out);
        assert_eq!(t["name"].as_str(), Some("reviewer"));
        assert_eq!(t["description"].as_str(), Some("Reviews diffs"));
        assert_eq!(
            t["developer_instructions"].as_str(),
            Some("You review diffs.\n\nBe brief.")
        );
        let keys: Vec<&String> = t.keys().collect();
        assert_eq!(keys.len(), 3, "{keys:?}");
        let order: Vec<usize> = ["name =", "description =", "developer_instructions ="]
            .iter()
            .map(|k| out.find(k).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{out}");
    }

    #[test]
    fn ac2_11_agents_that_cannot_be_converted() {
        for (md, why) in [
            ("No frontmatter at all.\n", "no frontmatter"),
            ("---\nname: x\n---\nbody\n", "no description"),
            ("---\ndescription: \"  \"\n---\nbody\n", "no description"),
            ("---\ndescription: d\n---\n\n   \n", "empty body"),
            (
                "---\ndescription: d\nbody without a closing fence\n",
                "no frontmatter",
            ),
            (
                "---\ndescription: [1, 2]\n---\nbody\n",
                "description must be text",
            ),
            (
                "---\n- just\n- a list\n---\nbody\n",
                "frontmatter must be a mapping",
            ),
        ] {
            let err = parse_agent(md, "x").unwrap_err();
            assert!(err.contains(why), "{md:?}: {err}");
        }
    }

    #[test]
    fn ec2_05_invalid_yaml_reports_the_parse_error() {
        let err = parse_agent("---\ndescription: [unclosed\n---\nbody\n", "x").unwrap_err();
        assert!(err.starts_with("frontmatter isn't valid YAML"), "{err}");
    }

    #[test]
    fn ec2_06_frontmatter_name_wins_over_the_file_name() {
        let a = parse_agent("---\nname: code-reviewer\ndescription: d\n---\nb\n", "rev").unwrap();
        assert_eq!(a.name, "code-reviewer");
        let a = parse_agent("---\ndescription: d\n---\nb\n", "rev").unwrap();
        assert_eq!(a.name, "rev");
        let out = render_codex(&a, "/src", "rev");
        assert!(out.starts_with("# Managed by colctl. Edit /src/agents/rev.md instead;"));
    }

    #[test]
    fn ec2_10_claude_only_keys_are_dropped() {
        let out =
            String::from_utf8(codex_agent(REVIEWER, "reviewer", "~/.colctl").unwrap()).unwrap();
        for key in ["model", "tools", "color", "opus"] {
            assert!(!out.contains(key), "{key} leaked into:\n{out}");
        }
    }

    #[test]
    fn ec2_11_awkward_text_round_trips_exactly() {
        let description = "Says \"hi\", 'bye', back\\slash, ''' and \"\"\" — naïve ✓";
        let body = "Line with \"\"\" inside.\nAnd ''' too.\n\tTabbed \\n not a newline.\nÜnïcödé ✓";
        let md = format!(
            "---\ndescription: '{}'\n---\n{body}\n",
            description.replace('\'', "''")
        );
        let agent = parse_agent(&md, "weird").unwrap();
        assert_eq!(agent.description, description);
        assert_eq!(agent.body, body);
        let t = parse_toml(&render_codex(&agent, "~/.colctl", "weird"));
        assert_eq!(t["description"].as_str(), Some(description));
        assert_eq!(t["developer_instructions"].as_str(), Some(body));
    }

    #[test]
    fn windows_line_endings_and_leading_blank_lines() {
        let a = parse_agent(
            "---\r\ndescription: d\r\n---\r\n\r\n  indented first line\r\nnext\r\n\r\n",
            "x",
        )
        .unwrap();
        assert_eq!(a.description, "d");
        assert_eq!(a.body, "  indented first line\nnext");
    }

    // ACH3 (HIL fix, docs/agent-models-and-agents-tab): the model and effort reach Codex.

    fn agent_with(front: &str) -> String {
        format!("---\nname: worker\ndescription: Does work\n{front}---\nDo the work.\n")
    }

    fn rendered(front: &str) -> String {
        String::from_utf8(codex_agent(&agent_with(front), "worker", "~/.colctl").unwrap()).unwrap()
    }

    #[test]
    fn ach3_01_a_model_id_is_carried_in_order() {
        let out = rendered("model: minimax/minimax-m3.1-flash\n");
        let t = parse_toml(&out);
        assert_eq!(t["model"].as_str(), Some("minimax/minimax-m3.1-flash"));
        let order: Vec<usize> = [
            "name =",
            "description =",
            "model =",
            "developer_instructions =",
        ]
        .iter()
        .map(|k| out.find(k).unwrap_or_else(|| panic!("{k} missing:\n{out}")))
        .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{out}");
    }

    #[test]
    fn ach3_02_ech3_04_claude_aliases_are_not_carried() {
        for alias in [
            "sonnet", "opus", "haiku", "fable", "inherit", "Sonnet", "OPUS", " haiku ",
        ] {
            let t = parse_toml(&rendered(&format!("model: \"{alias}\"\n")));
            assert!(!t.contains_key("model"), "{alias:?} was carried");
        }
    }

    #[test]
    fn ach3_03_effort_is_carried_and_max_passes_through() {
        for level in ["low", "medium", "high", "xhigh", "max"] {
            let out = rendered(&format!("model: deepseek/x\neffort: {level}\n"));
            let t = parse_toml(&out);
            assert_eq!(t["model_reasoning_effort"].as_str(), Some(level), "{out}");
            assert!(
                out.find("model =").unwrap() < out.find("model_reasoning_effort =").unwrap()
                    && out.find("model_reasoning_effort =").unwrap()
                        < out.find("developer_instructions =").unwrap(),
                "{out}"
            );
        }
        let t = parse_toml(&rendered("effort: high\n"));
        assert_eq!(t["model_reasoning_effort"].as_str(), Some("high"));
        assert!(!t.contains_key("model"));
    }

    #[test]
    fn ach3_04_an_agent_without_model_or_effort_renders_as_before() {
        let out = rendered("");
        assert_eq!(
            out,
            "# Managed by colctl. Edit ~/.colctl/agents/worker.md instead; this file is regenerated.\n\
             name = \"worker\"\n\
             description = \"Does work\"\n\
             developer_instructions = \"Do the work.\"\n"
        );
        assert_eq!(
            String::from_utf8(codex_agent(REVIEWER, "reviewer", "~/.colctl").unwrap()).unwrap(),
            String::from_utf8(
                codex_agent(
                    &REVIEWER.replace("model: opus\n", ""),
                    "reviewer",
                    "~/.colctl"
                )
                .unwrap()
            )
            .unwrap()
        );
    }

    #[test]
    fn ech3_01_a_model_that_is_not_text_is_an_error() {
        for front in ["model: [a, b]\n", "model: {a: 1}\n"] {
            let err = parse_agent(&agent_with(front), "worker").unwrap_err();
            assert!(err.contains("model must be text"), "{front:?}: {err}");
        }
    }

    #[test]
    fn ech3_02_ech3_03_empty_models_are_dropped_and_others_trimmed() {
        for front in ["model: \"\"\n", "model: \"   \"\n", "model:\n"] {
            assert!(
                !parse_toml(&rendered(front)).contains_key("model"),
                "{front:?}"
            );
        }
        let t = parse_toml(&rendered("model: \"  qwen/qwen4-max  \"\n"));
        assert_eq!(t["model"].as_str(), Some("qwen/qwen4-max"));
    }

    #[test]
    fn ech3_05_ech3_06_alias_like_and_suffixed_ids_are_carried_as_is() {
        for id in [
            "anthropic/claude-sonnet-5.5",
            "claude-sonnet-5-5",
            "deepseek/deepseek-v4.1-flash-1017[1m]",
            "sonnet-ish",
        ] {
            let t = parse_toml(&rendered(&format!("model: \"{id}\"\n")));
            assert_eq!(t["model"].as_str(), Some(id));
        }
    }

    #[test]
    fn ech3_07_ech3_08_unknown_or_non_text_effort_is_left_out() {
        for front in [
            "effort: turbo\n",
            "effort: 3\n",
            "effort: [high]\n",
            "effort: \"\"\n",
        ] {
            let out = rendered(front);
            assert!(
                !parse_toml(&out).contains_key("model_reasoning_effort"),
                "{front:?}\n{out}"
            );
        }
        let a = parse_agent(&agent_with("effort: turbo\n"), "worker").unwrap();
        assert_eq!(a.effort.as_deref(), Some("turbo"));
        assert_eq!(codex_effort(a.effort.as_deref()), None);
    }

    #[test]
    fn ech3_09_awkward_model_ids_stay_valid_toml() {
        let id = "we\"ird\\id 'x'";
        let front = format!("model: '{}'\n", id.replace('\'', "''"));
        let t = parse_toml(&rendered(&front));
        assert_eq!(t["model"].as_str(), Some(id));
    }

    #[test]
    fn ach3_07_parse_exposes_model_and_effort() {
        let a = parse_agent(&agent_with("model: opus\neffort: max\n"), "worker").unwrap();
        assert_eq!(a.model, None, "an alias means the session's model");
        assert_eq!(a.effort.as_deref(), Some("max"));
        let a = parse_agent(&agent_with("model: minimax/m\n"), "worker").unwrap();
        assert_eq!(a.model.as_deref(), Some("minimax/m"));
        assert_eq!(a.effort, None);
    }
}
