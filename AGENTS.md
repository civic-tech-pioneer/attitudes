# attitudes: where things are, for agents

The foundation of the collective capabilities: subjects, attitudes of people and agent voices, the aggregate contract, lenses and worklists, and the shared UI kit. It also holds the order of work for the whole stack (L1 to L4).

Part of the collective-capabilities stack in the watane-mods collection:
`attitudes` (L1, L2), `rating`, `ranking`, `deliberation` (L3), `triage`,
`slots`, `match` (L4). Siblings are checked out beside this repository
(`../<name>`); the order of work for all of them is
`../attitudes/design/VISION.md`.

## Find the right document

| You need | Read |
|---|---|
| Why, what comes first, non-goals | `design/VISION.md` |
| What it does, journeys | `design/FUNCTIONAL.md`: an index of the capabilities (`store`, `aggregates`, `sharing`), the shared terms and what spans them; each capability's `design/<capability>/FUNCTIONAL.md` |
| How: kinds, aggregates, interface, open questions | `design/TECHNICAL.md`: parts, the map of section numbers to capabilities, security boundaries; each capability's `design/<capability>/TECHNICAL.md` |
| Why a document reads as it does | `design/LOG.md`, `design/NOTES.md` (records, never rules) |
| The foundation's terms and contract | `../attitudes/design/` |
| What the pages look like | the canvas [Collective capabilities: showcase pages](https://claude.ai/artifact/C4BjPjTToba2GCiY6XLvBm) |
| What is built, what is next | `factory/PLAN.md`; one task's brief: `factory/tasks/<id>.md` |
| How the build process works | `.claude/factory/README.md` |
| watane's own rules | `spec/` in the watane checkout (`../../watane`) |

## How to treat them

- **The chain decides.** `design/VISION.md`, then `design/FUNCTIONAL.md`,
  then `design/TECHNICAL.md`, then code. When two disagree, fix the lower one
  at once, and each file that cites it. A sibling's chain wins over this one
  where it owns the fact (`attitudes` owns the terms and the aggregate
  contract).
- **Open questions** are the `Q<n>` items in `design/TECHNICAL.md`. Those
  that go against a vision or weaken a security check are the human's; a
  slice that depends on one waits for the answer.
- **Contracts:** the three `design/` files, those of each capability folder, and this one. Records: `design/LOG.md`, `design/NOTES.md`, `design/sharing/DESIGN.md`.

## Architecture

A watane mod, like the others of the collection: a Rust logic part built to Wasm, a page, and a WIT
world between them. `watane-dev new` and the guide in its template (`AGENTS.md` of a new mod) say
how each part works; the template's rules hold here.

| Path | What | Shipped |
|---|---|---|
| `mod.toml` | name and summary | yes |
| `wit/world.wit` | the contract: the calls and events the mod offers, the providers it imports | yes |
| `logic/` | Rust (edition 2024), `crate-type = ["cdylib"]`, only `Cargo.toml`, `Cargo.lock`, `src/**/*.rs`; crates only from watane-dev's allowlist | yes |
| `tests/*.json` | contract tests, run by `watane-dev test` | yes |
| `ui-src/` | the page's source: SolidJS, TypeScript (strict), Vite, Vitest | no |
| `ui/` | the built page, committed: `npm run build` in `ui-src/` writes it; script files only, no inline script, no CDN | yes |
| `check.sh`, `rust-toolchain.toml`, `rustfmt.toml`, `clippy.toml`, `.cargo/`, `deny.toml` | the guardrails below | no |
| `runner/` | signed-release test host CLI and ready-line JSON for sibling gates | no |

Start the logic, the WIT world and the page when the first story needs them, not before.

## Rules

- **The gate is `./check.sh`.** It needs Python Playwright and its Chromium browser for the real-host role replay. Run it before every push; it is what CI and the factory run. It checks
  what exists: links in the Markdown, nightly rustfmt, clippy with watane's lint set and
  `-D warnings`, `cargo deny` when installed (CI currently skips it), `watane-dev doctor` and `test`, and the page's typecheck, tests and a
  build that leaves `ui/` unchanged.
- **Lints live in `.cargo/config.toml`**, because watane-dev refuses a `[lints]` table in
  `logic/Cargo.toml`. Never silence one with `#[allow]` without a reason (`#[expect(..., reason = "...")]`).
- **Nothing of the mod runs natively:** no build script, procedural macro, `logic/.cargo/` or toolchain
  file in `logic/`; watane-dev refuses them, because whoever builds or derives the mod would run them.
- **Rust style:** Google Rust style (the `google-rust-style` skill); no `unwrap` outside tests; errors
  are values, and a call that fails returns them in its WIT `result`.
- **Every source file starts with a `//!` line** (`.rs`) or a `/** ... */` line (`.ts`, `.tsx`): what it
  is for, and the `design/TECHNICAL.md` section that owns it.
- **Tests:** unit tests in a `#[cfg(test)] mod tests` beside the code (`logic/` holds no other test
  folder); contract tests in `tests/*.json`; page tests beside their component in `ui-src/`.
- **The page** reaches its logic only through `watane.call` and `watane.on` (`/watane.js`), and is built
  from the shared UI kit of `../attitudes` once it exists (`../attitudes/design/store/TECHNICAL.md` section 6).
