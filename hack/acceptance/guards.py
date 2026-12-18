"""Fail closed on disabled assertions, vacuous gates, bad sign-offs and extra files."""
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

if not __debug__:
    raise SystemExit("Guard tests require Python assertions")
root = Path.cwd()
scripts = root / 'hack/acceptance'

def run(*args, ok=True, message=None):
    result = subprocess.run(args, cwd=temp, capture_output=True, text=True, env=env)
    assert (result.returncode == 0) == ok, (args, result.stderr, result.stdout)
    if message:
        assert message in result.stderr, result.stderr

with TemporaryDirectory() as scratch:
    temp = Path(scratch)
    env = {k:v for k,v in os.environ.items() if not k.startswith("GIT_")}
    env.update(GIT_CONFIG_NOSYSTEM="1", GIT_CONFIG_GLOBAL=os.devnull)
    (temp / "docs").mkdir()
    (temp / "hack/acceptance").mkdir(parents=True)
    (temp / "docs/PHASES.md").write_text('---\n{"schema":"phases/v1","phases":[]}\n---\n')
    (temp / "hack/acceptance/phases.json").write_text('{}')
    run(sys.executable, scripts / 'run.py', ok=False, message='No automatic')
    for script in (scripts/'run.py', scripts/'exports.py', root/'hack/check-browser.py'):
        run(sys.executable, '-O', script, ok=False, message='require Python assertions')

    run('git', 'init', '-q')
    run('git', 'config', 'user.name', 'Example')
    run('git', 'config', 'user.email', 'example@users.noreply.github.com')
    for line in ('', 'Signed-off-by: ', 'Signed-off-by: Other <other@users.noreply.github.com>'):
        run('git','commit','-q','--allow-empty','-m','Fixture','-m',line)
        run(scripts/'signoff.sh',ok=False,message='Missing DCO')
    run('git','commit','-q','--allow-empty','-s','-m','Fixture')
    run(scripts/'signoff.sh')

    for name in ('hack/bundle.py','hack/preview-files.txt'):
        (temp/name).write_bytes((root/name).read_bytes())
    entries=(temp/'hack/preview-files.txt').read_text().splitlines()
    for name in entries + ['examples/private-client.json', 'PRIVATE-NOTES.md']:
        p=temp/name
        assert p.resolve().is_relative_to(temp.resolve())
        p.parent.mkdir(parents=True,exist_ok=True)
        p.touch()
    run(sys.executable, 'hack/bundle.py')
    with ZipFile(temp/'dist/Deckframe.zip') as z:
        assert set(z.namelist())=={'Deckframe/'+name for name in entries}
        assert 'Deckframe/PRIVATE-NOTES.md' not in z.namelist()
        assert 'Deckframe/examples/private-client.json' not in z.namelist()
    (temp/'README.md').unlink()
    (temp/'README.md').symlink_to('PRIVATE-NOTES.md')
    run(sys.executable, 'hack/bundle.py', ok=False, message="unsafe preview input")
print("Negative gate, DCO and package fixtures passed")
