# Cycle: agent models and agents tab

**Created**: 2026-12-01T13:13:11.817208+00:00
**Priority**: medium
**Status**: Active
**Mode**: HIL (Human-in-the-Loop)

## Overview

Codex agents keep the agent's model and effort; a TUI Agents tab shows every agent, its model and the profiles that have it. Raised by the owner 2026-12-01.

---

<!-- FORGE_PHASE:Refine:Complete -->
## Phase 1: Refine

**Purpose**: Define exactly what "done" looks like for this change.

### Required Outputs
- [x] Acceptance criteria in Given-When-Then format
- [x] Interface changes documented (if any)
- [x] Edge cases enumerated
- [x] Constraints vs criteria documented

**CRITICAL**: No code in this phase - specifications only.

### Specifications

Specs: `docs/agent-models-and-agents-tab/` (acceptance-criteria.md ACH3-01..12, interfaces.md, edge-cases.md ECH3-01..15). Confirmed by the owner 2026-12-01; decision: `effort: max` passes through to Codex as `max`.

---

<!-- FORGE_PHASE:Generate:Complete -->
## Phase 2: Generate

**Purpose**: Implement the change following TDD.

### Process
- [x] RED: Write failing tests
- [x] GREEN: Minimal code to pass
- [x] REFACTOR: Improve while green
- [x] Code review: Linter and type checks pass
- [x] Code review: TDD compliance verified
- [x] Code review: Acceptance criteria alignment checked

### Implementation Notes

- #155 `fix(convert)`: RED then GREEN; model + effort carried to Codex (ACH3-01..05). Released as 2.7.2 once its release PR merges.
- #157 `feat(tui)`: Agents tab (ACH3-06..12). Tab keys shift: Agents 4, Review 5, Discover 6.
- Spec adjustments during Generate: ECH3-07 (no per-agent sync notes; the detail pane says it instead), ECH3-14 (min window 60), ECH3-15 (agents carried in the snapshot).

---

<!-- FORGE_PHASE:Evaluate:Active -->
## Phase 3: Evaluate

**Purpose**: Verify output matches intent.

### Checklist
- [x] Criteria verified line-by-line
- [x] Edge cases tested
- [x] Code review: Full test suite passes with coverage threshold met
- [x] Code review: Security review completed
- [x] Code review: Integration and interface contracts verified
- [x] Cycle review summary emitted (docs/<cycle>/cycle-review.md + HTML sibling)
- [x] Disposition decision made

### Disposition

**Accept** (owner, 2026-12-01). Released as v2.8.0; the owner's sync rewrote kilo-codex's `test-writer.toml` with `model = "minimax/minimax-m3.1-flash"`.

---

## Learnings

<!-- Capture learnings during and after the cycle -->
