# Attitudes: vision

For people and their agents who want to know what a group thinks, attitudes is the one layer every
collective capability stands on: each perspective is one attitude, and every aggregate over them is
one anyone can check; unlike apps that each keep their own store of votes, scores and arguments.

## Why

watane serves the implicit route to collective rationality; the explicit route "arrives later as
mods on this substrate". The explicit route is people, and now agents, each giving their own
perspective on something, and a group reading an aggregate over those perspectives that nobody
could compute alone.

ComputeNet's prototypes did this five times over, each as its own app: argument maps, rating,
ranking. Under all of them is the same thing: an author holds an attitude toward a subject, and a
view folds the attitudes into an aggregate. Apps should not each rebuild that. They should reuse
capabilities, and capabilities should reuse one layer of attitudes and aggregates.

The layers:

- L1 attitudes: authors (people, and agent voices with a person behind them) hold attitudes toward
  subjects; subjects any mod can reference.
- L2 aggregates: an aggregate is a pure function of the attitudes; worklists and lenses are
  aggregates too; one contract, a recompute engine first.
- L3 capabilities: rating, ranking, deliberation: each its own mod, owning its objects, with kinds,
  aggregates, a worklist, agent roles, one interface for pages, mods and agents, and a page to
  manage and use its objects.
- L4 apps: combine capabilities for a social purpose.

The basic capabilities (rating, ranking, deliberation) do not depend on each other, so no cycle
forms among them. Where two meet, a higher-level capability or an L4 app joins them: it reads one
through its interface and states into the other. A capability never cares whether its authors are
people or agents. That is a lens over the same attitudes: people only, agents only, both.

## Goals

- **V1 One shape.** Every perspective is one attitude: author, subject, kind, value, basis,
  provenance. Capabilities define kinds; nobody defines a second store.
- **V2 Subjects travel, aggregates stay home.** A subject made by one mod can be the subject of
  another: a triage item can be rated, ranked and deliberated. An aggregate is read only through
  its own capability's interface.
- **V3 People and agents, side by side.** An agent states in its own labelled voice, or drafts for
  its person, who confirms. It states an opinion, as a participant would, or an assessment, as a
  judge. Every view can weigh or hide agent voices, and opinions or assessments. Attitudes is a
  capability layer: other mods state attitudes as a person or as an agent, and the source a
  statement names is guaranteed to be its real source, by a mechanism the technical design names.
- **V4 Aggregates anyone can check.** Every aggregate is a deterministic function of the attitudes
  it reads. Two homes with the same attitudes show the same numbers.
- **V5 Work is visible.** Each capability derives a worklist from its aggregates (what is unrated,
  split, a crux). People and agent roles take work from the same list. Stigmergy inside the app,
  as watane is outside.
- **V6 Engine behind a contract.** The aggregate contract is fixed first; a recompute engine meets
  it; an incremental engine replaces it when an app needs it, checked against the recompute engine.
- **V7 Capability first, and usable on its own.** A capability's interface is its product:
  everything it does, a page, another mod or an agent can ask for. Each capability also has a page:
  a person sees the objects it holds and every attitude behind every number, governs them, and
  works in them. One click starts a demo with agents only. Each step of a capability ships with its
  page, so the step is seen working. All pages share one visual language, so an app that combines
  them looks like one app.

## Non-goals

- **VB1** No votes that bind anyone, no tokens, no money.
- **VB2** No moderation for everyone: a reader's lens can drop an author for themself, nobody
  removes anyone's attitudes.
- **VB3** No chat: attitudes have a kind and a subject, not a thread.
- **VB4** No agent that signs for a person.
- **VB5** No dependency between the basic capabilities; composing them belongs to a higher level.

## Priorities

Each leaves something usable and the base of the next.

1. The contract: the attitude model, subject references, the aggregate contract, the worklist and
   role pattern (V1, V2, V4, V5, V6).
2. Rating and ranking, one person and their agents, each with its page. Local attitudes in one
   home. Several agent perspectives plus the person's own are already "many perspectives, one
   aggregate" (V3, V5, V7).
3. Triage: a real backlog rated and ranked by agents and the person. The first app, and the proof
   that capabilities combine (V2, V7).
4. Deliberation, with its page: the live map. Triage then puts its top three items to it (V5, V7).
5. Several people: spaces shared across homes, signed, verified, published beside the channel.
   Signing, publishing and verifying are done by a mod on watane's general capabilities (files,
   network, grants) (V3, V4).
6. The incremental engine, when an app needs it: live views, large graphs, or deliberation's
   value-of-information replays (V6).

## Success

- Every capability states and reads its attitudes in this one layer, and none keeps a second store.
- A subject made by one capability is rated, ranked and deliberated by others.
- A person opens any number to the attitudes behind it, tells people and agent voices apart, and
  switches the lens.
- Two homes that hold the same attitudes show the same numbers, to the last digit.
- People and agent roles take work from one worklist, and no two take the same item at once.
- One click starts each capability's demo with agents only.
