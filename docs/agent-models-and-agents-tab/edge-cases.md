# Edge cases: agent models and agents tab (HIL fix)

_IDs are `ECH3-NN`._

| ID | Category | Case | Expected |
|---|---|---|---|
| ECH3-01 | Invalid | `model:` is not text (a number, a list) | The agent isn't converted; the error says `model must be text`, as for `description` today |
| ECH3-02 | Empty | `model: ""` or only spaces | Treated as no model: no `model` key |
| ECH3-03 | Boundary | `model:` with surrounding spaces | Trimmed before writing |
| ECH3-04 | Alias | `model: Sonnet`, `model: OPUS` | An alias, case-insensitive: no `model` key |
| ECH3-05 | Alias-like | `model: anthropic/claude-sonnet-5.5`, `model: claude-sonnet-5-5` | Not an alias (only the bare words count): carried as is |
| ECH3-06 | Kilo suffix | `model: deepseek/deepseek-v4.1-flash-1017[1m]` | Carried as is; colctl does not interpret model ids |
| ECH3-07 | Invalid | `effort:` a word not in the effort table | The agent is still converted, without `model_reasoning_effort`; the Agents tab's detail pane shows the effort with "not carried to Codex" (Generate: sync has no channel for per-agent notes) |
| ECH3-08 | Invalid | `effort:` not text | As ECH3-07 |
| ECH3-09 | Escaping | A model id with quotes or backslashes | Written as a valid TOML string (toml_edit escapes it) |
| ECH3-10 | Excluded everywhere | An agent every Codex/Claude profile excludes | Still listed, every cell `excluded` |
| ECH3-11 | Unusable profile | A profile whose folder is missing | Its column shows `—` and the header carries the profile's problem mark |
| ECH3-12 | Unmanaged | An agent in a profile that isn't in ~/.colctl/agents | Not a row here (Items and `adopt` cover it) |
| ECH3-13 | Unparsable source | `agents/<name>.md` without frontmatter | Row shown with model `?` and the parse error in the detail pane; cells from status as usual |
| ECH3-14 | Many profiles | More profile columns than fit | Columns past the width are dropped from the right with a `+N more` header (room for it is reserved); the detail pane lists all. The TUI's minimum window is 60×20 |
| ECH3-15 | Saved status | TUI opens on its saved status (AC9-11) | The tab renders from the saved snapshot, which carries each agent's model, effort and exclusions (`Snapshot.agents`, `serde(default)`); Generate moved the file read into status so the tab stays a pure view |

## Constraints (not criteria)

- No change to `name`/`description`/body parsing, the header comment, or where agent files are written.
- Codex TOML is written with `toml_edit`, as today; colctl never validates a model id against a catalogue.
- The tab reads only the status snapshot and the agent files: no new tool calls, so it stays as fast as Items.
