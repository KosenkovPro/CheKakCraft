"""Render the deterministic catalog artwork once, outside the UI thread."""
import base64
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
out = root / 'ui' / 'covers'
out.mkdir(exist_ok=True)
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='msedge')
    page = browser.new_page()
    page.add_script_tag(path=root / "scripts" / "art.js")
    for key in ['hero', 0, 1, 2, 3, 4, 5]:
        url = page.evaluate("""k=>{
            const c=document.createElement('canvas')
            c.dataset.k=k
            if(k==='hero')lake(c)
            else paint(c)
            return c.toDataURL('image/webp',0.94)
        }""", key)
        assert url.startswith('data:image/webp;base64,')
        (out / f'{key}.webp').write_bytes(base64.b64decode(url.split(',', 1)[1]))
    browser.close()
