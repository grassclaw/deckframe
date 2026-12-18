# Setup review

Scope on 2026-12-18. One [source repository](https://github.com/grassclaw/deckframe), one offline preview, no tagged release. This review uses the [PPTX checksum](PHASES.md) as its revision anchor.

| Responsibility | Reference | Local artifact | Evidence | Verdict | Gap |
| --- | --- | --- | --- | --- | --- |
| First use | Home and tutorials | [Entry page](../index.html), [guide](user/guide.md) | Offline editor opens the sample and exports the deck | Demonstrated locally | Extract the source archive first |
| Design | DESIGN sections 2 and 3 | [Geometry](design/rendering.md), [decisions](DESIGN.md) | PowerPoint repair case and regression | Demonstrated locally | Other viewer versions |
| Boundaries | DESIGN section 6 | [Package](../Cargo.toml) | Shared renderers in CLI and WebAssembly | Demonstrated locally | No published package |
| Delivery proof | PHASES and manifest | [Ledger](PHASES.md), [tests](../hack/acceptance/phases.json) | Local gate and separate PowerPoint observation | Demonstrated locally | Repeat on release |
| Contributor path | CONTRIBUTING and governance | [Local instructions](../CONTRIBUTING.md) | Checkable offline after dependencies are cached | Described | First external review pending |
| Release consistency | Releases, limitations | [Scope](../ROADMAP.md), [constraints](user/limitations.md) | Preview bundle only | Described | No public tag, distribution or upgrade test |

**Baseline assembled.** Download the GitHub source archive and extract it as a unit. The entry page links the studio and sample in dist. Rebuild with `make demo studio` from a source checkout.

One claim to trace is the final-only PDF. The [user steps](user/guide.md) use the [step contract](design/rendering.md). M0 in the [ledger](PHASES.md) dispatches [exports.py](../hack/acceptance/exports.py), which counts six pages and eighteen with all builds enabled. The [changelog](../CHANGELOG.md) labels that work unreleased.
