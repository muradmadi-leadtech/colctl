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

<!-- FORGE_PHASE:Generate:Active -->
## Phase 2: Generate

**Purpose**: Implement the change following TDD.

### Process
- [ ] RED: Write failing tests
- [ ] GREEN: Minimal code to pass
- [ ] REFACTOR: Improve while green
- [ ] Code review: Linter and type checks pass
- [ ] Code review: TDD compliance verified
- [ ] Code review: Acceptance criteria alignment checked

### Implementation Notes

<!-- Document implementation progress here -->

---

<!-- FORGE_PHASE:Evaluate:Pending -->
## Phase 3: Evaluate

**Purpose**: Verify output matches intent.

### Checklist
- [ ] Criteria verified line-by-line
- [ ] Edge cases tested
- [ ] Code review: Full test suite passes with coverage threshold met
- [ ] Code review: Security review completed
- [ ] Code review: Integration and interface contracts verified
- [ ] Cycle review summary emitted (docs/<cycle>/cycle-review.md + HTML sibling)
- [ ] Disposition decision made

### Disposition

<!-- Accept / Accept with issues / Revise / Reject -->

---

## Learnings

<!-- Capture learnings during and after the cycle -->
