# Working on Deckframe

For presentations, read [SKILL.md](SKILL.md), the [schema](deck.schema.json) and [example](examples/handoff.json). Make edits to the input. Preserve unrelated source changes. Use `deckframe check` before building.

For engine changes read [design](docs/DESIGN.md) and [phases](docs/PHASES.md). Keep layout decisions in src/scene.rs. The release gate is `./hack/ci.sh`. Browser work also needs `make studio demo` followed by `python3 hack/check-browser.py`. Keep user content out of executable markup. Keep manual checks explicit. See [contributing](CONTRIBUTING.md).
