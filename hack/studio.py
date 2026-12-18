"""Bundle the browser editor, compiler, sources and example offline."""
import base64
import html
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
def binary(name):
    return base64.b64encode((root / name).read_bytes()).decode("ascii")

sources = [json.loads((root / "examples" / name).read_text()) for name in ("handoff.json", "start.json")]
sources.append((root / "examples/start.md").read_text())
page = (root / "site/studio.html").read_text()
module = "target/wasm32-unknown-unknown/release/deckframe.wasm"
wasm = (root / module).read_bytes()
if any(prefix in wasm for prefix in (b"/Users/", b"/home/", b"\\Users\\")):
    raise SystemExit("Local user paths in WebAssembly. Rebuild with make studio.")
page = page.replace("@@WASM@@", base64.b64encode(wasm).decode("ascii"))
page = page.replace("@@PHOTO@@", binary("examples/mesa.jpg"))
page = page.replace("@@EXAMPLES@@", json.dumps(sources).replace("<", r"\u003c"))
page = page.replace("@@JS@@", (root / "site/studio.js").read_text())
notices = "\n".join((root / path).read_text() for path in ("LICENSE", "NOTICE", "fonts/LICENSE_LIBERATION", "docs/THIRD-PARTY.txt"))
page = page.replace("</body>", '<template id="licenses">' + html.escape(notices) + '</template></body>')
out = root / "dist/Studio.html"
out.parent.mkdir(exist_ok=True)
out.write_text(page)
print(out.name, out.stat().st_size, "bytes")
