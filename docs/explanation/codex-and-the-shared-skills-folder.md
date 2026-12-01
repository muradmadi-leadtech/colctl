# Codex and the shared skills folder

Codex reads the same three things as Claude Code (instructions, skills and agents), but not from the same places or
in the same formats. colctl follows the file layout each tool already uses.

## Why `~/.agents` is a harness of its own

Codex looks for user skills in `$HOME/.agents/skills`, not in its profile folder. Every Codex profile (`~/.codex`,
kilo's `profiles/codex`, any other `CODEX_HOME`) sees the same skills, and other tools that follow the Agent Skills
convention read that folder too. So it's registered once, as kind `agents`, rather than once per Codex profile.

Other tools put things there as well, such as their own skills and lock files. colctl only ever adds symlinks under
`skills/`, and reports everything else as foreign or `linked-elsewhere` without touching it.

## Why Codex instructions are a link but Claude's are an import

Codex reads `AGENTS.md`, the same name as the source file, so its profile's `AGENTS.md` can simply be a symlink to
`~/.colctl/AGENTS.md`. Claude Code reads `CLAUDE.md`, so it gets a two-line file that imports `AGENTS.md`.

## Why Codex agents are generated, not linked

A Claude agent is Markdown with YAML frontmatter; a Codex agent is TOML with `name`, `description` and
`developer_instructions`. The same `~/.colctl/agents/reviewer.md` is linked into Claude profiles as it is, and
**converted** into `agents/reviewer.toml` for each Codex profile:

- `name` comes from the frontmatter (or the file name), `description` from the frontmatter, and
  `developer_instructions` is the Markdown body.
- `model` is carried as Codex's `model` when it names a model id, such as `minimax/minimax-m3.1-flash` through a
  Kilo profile. A Claude alias (`sonnet`, `opus`, `haiku`, `fable`, `inherit`, in any case) means nothing to Codex, so
  it is dropped and the agent uses the session's model. colctl doesn't check the id: an id the profile's provider
  doesn't serve fails when the agent starts, which is why agents on gateway models are usually excluded from the
  plain profiles.
- `effort` is carried as `model_reasoning_effort` when it is `low`, `medium`, `high`, `xhigh` or `max` (`max` is
  passed through for gateway models that list it). Any other value is left out.
- Claude-only keys such as `tools` and `color` are dropped.
- Each generated file starts with a comment pointing at its source, and colctl records its hash. If you edit the TOML
  by hand, it becomes `edited` and colctl stops rewriting it. If the `.md` changes, sync rewrites the TOML.

Conversion is one way: a hand-made Codex TOML can't become a `.md` reliably, so `adopt` refuses it.

## Why the plugin lists are separate

Claude and Codex plugins come from different marketplaces with different ids, even when they share a name
(superpowers is `superpowers@anthropic-plugin-directory` for Claude, `superpowers@superpowers-dev` for Codex). Each list
is installed with its own tool's CLI, in the profiles of that kind only.
