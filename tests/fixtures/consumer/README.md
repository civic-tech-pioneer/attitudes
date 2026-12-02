# Live attitudes consumer

`tests/conformance.py` starts this fixture with `watane-dev serve`. Its
`local_providers` entry installs the actual attitudes mod. The runner calls the
consumer probe through Watane's preview MCP endpoint and grants access through
the attitudes page `/call` endpoint. `tests/probe.json` tests only a local ping;
it contains no fake attitudes responses. Run the entire check with `./check.sh`.
The live scenario checks `opinion` and `assessment` round trips and refuses
participant or other agent voices supplied by the consumer mod.
It also reads the consumer's own kind through `history` (statuses in log
order, another identity's kind refused, unreadable subjects left out) and
relays a verdict through `relay-role` into its `judge` role voice (refused
until the page enables the role, on a subject of another kind, or without a
request id).
