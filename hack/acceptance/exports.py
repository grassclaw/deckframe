"""Exercise the CLI, emitted packages, handout and isolated build policies."""
from pathlib import Path
import json
if not __debug__:
    raise SystemExit("Export checks require Python assertions")
import subprocess
import tempfile
import zipfile
import xml.etree.ElementTree as xml
import posixpath

def run(*args):
    return subprocess.check_output(['deckframe', *args], text=True)

def pptx(path, count, notes):
    with zipfile.ZipFile(path) as z:
        assert z.testzip() is None
        parts=set(z.namelist())
        for part in parts:
            if part.endswith(('.rels','.xml')):
                root=xml.fromstring(z.read(part))
            if part.endswith('.rels'):
                base=posixpath.dirname(posixpath.dirname(part))
                for rel in root:
                    assert posixpath.normpath(posixpath.join(base,rel.attrib['Target'])) in parts
        def theme(owner):
            root=xml.fromstring(z.read(f'ppt/{owner}s/_rels/{owner}1.xml.rels'))
            return next(r.attrib['Target'] for r in root if r.attrib['Type'].endswith('/theme'))
        assert theme('slideMaster') != theme('notesMaster'), 'PowerPoint repairs shared master themes'
        slides=[f'ppt/slides/slide{i}.xml' for i in range(1,count+1)]
        assert {n for n in parts if n.startswith('ppt/slides/slide')}==set(slides)
        assert all(b'<p:txBody>' in z.read(n) for n in slides)
        assert bool([n for n in parts if n.startswith('ppt/notesSlides/notesSlide')])==notes
        if count==18:
            assert b'Buyer' in z.read(slides[1]) and b'Valve V-14' not in z.read(slides[1])
            assert b'Valve V-14' in z.read(slides[2]) and b'Piping crew' not in z.read(slides[2])
            assert b'<p:fade' in z.read(slides[2]) and b'<p:cxnSp>' in z.read(slides[2])
            assert b'Piping crew' in z.read(slides[5])
            assert b'Walk the upper branch' in z.read('ppt/notesSlides/notesSlide2.xml')

def pdf(file, count):
    out=subprocess.check_output(['pdftotext',str(file),'-'],text=True)
    assert out.count('\f')==count
    assert 'Jan 29' in out and 'Field review' in out and 'Walk the upper branch' not in out
    if count==18:
        assert 'Valve V-14' not in out.split('\f')[1] and 'Valve V-14' in out.split('\f')[2]

assert json.loads(run('schema'))==json.loads(Path('deck.schema.json').read_text())
with tempfile.TemporaryDirectory() as tmp:
    out=Path(tmp)
    doc='examples/handoff.json'
    summary=json.loads(run('build',doc,'--json','-o',tmp))
    assert summary['slides']==6 and summary['builds']==18
    assert len(summary['outputs'])==3
    html=(out/'handoff.html').read_text()
    assert html.count('<section ')==6 and html.count('<g data-step=')==18
    assert 'data:image/jpeg;base64,' in html
    pdf(out/'handoff.pdf',6)
    pptx(out/'handoff.pptx',18,True)
    run('build',doc,'--steps','final','--no-notes','-o',tmp)
    pptx(out/'handoff.pptx',6,False)
    html=(out/'handoff.html').read_text()
    assert html.count('<g data-step=')==6 and 'Walk the upper branch' not in html
    run('build',doc,'--format','pdf','--steps','all','-o',tmp)
    pdf(out/'handoff.pdf',18)
    assert json.loads(run('check','examples/start.md','--json'))['slides']==3
    print('M0 passed. Validated six completed slides and eighteen builds.')
