"""Package only the preview sources and outputs needed for offline use."""
from pathlib import Path
import zipfile

root=Path(__file__).resolve().parents[1]
inputs=[*root.glob('*.md')]
for name in ('DCO','LICENSE','NOTICE','Cargo.toml','Cargo.lock','Makefile','.gitignore','deck.schema.json','index.html','dist/Studio.html','dist/handoff.html','dist/handoff.pdf','dist/handoff.pptx'):
    inputs.append(root/name)
for directory in ('.github','docs','src','tests','examples','site','hack','fonts'):
    for p in (root/directory).rglob('*'):
        if not p.is_file() or p.is_symlink() or p.name=='.DS_Store': continue
        if set(p.relative_to(root).parts)&{'bin','obj','__pycache__'}: continue
        inputs.append(p)
out=root/'dist/Deckframe.zip'
with zipfile.ZipFile(out,'w',compression=zipfile.ZIP_DEFLATED,compresslevel=7) as z:
    for p in sorted(inputs):
        assert p.is_file() and not p.is_symlink(),p
        z.write(p,'Deckframe/'+p.relative_to(root).as_posix())
with zipfile.ZipFile(out) as z:
    assert z.testzip() is None
    print(out.name,len(z.namelist()),"files",out.stat().st_size,"bytes")
