# Acceptance criteria: agent models and agents tab (HIL fix)

_HIL cycle after cycle 10 · Refine · 2026-12-01. IDs are `ACH3-NN` / `ECH3-NN` (H3: the third HIL fix cycle)._

Raised by the owner on 2026-12-01. Two problems:
1. A Codex agent that colctl writes from `agents/<name>.md` loses the agent's model. The `test-writer` agent is
   `model: minimax/minimax-m3.1-flash` in Claude, but in kilo-codex it ran on the session's default model.
2. The TUI has no place that shows which agents there are, which model each one runs on, and which profiles have it.

## Part 1: a Codex agent keeps its model

**ACH3-01 A model id is carried**
```gherkin
Given agents/<name>.md whose frontmatter has model: <id>, where <id> is not a Claude alias
When colctl writes the Codex agent agents/<name>.toml
Then the TOML has model = "<id>", after description and before developer_instructions
```

**ACH3-02 A Claude alias is not carried**
```gherkin
Given frontmatter model: sonnet, opus, haiku, fable or inherit (any case)
When colctl writes the Codex agent
Then the TOML has no model key, so Codex uses the session's model
```

**ACH3-03 Effort is carried**
```gherkin
Given frontmatter effort: <level>
When colctl writes the Codex agent
Then the TOML has model_reasoning_effort = <the Codex level for it> (interfaces.md, effort table)
```

**ACH3-04 An agent with neither writes what it wrote before**
```gherkin
Given frontmatter with no model and no effort
When colctl writes the Codex agent
Then the TOML is byte-identical to what 2.7.1 wrote
```

**ACH3-05 Existing Codex agents are rewritten on the next sync**
```gherkin
Given a Codex profile holding agents/<name>.toml that 2.7.1 wrote without the model
When colctl syncs
Then the file is rewritten with the model, and a second sync changes nothing
```

## Part 2: an Agents tab in the TUI

**ACH3-06 The tab exists**
```gherkin
Given the TUI is open
Then the tab bar has an Agents tab between Items and Review, reachable by its number key, by Tab/arrows and from the
  command palette, like the other tabs
```

**ACH3-07 One row per agent in ~/.colctl**
```gherkin
Given ~/.colctl/agents holds <n> agents
When the Agents tab is shown
Then it lists <n> rows, sorted by name, each with the agent's name, its model (or "session model" when the
  frontmatter has none or names a Claude alias) and its effort (or nothing)
```

**ACH3-08 Where each agent is**
```gherkin
Given registered profiles that take agents (Claude and Codex kinds)
When the Agents tab is shown
Then each row has one cell per such profile, in config order, saying:
  "✓" when the profile has it in sync,
  "excluded" when that profile's exclude lists it,
  or the item's state word (missing, changed, …) in the attention tone otherwise
And profiles of kind agents (~/.agents) are not shown as columns, since they take no agents
```

**ACH3-09 Details of one agent**
```gherkin
Given a row is selected
When the person presses Enter
Then a detail pane shows the agent's description, model, effort, its source path, and per profile its address
  (agents/<name>.md or agents/<name>.toml) and state
```

**ACH3-10 It fits a narrow terminal**
```gherkin
Given a terminal 80 columns wide with 4 profile columns
Then no cell is cut mid-word: profile headers shorten to their first letters plus a legend line, as other tabs do
```

**ACH3-11 Empty state**
```gherkin
Given ~/.colctl/agents is empty or missing
Then the tab says there are no agents, and how to add one (colctl add agent <file>)
```

**ACH3-12 Docs**
```gherkin
Then docs/reference (the TUI page and the agents/convert reference) describe the Agents tab and the model and effort
  mapping, with the alias rule
```
