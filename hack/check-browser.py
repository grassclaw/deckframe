"""Optional end-to-end test of the offline editor and the standalone player."""
import sys, tempfile, zipfile
if not __debug__:
    raise SystemExit("Browser checks require Python assertions")
from pathlib import Path
from playwright.sync_api import sync_playwright, expect

root = Path(__file__).resolve().parents[1]
out = root / "dist"
with sync_playwright() as pw, tempfile.TemporaryDirectory() as tmp:
    engine = sys.argv[1] if len(sys.argv)>1 else "chromium"
    browser = getattr(pw,engine).launch()
    p = browser.new_page(viewport={"width":1360,"height":870})
    errors, external = [], []
    p.on("pageerror",lambda error:errors.append(str(error)))
    p.on("request",lambda r:external.append(r.url) if r.url.startswith(("https:","http:")) else None)
    p.set_default_timeout(5000)
    p.goto((out/"Studio.html").as_uri())
    status = p.locator("#status")
    expect(status).to_contain_text("Slide 2 of 6")
    p.click("#restart")
    expect(status).to_contain_text("Build 1")
    frame=p.frame_locator("#stage")
    frame.locator("#next").click()
    expect(status).to_contain_text("Build 2")
    def save(format_id):
        with p.expect_download() as d:
            p.locator(f'[data-output="{format_id}"]').click()
        file=Path(tmp)/d.value.suggested_filename
        d.value.save_as(file)
        return file
    for f,ext in enumerate(["html","pptx","pdf"]):
        file=save(f)
        assert file.suffix=="."+ext
        reference=(out/("handoff."+ext))
        if ext=="pptx":
            with zipfile.ZipFile(file) as web, zipfile.ZipFile(reference) as native:
                assert web.namelist()==native.namelist()
                for name in web.namelist():
                    if name.endswith(('.xml','.rels')):
                        assert web.read(name)==native.read(name),name
        elif ext=="pdf":
            assert b'/Count 6 ' in file.read_bytes()
        else:
            assert file.read_text().count('<section ')==6
            assert "parent.postMessage" not in file.read_text()
    p.locator("#fields input").first.fill("Can the piping crew start?")
    expect(p.locator("#title")).to_have_text("Can the piping crew start?")
    p.check("#omit")
    p.select_option("#steps","2")
    expect(status).to_contain_text("Build 1")
    with zipfile.ZipFile(save(1)) as compact:
        assert "ppt/slides/slide7.xml" not in compact.namelist()
        assert b"Can the piping crew start?" in compact.read("ppt/slides/slide2.xml")
        assert all("notesSlides/" not in name for name in compact.namelist())
    assert "Walk the upper branch" not in save(0).read_text()
    p.click("#code")
    p.fill("#source","{")
    expect(status).to_contain_text("invalid deck JSON")
    assert p.locator('[data-output="1"]').is_disabled()
    p.fill("#source",'{"title":"t","brand":"brand.json","slides":[{"kind":"cover","title":"t"}]}')
    expect(status).to_contain_text("a brand file needs the command line")
    assert p.locator('[data-output="1"]').is_disabled()
    p.on("dialog",lambda d:d.accept())
    p.click("#md")
    expect(status).to_contain_text("Slide 1 of 3")
    p.goto((out/"handoff.html").as_uri()+"#2.1")
    p.evaluate("document.fonts.ready")
    g=p.locator("section.active g")
    assert g.count()==5
    before=g.first.bounding_box()
    p.keyboard.press("ArrowRight")
    expect(g.nth(1)).to_have_attribute("aria-hidden","false")
    assert before==g.first.bounding_box()
    p.keyboard.press("ArrowLeft")
    expect(g.nth(1)).to_have_attribute("aria-hidden","true")
    p.keyboard.press("n")
    expect(p.locator("aside")).to_contain_text("Walk the upper")
    p.keyboard.press("Escape")
    p.keyboard.press("End")
    expect(p.locator("#counter")).to_have_text("6 / 6")
    p.keyboard.press("Home")
    p.keyboard.press("o")
    expect(p.locator("dialog")).to_be_visible()
    p.keyboard.press("Escape")
    p.emulate_media(reduced_motion="reduce")
    p.keyboard.press("ArrowRight")
    assert p.locator("section.active").evaluate("e=>getComputedStyle(e).animationName")=="none"
    p.set_viewport_size({"width":375,"height":800})
    assert p.evaluate("document.documentElement.scrollWidth <= innerWidth")
    assert not external and not errors,(external,errors)
    print(engine,"offline export, compact slides, notes, edits, errors, reversibility, slide index and reduced motion passed")
    browser.close()
