# Interfaces: agent models and agents tab (HIL fix)

## Frontmatter read from `agents/<name>.md`

| Key | Today | After |
|---|---|---|
| `name`, `description` | Read | Unchanged |
| `model` | Ignored | Read; optional text |
| `effort` | Ignored | Read; optional text |

Claude aliases, matched case-insensitively against the whole value: `sonnet`, `opus`, `haiku`, `fable`, `inherit`.

## Codex agent TOML (`agents/<name>.toml`)

Key order: `name`, `description`, `model`?, `model_reasoning_effort`?, `developer_instructions`. The header comment is
unchanged.

Effort table (Claude level → Codex `model_reasoning_effort`):

| Claude | Codex |
|---|---|
| `low` | `low` |
| `medium` | `medium` |
| `high` | `high` |
| `xhigh` | `xhigh` |
| `max` | `max` (owner's decision, 2026-12-01: passed through; Kilo models that list `max` take it, and agents with Kilo models live only in kilo profiles) |

## `convert::Agent`

Gains `model: Option<String>` (trimmed, `None` for empty or alias) and `effort: Option<String>`.

## TUI

- `Tab::Agents`, between `Items` and `Review` in `Tab::ALL`; its number key shifts Review and Discover by one.
- The rows come from the status snapshot's items of kind `agent` per profile, joined with the parsed files in
  `~/.colctl/agents`, and with each harness's `exclude` list for the `excluded` cells.
- No new actions in this cycle: Enter opens the detail pane, Esc closes it. Remove/convert stay in Items.
