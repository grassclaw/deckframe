# Contributing

Work on a topic branch. Install stable Rust with rustfmt and Clippy, Python 3.11+ and Poppler's pdftotext. Run `make check` from the root. Cargo needs dependency access on the first build. Run `make demo` and open dist/handoff.html. A useful first contribution is a small Markdown example and a test of its build count under tests/.

For browser changes install the wasm32-unknown-unknown Rust target and Python Playwright with Chromium. Run `make demo studio` and `python3 hack/check-browser.py`. Run `python3 hack/check-browser.py webkit` when WebKit is installed. For Office changes, `make office` uses .NET 9 and the Open XML SDK. Also perform [the viewer check](hack/acceptance/office.md). It catches behavior the schema validator misses.

Use a conventional subject, explicit paths, and `git commit -s` to certify the [DCO](DCO). The local gate checks the latest commit's sign-off when history exists. Describe the reproducer, change, evidence and manual gaps. Follow [conduct](CODE_OF_CONDUCT.md), [security](SECURITY.md) and [governance](GOVERNANCE.md). File non-sensitive reports in [GitHub Issues](https://github.com/grassclaw/deckframe/issues) and submit changes as pull requests. Regenerate the tracked Studio and example files with `make studio demo` when their inputs change.
