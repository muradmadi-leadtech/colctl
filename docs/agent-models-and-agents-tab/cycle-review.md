# Cycle review: agent models and agents tab (HIL fix)

_HIL cycle after cycle 10 · Evaluate · 2026-12-01_

| | |
|---|---|
| **Cycle** | `20261201-agent-models-and-agents-tab` (FORGE, HIL: Refine → Generate → Evaluate) |
| **Asked for** | The owner, 2026-12-01: `test-writer` (`model: minimax/minimax-m3.1-flash`) ran on the session's default model in kilo-codex; and the TUI had no place to see which agents there are and in which profiles |
| **Scope delivered** | ACH3-01 – 12, ECH3-01 – 15, each with a named test (ECH3-10 and ECH3-12 are rendering rules covered by the 80×24 snapshot and the TUI tests) |
| **Released** | Pending: release-please PR #156 (it will carry both changes as the next minor, 2.8.0) waits for the owner to approve its held workflow runs |
| **PRs** | #155 `fix(convert)` (RED, then GREEN), #157 `feat(tui)` (RED, then GREEN), #156 release |
| **Disposition** | _Awaiting the owner_ |

## What changed

- **A Codex agent keeps its model and effort** (ACH3-01 – 05). `model: <id>` becomes `model = "<id>"`, and
  `effort` becomes `model_reasoning_effort` (`low`, `medium`, `high`, `xhigh`, and `max` passed through, as the owner
  decided). A Claude alias (`sonnet`, `opus`, `haiku`, `fable`, `inherit`, any case) is dropped, because Codex can't
  resolve it. An agent with neither key renders byte for byte as before. Existing TOML is rewritten on the next sync,
  once: status shows it as `broken` until then.
- **An Agents tab** (ACH3-06 – 11), between Items and Review. Key `4`; **Review moves to `5` and Discover to `6`**.
  One row per agent in `~/.colctl/agents` with its model (`session model` for none or an alias, `?` when the file
  can't be read) and effort; one numbered column per Claude/Codex profile: `✓`, `excluded`, the state word, or `—`
  for a missing profile folder. ⏎ opens the agent: description, model, effort (`not carried to Codex` for an effort
  Codex can't take), source, and per profile its state and address. `/` filters.
- **The status snapshot carries the agents** (`Snapshot.agents`, `serde(default)`), so the saved status the TUI
  opens on has them too. `status --json` is unchanged.

## Changed from the Refine spec during Generate

| Item | Spec said | Shipped | Why |
|---|---|---|---|
| ECH3-07 | sync prints a note for an effort Codex can't take | the Agents detail pane says `not carried to Codex` | sync has no channel for per-agent notes; adding one was out of scope |
| ECH3-14 | `+N more` when columns don't fit | the same, with room reserved for it; tested at 60 columns | the TUI's minimum window is 60×20 |
| ECH3-15 | model and effort read from the files when the tab is drawn | carried in the snapshot | keeps the tab a pure view of `core`, as every other tab is |

## Tests changed

- 33 key presses in `tests/tui.rs` moved with the tab keys (`4` → `5` for Review, `5` → `6` for Discover), and
  `ac8_09` now walks six tabs. Eleven snapshots changed only in the tab bar line.
- `tests/docs.rs` checks the reference for `1–6`.
- The new Codex end-to-end test is in its own file, `tests/agent_models.rs`, because `tests/codex.rs`'s count of
  tests is pinned by AC3-26.

## Smoke test (read-only, the owner's real profiles, release build)

`colctl status --json` with the new build: kilo-claude has `implementer`, `implementer-fast` and `test-writer` `ok`;
kilo-codex has `test-writer` **`broken`**, meaning its TOML predates the model fix and the next sync rewrites it.
Nothing was written to the real profiles.

## Security

No new inputs beyond the agent frontmatter colctl already parses. Model ids and efforts are written through
`toml_edit` (escaped, ECH3-09) and shown through `escape` in the TUI. No new commands run.

## Reviewer checklist

1. Install the release: `mise use -g github:muradmadi-leadtech/colctl@<version>`.
2. `colctl sync`, then check
   `~/Library/Application Support/kilo-proxy-headless/profiles/codex/agents/test-writer.toml` has
   `model = "minimax/minimax-m3.1-flash"`.
3. `colctl`, press `4`: three agents; `test-writer` shows `excluded` for claude and codex, `✓` for kilo-claude and
   kilo-codex; `implementer` and `implementer-fast` show `excluded` for kilo-codex too.
4. ⏎ on `test-writer`: its description, `model   minimax/minimax-m3.1-flash`, the source path, and each profile.
5. `5` opens Review and `6` Discover.
