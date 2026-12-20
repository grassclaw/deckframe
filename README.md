<!-- markframe:start -->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/hero.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/hero-light.svg"/><img src="./docs/readme/assets/hero.svg" width="100%" alt="Deckframe. Present a diagram one step at a time from a single source."/></picture>
</p>

<p align="center">
  <a href="#start"><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/nav-quick-start.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/nav-quick-start-light.svg"/><img src="./docs/readme/assets/nav-quick-start.svg" alt="Quick start"/></picture></a>&nbsp;
  <a href="#exports"><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/nav-formats.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/nav-formats-light.svg"/><img src="./docs/readme/assets/nav-formats.svg" alt="Formats"/></picture></a>&nbsp;
  <a href="#write"><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/nav-markdown.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/nav-markdown-light.svg"/><img src="./docs/readme/assets/nav-markdown.svg" alt="Markdown"/></picture></a>&nbsp;
  <a href="./SKILL.md"><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/nav-agent-skill.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/nav-agent-skill-light.svg"/><img src="./docs/readme/assets/nav-agent-skill.svg" alt="Agent skill"/></picture></a>&nbsp;
  <a href="#build"><picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/nav-build.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/nav-build-light.svg"/><img src="./docs/readme/assets/nav-build.svg" alt="Build"/></picture></a>
</p>
<!-- markframe:end -->

**[Download Deckframe Studio and the examples](https://github.com/grassclaw/deckframe/archive/refs/heads/main.zip)** · [Preview the PDF](dist/handoff.pdf) · [Get the PowerPoint deck](https://github.com/grassclaw/deckframe/raw/refs/heads/main/dist/handoff.pptx)

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="docs/handoff.png">
  <img src="docs/reveal.gif" width="960" alt="Two checks appear, converge at field review and lead to the crew handoff.">
</picture>

**Mesa Creek Station is fictional.** In this example, a buyer confirms delivery and an engineer resolves a support question before the piping crew starts. The preview loops. In the meeting, you control each reveal.

<!-- markframe:block:start:start -->
<a id="start"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-start.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-start-light.svg"/><img src="./docs/readme/assets/section-start.svg" alt=""/></picture> Try the offline editor
<!-- markframe:block:start:end -->

**Deckframe Studio** is a single HTML file that runs locally. It needs no account, upload or server.

1. Extract the ZIP and open `dist/Studio.html` in a browser, or [build Studio from source](#build).
2. Choose **Replay slide**. Click the right arrow to add a connection or the left arrow to step back.
3. Edit a label, choose an export format and select **Save source** to keep your edits.

[Presenter controls and tutorial](docs/user/guide.md) · [Local guide](index.html) · [Example source](examples/handoff.json)

<!-- markframe:block:exports:start -->
<a id="exports"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-exports.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-exports-light.svg"/><img src="./docs/readme/assets/section-exports.svg" alt=""/></picture> Choose your output
<!-- markframe:block:exports:end -->

The same [six-slide example](examples/handoff.json) has eighteen distinct views. The speaker can pause after each one. Readers get the full picture in the handout.

<!-- markframe:block:outputs:start -->
<p align="center">
  <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/table-outputs.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/table-outputs-light.svg"/><img src="./docs/readme/assets/table-outputs.svg" width="100%" alt="The six-slide example exports to interactive HTML, an 18-slide editable PowerPoint, or a six-page PDF."/></picture>
</p>

<details>
<summary>Copy as Markdown</summary>

| Format | Sample output | How it works |
| :--- | :--- | :--- |
| HTML | 6 slides, 18 views | Advance or rewind each step. |
| PowerPoint | 18 editable slides | Brief fades connect successive views. |
| PDF | 6 searchable pages | Each diagram is complete. |

</details>
<!-- markframe:block:outputs:end -->

Use `--steps final` for a six-slide PowerPoint or `--steps all` for an eighteen-page PDF. PowerPoint uses successive slides for the reveals. HTML and PowerPoint include speaker notes by default. Use `--no-notes` to remove them before sharing. [Export details](docs/user/limitations.md)

<!-- markframe:block:write:start -->
<a id="write"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-write.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-write-light.svg"/><img src="./docs/readme/assets/section-write.svg" alt=""/></picture> Write a short talk
<!-- markframe:block:write:end -->

Each `+` line adds a stage to the diagram. A quoted line becomes a speaker note.

```markdown
# The field handoff
January review

## The buyer needs a written date
+ Buyer | Confirm delivery
+ Jan 14 | Valve arrives
+ Jan 15 | Piping starts
> Ask whether the supplier has confirmed Jan 14.
```

Save this as `talk.md`. From the checkout, run `cargo run --locked -- build talk.md`. For branches, timelines, charts or cover images, switch to [JSON](examples/handoff.json).

[Markdown example](examples/start.md) · [Starter JSON](examples/start.json) · [JSON Schema](deck.schema.json)

**Use your own colors.** A [brand file](examples/branded/brand.json) names a primary color, an optional secondary color, ink and paper. The format is [brand.schema.json](brand.schema.json), written to be shared between tools. Pass it with `--brand brand.json`, or name it in a JSON source as `"brand": "brand.json"`. Deckframe draws all three outputs in those colors. When ink on paper reaches 4.5:1, it moves each accent toward ink or paper until all text does too. Otherwise it builds with a warning. A brand wins over `theme`. Tarnbeck Cycles is a fictional shop.

```sh
cargo run --locked -- build examples/branded/tarnbeck.json
```

[Branded example](examples/branded/tarnbeck.json) · [Brand file schema](brand.schema.json)

<!-- markframe:block:assistants:start -->
<a id="assistants"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-assistants.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-assistants-light.svg"/><img src="./docs/readme/assets/section-assistants.svg" alt=""/></picture> Work with a writing assistant
<!-- markframe:block:assistants:end -->

Give Claude, Copilot, Codex or another writing tool the [authoring skill](SKILL.md) and [a sample deck](examples/start.json). Try this prompt with your own project notes.

> Use Deckframe to explain how our project gets from two approvals to a decision. Show the branches meeting. Keep the dates exactly as supplied and put questions in notes. Return only deck JSON.

Paste the JSON under **Source** in Studio. The compiler checks the fields and measures the text. Review factual claims before sharing. The assistant only needs to produce text.

<!-- markframe:block:build:start -->
<a id="build"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-build.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-build-light.svg"/><img src="./docs/readme/assets/section-build.svg" alt=""/></picture> Build from source
<!-- markframe:block:build:end -->

**Compile the sample.** Install stable Rust and run this from the checkout. All three files appear in `dist/`.

```sh
cargo run --locked -- build examples/handoff.json
```

**Build Studio.** With Rust, make and Python 3.11 or newer, run

```sh
rustup target add wasm32-unknown-unknown
make studio
```

The build embeds WebAssembly, fonts and the demonstration in `dist/Studio.html`. The CLI and browser use the same Rust renderers. Install the CLI with `cargo install --path . --locked` and remove it with `cargo uninstall deckframe`.

<!-- markframe:block:project:start -->
<a id="project"></a>

## <picture><source media="(prefers-color-scheme: dark)" srcset="./docs/readme/assets/section-project.svg"/><source media="(prefers-color-scheme: light)" srcset="./docs/readme/assets/section-project-light.svg"/><img src="./docs/readme/assets/section-project.svg" alt=""/></picture> Project resources
<!-- markframe:block:project:end -->

Deckframe is an MIT-licensed preview. Run `make check` for automated verification. Run `make bundle` to create `dist/Deckframe.zip` from the [preview manifest](hack/preview-files.txt). Check the contents of listed files before sharing, especially if you have edited the examples.

[Design](docs/DESIGN.md) · [Roadmap](ROADMAP.md) · [Delivery evidence](docs/PHASES.md) · [Setup review](docs/setup-review.md) · [Contribute](CONTRIBUTING.md) · [License](LICENSE) · [Notices](NOTICE)

Sibling tools: [Markframe](https://github.com/grassclaw/markframe) draws the artwork in this README, and [Mailframe](https://github.com/grassclaw/mailframe) builds HTML mail with an animated hero.

<details>
<summary>Regenerate the README artwork</summary>

The [Markframe spec](docs/readme/spec.json) defines the light and dark artwork. With [Markframe](https://github.com/grassclaw/markframe) installed, run

```sh
markframe docs/readme/spec.json -o docs/readme/assets \
  --asset-prefix ./docs/readme/assets --update-readme README.md \
  --check --clean --check-links --check-contrast --warn-mobile
```

Use `--verify` in place of `--check --clean` to check for drift.

</details>

<!-- markframe:footer:start -->
---

<div align="center">

<sub>Built with [markframe](https://github.com/grassclaw/markframe)</sub>

</div>
<!-- markframe:footer:end -->
