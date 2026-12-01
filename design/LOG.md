# Design change log

## 2026-12-01: Drift, the house style

The human, 2026-12-01: one house style, named Drift, for watane and every mod: slick lines, soft corners (12 px cards, 8 px controls), aurora ground with glass cards, a lit top edge and a 15% coloured glow, Geist for text and Space Mono for numbers and labels, cool neutrals and a peach-lilac-mint gradient, applied consistently across the app and its mods.

- TECHNICAL 6 gains "Look: Drift": the kit's tokens take Drift's values (names kept), Inter and Space Grotesk give way to Geist and Space Mono, the agent voice and split colours derive from Drift and pass AA in both themes; the consent look stays the watane app's alone.
- Source: watane PR #322 (mod template `ui/drift.css`, spec F-LOOK-1 to F-LOOK-4). No vision or functional statement changed.

## 2026-12-01: F-SAF-1 declaration and participant approval

Deputy decision D001, supplied for S236: "C1 gains one declaration call bound to caller.identity() (never an identity argument) naming the kinds the capability reads and the kinds it writes; a declaration proposes and grants nothing."

- F-SAF-1 clarified (decided, deputy answer): declarations propose; the participant approves per exact caller identity, space and operation, and can withdraw.
- TECHNICAL 3 and 7 fixed the canonical full-identity kind ID, authenticated origin and provenance, checked indirect reads, immediate-caller scope, and metadata-free changed event.
- The security check was requested explicitly in the S236 deputy answer; no vision statement changed.
- spec-adopt has not run; existing spec-lint findings remain warnings.
