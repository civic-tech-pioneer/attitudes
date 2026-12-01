# Live attitudes consumer

`tests/conformance.py` starts this fixture with `watane-dev serve`. Its
`local_providers` entry installs the actual attitudes mod. The runner calls the
consumer probe through Watane's preview MCP endpoint and grants access through
the attitudes page `/call` endpoint. `tests/probe.json` tests only a local ping;
it contains no fake attitudes responses. Run the entire check with `./check.sh`.
The live scenario checks `opinion` and `assessment` round trips and refuses
participant or other agent voices supplied by the consumer mod.
