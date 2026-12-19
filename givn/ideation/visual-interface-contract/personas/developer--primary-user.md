# Persona: Primary user (developer / maintainer) — topic record

Reuse: developer--primary-user, base 2026-12-17; this file adds record entries only

## Topic stances

- 2026-12-17 — visual-interface-contract: wants the permanent documents under
  `docs/` and `givn/specs/` to stay conflict-free and as redundant-free as
  possible; new visual artifacts must not become parallel copies of the
  design system or the specs.
- 2026-12-17 — visual-interface-contract: existing projects must keep working
  on upgrade; migration to interface declarations and visual references is a
  deliberate, reviewable change, never a forced rewrite or a silently disabled
  gate.
- 2026-12-17 — visual-interface-contract: owns the interface of a Givn-built
  web or terminal application, judges visual hierarchy, layout proportions,
  overlays, focus flow, keymaps, motion, and whether a change or rebuild
  preserved the interface; approves or rejects visual references.
- 2026-12-17 — visual-interface-contract: concrete failures were `passuff`
  losing its Ratatui frame and `cobooks2` shifting its text-focused layout;
  wants previous and new references side by side in the review and decides
  human approval at the project's configuration boundary.
- 2026-12-17 — visual-interface-contract: uses the built application too; a
  clean interface means the task stays central and chrome stays out of the
  way, without unexpected layout shifts, missing menus or popups, or changed
  interaction.
