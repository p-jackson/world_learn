# 26 — Loupe for tiny entities

Status: ready-for-agent

**What's wrong:** At its regional frame (≈ 21° floor from `CONTEXT_MARGIN_DEG`)
a speck renders at a few points: Anguilla ≈ 3pt, St-Barthélemy ≈ 1.4pt,
Saint-Martin / Sint Maarten ≈ 2pt each — two halves of one island. The yellow
fill can't tell them apart, and the context zoom is what places the island, so
tightening the frame isn't the fix. An arrow/ring/glow only says *where to
look*, not *which speck*; nothing outside the island separates a shared land
border.

## Decision (prototyped)

A circular **loupe**: a magnifier in a fixed corner showing a close zoom around
the target, joined by tangent leader lines to a marker ring on the map. Chosen
over a square inset without lines (B) and an inverted close-zoom-with-context-
inset (C — also exposes how crude NE 50m outlines are at full-screen zoom).

- **When:** the entity's on-screen extent at its regional frame is below
  **8pt** — extent = max(cos-corrected bbox width, bbox height) × viewport
  width ÷ frame span. Pure `Frame`-level function, unit-testable. No
  isolated/crowded split: Malta etc. get the loupe too, which reads fine.
- **Shown on the front**, not reveal-only. It's a locate-and-name card, not a
  trick question — knowing the location and shape is a pass.
- **Placement:** fixed top-right, below the status strip. No per-card corner
  choice.
- **Zoom window:** 3 × the entity extent, floored at 0.6°. Good as is — keeps
  near neighbours (Anguilla / St Martin / St Barths) in view without shrinking
  the target.
- **Loupe diameter:** ≈ 0.42 × screen width.
- **Reveal pin:** for a loupe Card the 📍 drops inside the loupe (on the
  centroid mapped into loupe space), not on the main map.

## Implementation notes (learned from the prototype)

- Draw the loupe content as `<use href>` of the map's centre wrap copy (give
  that `g` an id) inside a nested `<svg>` whose `viewBox` is the zoom window —
  no second path tree. Coordinates are the outer `viewBox`'s post-cos-correction
  user units, so the target centre is the frame centre.
- **Stroke:** the `[&_path]` Tailwind child-variant on the outer `<svg>` does
  not reach `<use>` shadow-tree clones — the loupe shows no boundaries (fatal for
  the split island). Set `stroke` / `stroke-width` on the `<use>` itself, width
  in loupe units (≈ 1px = zoom × units-per-pt ÷ loupe diameter).
- **Clipping:** CSS `clip-path: circle(50%)` on the nested `<svg>` resolves
  against the *outer* viewport and the nested svg doesn't clip its overflow — the
  inset spills across the map. Use an SVG `<clipPath>` in outer coordinates on a
  wrapping `<g>` (a `clipPath` on the nested svg itself resolves in *its*
  `viewBox` space — also wrong).
- `dx` rsx hot-reload emits `r#use` as a literal `<r#use>` tag; restart `dx`
  after editing that markup.
- Dioxus #2274: keep the loupe nodes always present for a highlighted Card and
  toggle visibility via attributes/class, like the pin, rather than
  conditionally inserting them.
- Antimeridian: the prototype ignored it. A tiny entity near ±180° (Tuvalu,
  Wallis & Futuna, Kiribati) needs the zoom window and `<use>` to pick the wrap
  copy the target actually sits in — test one.
- Leader lines: external tangents between the marker circle (radius = zoom/2)
  and the loupe circle. Non-scaling strokes throughout.

## Acceptance

- AIA, MAF, SXM, BLM each identifiable in the loupe on the front; MAF/SXM
  shared border visible.
- Japan-sized entities unchanged (no loupe).
- Unit test for the threshold function; e2e spec seeding a speck and asserting
  the loupe is present (and absent for a large entity).
- Gates in AGENTS.md pass, incl. the web target.

## Comments

Prototype: branch `prototype/loupe` (commit `766670f`) — `src/loupe_prototype.rs`
with variants A/B/C behind `?loupe=`. Throwaway; rewrite properly, don't merge.
