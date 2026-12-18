"""Package only the preview sources and outputs needed for offline use."""
from pathlib import Path
import zipfile

root=Path(__file__).resolve().parents[1]
names=(root/'hack/preview-files.txt').read_text().splitlines()
if not names or len(set(names))!=len(names):
    raise SystemExit("Invalid preview manifest")
inputs=[]
for name in names:
    p=root/name
    if not p.is_file() or p.resolve()!=p or not p.is_relative_to(root):
        raise SystemExit(f"Missing or unsafe preview input: {name}")
    inputs.append(p)
out=root/'dist/Deckframe.zip'
if out.is_symlink():
    raise SystemExit("Refusing to replace a symlink")
with zipfile.ZipFile(out,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=7) as z:
    for p in sorted(inputs):
        z.write(p,'Deckframe/'+p.relative_to(root).as_posix())
with zipfile.ZipFile(out) as z:
    if z.testzip() is not None:
        raise SystemExit("Corrupt preview archive")
    print(out.name,len(z.namelist()),"files",out.stat().st_size,"bytes")
