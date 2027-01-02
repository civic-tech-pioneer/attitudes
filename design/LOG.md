# Design change log

## 2027-01-02: attitudes 0.2.2 release note

The access page now groups each mod's requests on one card, names every new kind it asks for, shows what is already approved, and shows its publisher. “Full names” shows the exact identity and kinds. If a request changes while you read it, “This request changed” asks you to review the new list and press “I have read the new request” before you can approve it. The drafts list shows when a draft was made, or says that an older draft's date was not recorded. It tells you when confirming a draft would replace a statement you made yourself, and asks you to choose “Replace mine with this” for that case.

Your existing spaces, statements, approvals, drafts and roles stay as they were. You need do nothing for this update.

For mod makers: the page's own `owner` interface gained `self-identity` and `draft-dates`; `api`, `sharing`, and `changes` did not change.

## 2026-12-30: attitudes 0.2.1 release note

Your spaces, attitudes, drafts, and enabled roles remain after updating from 0.2.0.
Mods you approve to write in your own spaces can now state as you, state as their agent for a mod they name, or replace a set of their agent statements at once.
A mod you approved before this update can still draft and state in its agent voice. To let it state as you, choose “Let it state as you” once for that space.
Withdrawing a mod's access removes all its read and write access in that space, including direct self statements; approving it again grants the consent anew.
The Attitudes page shows the stating mod on agent rows and the proposing mod on confirmed drafts.
When a mod names one it acted for, the page shows that name as its claim; Attitudes does not check it.
Older write approvals show the consent button; you need no action to keep reading or using your existing attitudes.

For mod makers: `state-as`, `retract-as`, `attributions`, and `replace-agent-set` are added; the 0.2.0 calls still link.
Self statements through the new calls need the person's consent for approvals made before this update.

## 2026-12-30: bounded direct agent statement replacement

S646's sketch for the triage T12b provider call adds F-AGT-7 under V3. It replaces one caller agent voice's set in a local space, bounded by immutable first refs and listed kinds. The set reuses current ids on identical input and commits changes together, giving subscribers one signal. Direct agent calls use the same identical-statement rule. The existing self and legacy paths keep their behavior. The wire call and grant checks are in store TECHNICAL 7; F-SAF-1 still governs every read and write. No vision rule or shared-space contract changes.

The post-PR scale probe found that the existing save path reread and restaged every immutable subject key after each changed set. The statement-only save now leaves those keys untouched; the access, index and space shard remain in the one transaction.

## 2026-12-22: a mod needs no proof that it speaks for the person

The human (Merlijn, in the project thread, on a voice call; "bot" is most likely "mod"): "a bot is in essence just a small application. You don't need a kind of generalized principle that is enforced across all bots that it has to prove that it is my voice. That could be a later addition, maybe, um, but for the most part, every mod should just offer an API or tool API so that um, mods can interact with each other. They can integrate, and it is to a human being evaluate whether a particular integration is or not." And: "so the general notion of voice is not necessary." And, earlier the same call: "why should agent evaluation be a draft state? It's just what the agent thinks, and that's fine."

- F-AGT-6 changed (must, said): in a local space an approved mod states in the participant's voice or an agent's, and it counts at once. It allowed the participant's own voice only from a guaranteed source.
- F-AGT-6, inferred: attitudes still records the voice and the stating mod, because people first needs to tell a person from an agent; and the approval says what the mod can do, because the person can only judge an integration they are told about.
- proposed for VISION: V3's last sentence, "each attitude shows whose it is and which mod stated it. Which mods to trust with that is the person's judgment, given when they approve the mod", in place of the guaranteed source (answer: pending, this change's review)
- proposed for VISION (store): VB8 removed (answer: pending, this change's review)
- retired: VB8 (the changed rule on mod statements contradicts it)
- unchanged: VB4 (an agent's own judgment stays in its own voice), drafts (F-AGT-2, F-AGT-3), and the signature on a shared batch (F-SHR-3).
- deferred: F-AGT-6 in TECHNICAL, Not designed yet.
- split check: none (no requirement moved).

## 2026-12-14: adopted by spec-adopt; capability split check; history out; vision proposals

The human (Merlijn, project thread): "I would rather have it done consistently. So, It's fine to try it as a pilot, but then we immediately need to test it, and if it's successful, we should implement it across everything." And: "I want you to do the same what you just did now for the host module for all modules and all mods."

- adopted: `[spec] levels` and `records` in `factory/config.toml`; non-goals given ids VB1 to VB5; each FUNCTIONAL area serves goals; each TECHNICAL section has `Realises:`.
- goal ids renamed (Merlijn decided 2026-12-14 to rename goal ids that are not V-shaped, keeping each number): V1 was A1, V2 was A2, V3 was A3, V4 was A4, V5 was A5, V6 was A6, V7 was A7. Citations in rating and ranking change in their own PRs; the entries below keep the old ids.
- citations of watane ids written as watane `<id>`.
- history out: slice ids, review-round ids, dates and "until"/"later slice" notes removed from TECHNICAL and FUNCTIONAL; plan facts moved to NOTES.md; limits renamed where two shared an id (R3.3) or where only a slice id named them (R5.7, R8.1 to R8.4, R10.1).
- TECHNICAL 9: the decided questions Q3, Q4, Q6, Q7, Q8 moved, with their ids, to a Decisions table; Q1, Q2, Q5 stay open. Who decided them and when stays in the entries below.
- TECHNICAL 8.7: the watane version the gate uses corrected to v0.1.5-rc.9, as `check.sh` and CI pin it.
- rule extracted: F-SAF-2 "Everything works offline in stages 2 to 4" now reads "Everything in a local space works offline" (stages 2 to 4 are the local-space steps).
- split: attitudes into store (sections 2, 3, 5, 6, 7), aggregates (4) and sharing (8); the index keeps 1, 9 (Q5), 10 and the decision Q6. Form only: every requirement, scenario and section moved whole with its id and number; F-AGT-6 stays in the index (it spans store and sharing), F-SAF-3 moved to sharing; journeys became scenario rows.
- split check, sharing: cohesion, "shares a space between homes" covers F-SHR-1 to F-SHR-10 and F-SAF-3; coupling, it reaches the store only through its state and grants, and section 8 cites sections 2, 3 and 7 a handful of times against dozens of citations inside 8; code, `logic/src/sharing/` and `SharedSpaces.tsx`; complexity, a sharing slice is built from section 8 and the index.
- split check, aggregates: cohesion, "decides the aggregate contract" covers F-AGG-1 to F-AGG-4; coupling, the offer is the contract and its engine, which capabilities copy; code, the `attitudes-agg` crate; complexity, a slice on the crate reads section 4 alone.
- split check, store: what remains is one capability: subjects, attitudes, drafts, grants, roles, claims, the pages and C1 change together.
- split check, not taken: roles (5) alone fail coupling (claims and role turns are C1 calls and the worklist pattern of 6, changed with 7); pages (6) alone fail coupling (the owner page and C1's owner calls realise F-AGT-2, F-AGT-3, F-ATT-2 and F-SAF-1 together).
- proposed for VISION (answer: pending): the project VISION rewritten on the template (statement, Why, Goals, Non-goals, Priorities, Success): a new statement; the layers table as a list without its paths; "Order of work" as Priorities without step names, status or links; a new Success section; links, paths and requirement ids removed.
- proposed for VISION (answer: pending): a trade-off "V4 beats V6 when a faster way to compute would change a number a person has seen"; a Later line for live aggregates over large graphs.
- proposed for VISION (answer: pending): charters for store (VB6 to VB8), aggregates (VB9, VB10) and sharing (VB11 to VB13).

## 2026-12-13: S493 async-first role turn

The agreed async-first M3a part and C1-async contract in `factory/PLAN.md` direct this migration.

- F-WRK-4 names the one awaited role result and its distinct failure cases.
- TECHNICAL 5 replaces `run-role` and `complete-role` with `role-turn`, commits the claim before C5 waits, releases it after success or failure, and retires known limits R5.1 and R5.2.
- TECHNICAL 7 and 8.6–8.7 move C1 and the imported host interfaces to 0.2.0 with async callable exports, keeping the grants, source guarantee and other call meanings.


## 2026-12-01: who guarantees a statement's source (Q6)

The human, 2026-12-01: "So, this is where we have to emphasize the previous rule: This is primarily a capability layer. We have to offer other mods the ability to write statements, either from agents or from the humans. Guarantees that the source is one particular (ai/human) agent don't have to live in one particular mod. They just need to be guaranteed _somewhere_ , and that somewhere isn't yet defined." And: "team rules should go always in the repo ... So this should be clarified in the specification itself."

- TECHNICAL 9 Q6 decided by the human, 2026-12-01: "It has to be guaranteed from the place where the user interacts. That user interaction probably needs to have some kind of signature, and that needs to propagate through everything. So we should make room to have such a signature propagate." Attitudes makes room for the signature and does not verify it; options A, B, C dropped.
- TECHNICAL 7: "only the attitudes page may state or retract as `self`" marked interim until Q6; level unchanged (must), no check weakened.
- VISION A3 extended (approved by the human, 2026-12-01: "Approve"): "Attitudes is a capability layer: other mods state attitudes as a person or as an agent, and the source a statement names is guaranteed to be its real source, by a mechanism the technical design names."
- FUNCTIONAL F-AGT-6 added (inferred from A3, shown with it): a mod states in the participant's own voice only when the source is guaranteed (open: Q6); until then other mods use their agent voice or drafts.
- spec-adopt has not run; spec-lint findings remain warnings.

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
