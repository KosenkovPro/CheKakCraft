"""Run locally with Python Playwright and Edge, no external services."""
from pathlib import Path
import json
import re
from playwright.sync_api import sync_playwright, expect

root = Path("ui")
languages = json.loads((root / "locales/languages.json").read_text(encoding="utf-8"))
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="msedge")
    page = browser.new_page(viewport={"width": 1160, "height": 780},locale="de-DE")
    errors=[]
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.route("https://test.local/**", lambda route: route.fulfill(
        path=root / route.request.url.removeprefix("https://test.local/")))
    page.goto("https://test.local/index.html")
    expect(page.locator("html")).to_have_attribute("lang","de")
    for lang in languages:
        page.locator("#language").click()
        page.locator(f'[data-locale="{lang}"]').click()
        expect(page.locator('html')).to_have_attribute('lang',lang)
        expect(page.locator('#language-panel')).not_to_be_visible()
        expect(page.locator('[data-page="home"]')).to_have_text(json.loads((root/f'locales/{lang}/interface.json').read_text(encoding="utf-8"))["home"])
        expect(page.locator('.card')).to_have_count(112)
        if lang != "ru":
            pattern = r"[ыэъё]" if lang == "uk" else r"[а-яё]"
            text = page.evaluate(r"""() => {
              const samples = [document.querySelector('#shell').innerText]
              for(const label of Object.values(bindings))samples.push(localMessage(label))
              for(const prefix of Object.values(prefixes))samples.push(localMessage(prefix+'v2.0'))
              samples.push(taskMessage({done:true,job:{path:'Cache',sourceError:'В репозитории нет архива тега v2'}}))
              for(const a of apps)samples.push(a.description,a.note||'',a.alternative||'',tr(a.category))
              samples.push(...profiles.map(p=>p.name))
              for(const view of [shelf,updates,transfers,aiPage,favorites,catalog,home]){
                openSection(view)
                samples.push(document.querySelector('#shell').innerText)
              }
              return samples.join('\n')
            }""")
            unexpected = [line for line in text.splitlines() if re.search(pattern,line,re.I)]
            assert not unexpected,(lang,unexpected[:5])
        if lang in ('de','ar','en','zh-Hans'):
            page.screenshot(path=f'target/language-{lang}.png')
        print(lang,flush=True)
    expect(page.locator('html')).to_have_attribute('dir','rtl')
    page.reload()
    expect(page.locator('html')).to_have_attribute('lang','ar')
    page.locator('header input').fill("Excel")
    page.locator('.card[data-detail="gridcraft"] h3').click()
    page.locator('dialog[open] [data-language]').click()
    page.locator('[data-locale="en"]').click()
    expect(page.locator('dialog.full')).to_contain_text("Spreadsheets")
    expect(page.locator('header input')).to_have_value('Excel')
    page.keyboard.press('Escape')
    for query in ['фотошоп','зрщещырщз','photoshp']:
        page.locator('header input').fill(query)
        expect(page.locator('.card[data-detail="photocraft"]')).to_be_visible()
    assert not errors,errors
    browser.close()
