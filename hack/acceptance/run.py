"""Validate the phase ledger, then run only automatic acceptance commands."""
import json
from pathlib import Path
import subprocess
import re

if not __debug__:
    raise SystemExit("Acceptance checks require Python assertions")

ledger = json.loads(Path('docs/PHASES.md').read_text().split('---', 2)[1])
proofs = json.loads(Path('hack/acceptance/phases.json').read_text())
assert ledger['schema']=='phases/v1'
seen=set()
automatic=0
for phase in ledger['phases']:
    key=phase['id']
    assert key in proofs and key not in seen and set(phase['depends_on'])<=seen, key
    seen.add(key)
    for row in phase['subphases']:
        assert row['id'].startswith(key+'.')
        for item in row['deliverables']+row['acceptance']:
            assert item['id'].startswith(row['id']+'-')
            if phase['status']=='done':
                assert item.get('done',item.get('met')) is True
    spec=proofs[key]
    gate=Path(spec['gate'])
    assert gate.is_file() and gate.resolve().is_relative_to(Path('hack/acceptance').resolve())
    if spec['skeleton']:
        raise RuntimeError(f'{key} is a skeleton')
    if spec['manual']:
        print(key, 'manual check excluded from this run, see', gate)
    else:
        subprocess.run([str(gate),*spec.get('args',[])], check=True)
        automatic+=1
if not automatic:
    raise SystemExit("No automatic acceptance gate ran")
assert set(proofs)==seen
for path in [*Path('.').glob('*.md'), *Path('docs').rglob('*.md')]:
    for target in re.findall(r'\]\(([^) ]+)\)',path.read_text()):
        if target.startswith(('http:', 'https:', '#')): continue
        assert (path.parent/target.split('#')[0]).exists(),(path,target)
print('Manifest, local document links and automated acceptance passed')
