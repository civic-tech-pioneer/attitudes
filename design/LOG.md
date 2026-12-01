# Design change log

## 2026-12-01: F-SAF-1 declaration and participant approval

Deputy decision D001, supplied for S236: "C1 gains one declaration call bound to caller.identity() (never an identity argument) naming the kinds the capability reads and the kinds it writes; a declaration proposes and grants nothing."

- F-SAF-1 clarified (decided, deputy answer): declarations propose; the participant approves per exact caller identity, space and operation, and can withdraw.
- TECHNICAL 3 and 7 fixed the canonical full-identity kind ID, authenticated origin and provenance, checked indirect reads, immediate-caller scope, and metadata-free changed event.
- The security check was requested explicitly in the S236 deputy answer; no vision statement changed.
- spec-adopt has not run; existing spec-lint findings remain warnings.
