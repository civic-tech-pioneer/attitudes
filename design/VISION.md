# Attitudes: vision

Why this mod exists, the layers it starts, and the order of work for all of
them. With `FUNCTIONAL.md` (what) and `TECHNICAL.md` (how) it is this mod's
spec chain, in that order of truth. Status: incubating (`../projects.toml`).
Paths such as `spec/…` are watane's. It replaces the earlier `circle` draft,
whose sharing design is now stage 5 here.

## Why

watane serves the implicit route to collective rationality; the explicit
route "arrives later as mods on this substrate" (`spec/VISION.md` V7). The
explicit route is people, and now agents, each giving their own perspective
on something, and a group reading an aggregate over those perspectives that
nobody could compute alone.

ComputeNet's prototypes did this five times over, each as its own app:
argument maps (`agora`, `deliberate`, `dialogue`), rating (`alignment`),
ranking (`backlog-triage`, `tiering`). Under all of them is the same thing:
an author holds an attitude toward a subject, and a view folds the
attitudes into an aggregate. Apps should not each rebuild that. They should
reuse capabilities, and capabilities should reuse one layer of attitudes and
aggregates.

## The layers

| Layer | What | Where |
|---|---|---|
| L1 attitudes | authors (people, and agent voices with a person behind them) hold attitudes toward subjects; subjects any capability can reference | this mod |
| L2 aggregates | an aggregate is a pure function of the attitudes; worklists and lenses are aggregates too; one contract, a recompute engine first | this mod's crate; ComputeNet's incremental engine later |
| L3 capabilities | rating, ranking, deliberation: kinds, aggregates, a worklist, agent roles, an interface, and a showcase page that shows the capability at its best on its own | `../rating`, `../ranking`, `../deliberation` |
| L4 apps | compose capabilities for a social purpose | `../triage` first; `../slots`, `../match` parked |

A capability never cares whether its authors are people or agents. That is
a lens over the same attitudes: people only, agents only, both.

## Goals

- **A1 One shape.** Every perspective is one attitude: author, subject,
  kind, value, provenance. Capabilities define kinds; nobody defines a
  second store.
- **A2 Subjects travel.** A subject made by one capability can be the
  subject of another: a ranked item becomes a deliberation's question, a
  deliberation's credence becomes a rating's input.
- **A3 People and agents, side by side.** An agent states in its own
  labelled voice, or drafts for its person, who confirms. Every view can
  weigh or hide agent voices.
- **A4 Aggregates anyone can check.** Every aggregate is a deterministic
  function of the attitudes it reads. Two homes with the same attitudes
  show the same numbers.
- **A5 Work is visible.** Each capability derives a worklist from its
  aggregates (what is unrated, split, a crux). People and agent roles take
  work from the same list. Stigmergy inside the app, as watane is outside.
- **A6 Engine behind a contract.** The aggregate contract is fixed first; a
  recompute engine meets it; an incremental engine replaces it when an app
  needs it, checked against the recompute engine.

- **A7 Every capability shows itself.** A capability is not only an
  interface. Each has a polished page that a stranger can open, start a
  demo in one click (agents only, so no group is needed), and watch the
  aggregate form live: who said what, how the lens changes it, what the
  worklist asks next. ComputeNet's demos did this (agora's map, the
  inspector); the capabilities keep it. All pages share one visual
  language, so an app that composes them looks like one app.

## Order of work

Each step leaves something usable and the base of the next.

1. **The contract.** L1 model, subject references, the L2 aggregate
   contract, the worklist and role pattern. This chain of documents.
2. **Rating and ranking, one person and their agents,** each with its
   showcase page. Local attitudes in one home. Several agent perspectives plus the person's own are already
   "many perspectives, one aggregate". No sharing, so no V7 question
   blocks it.
3. **Triage v0.** A real backlog (a factory `PLAN.md`, GitHub issues) rated
   and ranked by agents and the person. The first app, and the proof that
   capabilities compose.
4. **Deliberation,** with its showcase page: the live map. Triage sends its
   top three items into it.
5. **Several people.** Spaces shared across homes: signed, verified,
   published beside the channel (`TECHNICAL.md` section 8). The V7 asks to
   watane become real here, with three capabilities as their evidence.
6. **The incremental engine,** when an app needs it: live views, large
   graphs, or deliberation's value-of-information replays.

## Non-goals

- No votes that bind anyone, no tokens, no money (`spec/VISION.md`).
- No moderation for everyone: a reader's lens can drop an author for
  themself, nobody removes anyone's attitudes.
- No chat: attitudes have a kind and a subject, not a thread.
- No agent that signs for a person (`spec/FUNCTIONAL.md` F-AGENT-4).
