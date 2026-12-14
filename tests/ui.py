"""Run from the repository root with Python Playwright and Edge."""
from pathlib import Path
from playwright.sync_api import sync_playwright, expect
import json

root = Path("ui")
catalog = json.loads((root / "catalog.json").read_text(encoding="utf-8"))
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="msedge")
    page = browser.new_page(viewport={"width": 1360, "height": 870},color_scheme="dark",locale="ru-RU")
    errors = []
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.add_init_script("""window.__TAURI__={
      event:{listen: async()=>{}},
      core:{invoke:async(cmd,args)=> {
        if(cmd==='inventory') return {local:window.owned||{},external:{firefox:'145.0'},root:'Test',preferences:window.prefs||{},cache:window.prefs?.folder||'Cache'}
        if(cmd==='set_downloads'){
          window.prefs??={}
          if(args.action==='sources')window.prefs.sources=args.enabled
          else window.prefs.folder=args.action==='pick'?'Packages':null
          return true
        }
        if(cmd==='cached_packages')return ['wordcraft']
        if(cmd==='get_source')return 'Sources/wordcraft/wordcraft-v0.21.0.zip'
        if(cmd==='jobs') return window.testJobs||[]
        if(cmd==='manage'){
          if(args.action==='install')window.owned={[args.id]:{current:{tag:'v1.0'}}}
          if(args.action==='auto')window.owned[args.id].auto=args.enabled
          return 'OK'
        }
        if(cmd==='ollama_models') throw 'Локальный сервер Ollama недоступен'
        if(cmd==='local_models') return [{name:'<test>.gguf',size:1048576}]
        window.lastCommand=cmd
      }}
    }""")
    page.route("https://test.local/**", lambda route: route.fulfill(
        path=root / route.request.url.removeprefix("https://test.local/")))
    page.goto("https://test.local/index.html")
    links = page.locator('.card a[data-cmd="github"]')
    expect(links).to_have_count(len(catalog["apps"]))
    assert set(links.evaluate_all("els=>els.map(el=>el.href)")) == {
        "https://github.com/" + a["github"] for a in catalog["apps"]}
    licenses = page.locator('.card a[data-cmd="license"]')
    assert sorted(licenses.evaluate_all("els=>els.map(el=>el.href)")) == sorted(
        a['licenseUrl'] for a in catalog['apps'])
    page.wait_for_function("document.querySelector('.hero .pic')?.naturalWidth===2400 && [...document.querySelectorAll('.card .pic')].every(i=>i.naturalWidth===1200)")
    page.screenshot(path="docs/screenshots/home.png")
    page.locator('.hero').click()
    page.locator('#role').select_option('1')
    page.locator('#level').select_option('1')
    expect(page.locator('dialog:first-of-type input')).to_have_count(1)
    page.locator('#level').select_option('3')
    page.screenshot(path="docs/screenshots/professions.png")
    page.keyboard.press("Escape")
    page.locator('[data-detail="wordcraft"] h3').click()
    expect(page.locator('dialog:first-of-type .compare')).to_have_count(3)
    page.screenshot(path="docs/screenshots/application.png")
    page.keyboard.press("Escape")
    licenses.first.click()
    assert page.evaluate("window.lastCommand") == "visit"
    page.locator(".hero").click()
    expect(page.locator("dialog:first-of-type input:checked")).to_have_count(3)
    page.locator("dialog:first-of-type input").first.uncheck()
    expect(page.locator("dialog:first-of-type input:checked")).to_have_count(2)
    page.keyboard.press("Escape")
    for term, name in [("MobaXterm","MyXterm"),("DaVinci Resolve","FilmCraft"),
                       ("Excel","GridCraft"),("Thron","Throne"),("FlameShoot","Flameshot"),
                       ("keepass","KeePassXC"),("телеграм","Telegram Desktop")]:
        page.locator("input[type=search]").fill(term)
        expect(page.locator(".card h3").first).to_have_text(name)
    page.locator("#license").select_option("Apache-2.0")
    expect(page.locator(".card")).to_have_count(0)
    page.locator('[data-page="category_office"]').click()
    expect(page.locator(".card")).to_have_count(6)
    page.locator('[data-page="category_ai"]').click()
    expect(page.locator(".card")).to_have_count(4)
    expect(page.locator('#inventory')).to_contain_text('Локальный сервер Ollama недоступен')
    expect(page.locator('#inventory')).to_contain_text('<test>.gguf')
    page.locator('input[type=radio]').check()
    page.locator('[data-cmd="refresh-models"]').click()
    expect(page.locator('input[type=radio]')).to_be_checked()
    page.locator('[data-page="category_remote"]').click()
    expect(page.locator('[data-detail="remmina"]')).to_contain_text("WSLg")
    page.locator('[data-detail="remmina"] h3').click()
    expect(page.locator("dialog:first-of-type")).to_contain_text("Установить через WSLg")
    page.keyboard.press("Escape")
    page.locator('[data-page="category_development"]').click()
    page.locator('[data-detail="neovim"] h3').click()
    page.locator('dialog:first-of-type [data-manage="install"]').click()
    expect(page.locator('dialog:first-of-type')).to_contain_text("Установлено · v1.0")
    page.keyboard.press("Escape")
    expect(page.locator('#results')).to_contain_text("145.0")
    page.locator('#results [data-manage="auto"]').click()
    expect(page.locator('#results [data-manage="auto"]')).to_contain_text("Вкл")
    page.locator('[data-page="updates"]').click()
    expect(page.locator('[data-library="check"]')).to_be_visible()
    page.locator('[data-library="check"]').click()
    expect(page.locator('[data-library="check"]')).to_be_enabled()
    page.locator('[data-page="downloads"]').click()
    expect(page.locator('#parallel option')).to_have_count(16)
    expect(page.locator('#source-choice')).not_to_be_checked()
    page.locator('[data-pref="pick"]').click()
    expect(page.locator('#results')).to_contain_text('Packages')
    page.locator('#source-choice').check()
    expect(page.locator('#source-choice')).to_be_checked()
    page.locator('#found-files summary').click()
    page.locator('#found-files [data-detail="wordcraft"]').click()
    page.locator('dialog:first-of-type [data-source-id]').click()
    expect(page.locator('dialog:first-of-type')).to_contain_text('wordcraft-v0.21.0.zip')
    page.keyboard.press('Escape')
    page.locator('#source-choice').uncheck()
    page.locator('[data-pref="default"]').click()
    expect(page.locator('#results')).to_contain_text('Cache')
    page.emulate_media(color_scheme="light")
    page.locator('[data-page="home"]').click()
    page.wait_for_function("document.body.classList.contains('light')")
    page.wait_for_function("document.querySelector('.hero .pic')?.naturalWidth===2400 && [...document.querySelectorAll('.card .pic')].every(i=>i.naturalWidth===1200)")
    page.screenshot(path="docs/screenshots/light.png")
    page.add_init_script("window.owned={wordcraft:{current:{tag:'v1.0'}}}")
    page.reload()
    expect(page.locator('.card[data-detail="wordcraft"] [data-manage="launch"]')).to_be_visible()
    page.locator('[data-page="library"]').click()
    expect(page.locator('#results')).to_contain_text("В библиотеке · 1")
    assert page.evaluate("""async()=>{
        const row=document.querySelector('.library-row')
        await refreshInventory()
        return !!row && row.isConnected
    }""")
    page.locator('[data-page="downloads"]').click()
    page.evaluate("""window.testJobs=['wordcraft','rclone'].map(id=>({id,state:'done',bytes:100,total:100,path:id}))""")
    expect(page.locator('#transfers')).to_contain_text('История · 2')
    assert page.evaluate("""async()=>{
        const row=document.querySelector('#transfers .panel')
        await pollJobs()
        return !!row && row.isConnected
    }""")
    footer = page.locator('footer')
    expect(footer).to_contain_text('Загрузки · 0')
    expect(footer.locator('progress')).to_have_count(0)
    page.evaluate("window.testJobs.push({id:'neovim',state:'running',active:true,bytes:5,total:20})")
    expect(footer).to_contain_text('Загрузки · 1')
    expect(footer.locator('progress')).to_have_attribute('max','20')
    page.evaluate("window.testJobs[2].state='paused'")
    expect(footer).to_contain_text('На паузе · 1')
    expect(footer).to_contain_text('Загрузки · 0')
    page.evaluate("window.testJobs=[]")
    expect(page.locator('#transfers')).not_to_contain_text('История')
    assert not errors, errors
    browser.close()
    print("UI checks passed")
