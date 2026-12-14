# Attitudes: vision

Why this mod exists, the layers it starts, and the order of work for all of
them. With `FUNCTIONAL.md` (what) and `TECHNICAL.md` (how) it is this mod's
spec chain, in that order of truth. Status: active (`../projects.toml`).
Paths such as `spec/…` are watane's.

## Why

watane serves the implicit route to collective rationality; the explicit
route "arrives later as mods on this substrate" (watane `V7`). The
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
| L1 attitudes | authors (people, and agent voices with a person behind them) hold attitudes toward subjects; subjects any mod can reference | this mod |
| L2 aggregates | an aggregate is a pure function of the attitudes; worklists and lenses are aggregates too; one contract, a recompute engine first | this mod's crate; ComputeNet's incremental engine later |
| L3 capabilities | rating, ranking, deliberation: each its own mod, owning its objects, with kinds, aggregates, a worklist, agent roles, one interface for pages, mods and agents, and a page to manage and use its objects | `../rating`, `../ranking`, `../deliberation` |
| L4 apps | combine capabilities for a social purpose | `../triage` first; `../slots`, `../match` parked |

The basic capabilities (rating, ranking, deliberation) do not depend on each
other, so no cycle forms among them. Where two meet, a higher-level capability
or an L4 app joins them: it reads one through its interface and states into
the other. A capability never cares whether its authors are people or
agents. That is a lens over the same attitudes: people only, agents only,
both.

## Goals

- **A1 One shape.** Every perspective is one attitude: author, subject,
  kind, value, basis, provenance. Capabilities define kinds; nobody defines
  a second store.
- **A2 Subjects travel, aggregates stay home.** A subject made by one mod
  can be the subject of another: a triage item can be rated, ranked and
  deliberated. An aggregate is read only through its own capability's
  interface.
- **A3 People and agents, side by side.** An agent states in its own
  labelled voice, or drafts for its person, who confirms. It states an
  opinion, as a participant would, or an assessment, as a judge. Every view
  can weigh or hide agent voices, and opinions or assessments. Attitudes is a
  capability layer: other mods state attitudes as a person or as an agent,
  and the source a statement names is guaranteed to be its real source, by
  a mechanism the technical design names.
- **A4 Aggregates anyone can check.** Every aggregate is a deterministic
  function of the attitudes it reads. Two homes with the same attitudes
  show the same numbers.
- **A5 Work is visible.** Each capability derives a worklist from its
  aggregates (what is unrated, split, a crux). People and agent roles take
  work from the same list. Stigmergy inside the app, as watane is outside.
- **A6 Engine behind a contract.** The aggregate contract is fixed first; a
  recompute engine meets it; an incremental engine replaces it when an app
  needs it, checked against the recompute engine.
- **A7 Capability first, and usable on its own.** A capability's interface
  is its product: everything it does, a page, another mod or an agent can
  ask for. Each capability also has a page: a person sees the objects it
  holds and every attitude behind every number, governs them, and works in
  them. One click starts a demo with agents only. Each step of a capability
  ships with its page, so the step is seen working. All pages share one
  visual language, so an app that combines them looks like one app.

## Order of work

Each step leaves something usable and the base of the next. Each capability
is built in vertical slices: interface, aggregate and page together.

1. **The contract.** L1 model, subject references, the L2 aggregate
   contract, the worklist and role pattern. This chain of documents.
2. **Rating and ranking, one person and their agents,** each with its page.
   Local attitudes in one home. Several agent perspectives plus the
   person's own are already "many perspectives, one aggregate". No sharing,
   so no watane `V7` question blocks it.
3. **Triage v0.** A real backlog (a factory `PLAN.md`, GitHub issues) rated
   and ranked by agents and the person. The first app, and the proof that
   capabilities combine.
4. **Deliberation,** with its page: the live map. Triage then puts its top
   three items to it.
5. **Several people.** Spaces shared across homes: signed, verified,
   published beside the channel (`TECHNICAL.md` section 8). Signing,
   publishing and verifying are done by a mod on watane's general
   capabilities (files, network, grants); watane's `V7` stays as written.
6. **The incremental engine,** when an app needs it: live views, large
   graphs, or deliberation's value-of-information replays.

## Non-goals

- **VB1** No votes that bind anyone, no tokens, no money (`spec/VISION.md`).
- **VB2** No moderation for everyone: a reader's lens can drop an author for
  themself, nobody removes anyone's attitudes.
- **VB3** No chat: attitudes have a kind and a subject, not a thread.
- **VB4** No agent that signs for a person (watane `F-AGENT-4`).
- **VB5** No dependency between the basic capabilities; composing them belongs to a
  higher level.
