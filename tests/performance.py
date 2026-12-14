"""Local Edge benchmark with a populated library and two finished downloads."""
from pathlib import Path
from statistics import median
from playwright.sync_api import sync_playwright
import json

root = Path("ui")
catalog = json.loads((root / "catalog.json").read_text(encoding="utf-8"))
ids = [a["id"] for a in catalog["apps"] if a["id"] not in ("virtualbox", "files")]
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="msedge")
    page = browser.new_page(viewport={"width": 1360, "height": 870})
    errors = []
    page.on("pageerror", lambda error: errors.append(str(error)))
    page.add_init_script("""const ids = """ + json.dumps(ids) + """;
        const data = Object.fromEntries(ids.map(id=>[id,{current:{tag:"v1.0"}}]))
        window.__TAURI__={core:{invoke:async cmd=>{
            if(cmd==='inventory')return {local:data,external:{},root:'Test'}
            if(cmd==='jobs')return ids.slice(0,2).map(id=>({id,state:'done',bytes:10,total:10}))
            if(cmd==='manage')return 'OK'
            if(['local_models','ollama_models','cached_packages'].includes(cmd))return []
        }}}
    """)
    page.route("https://test.local/**", lambda route: route.fulfill(
        path=root / route.request.url.removeprefix("https://test.local/")))
    page.goto("https://test.local/index.html")
    page.wait_for_selector(".hero")
    page.wait_for_timeout(500)
    results = page.evaluate("""async () => {
        const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
        const measures={}
        const steps={catalog:()=>openSection(catalog),library:()=>openSection(shelf),
            updates:()=>openSection(updates),downloads:()=>openSection(transfers),
            models:()=>openSection(aiPage),home:()=>openSection(home),
            details:()=>detail(appById('soundcraft')),
            search:()=>{dlg.close();search.value='office';render()}}
        for(let i=0;i<5;i++)for(const [key,step] of Object.entries(steps)){
            await frame()
            const start=performance.now()
            step()
            const sync=performance.now()-start
            await frame();await frame()
            ;(measures[key]??=[]).push([sync,performance.now()-start])
        }
        return measures
    }""")
    for name, rows in results.items():
        print(name, *(round(median(series), 1) for series in zip(*rows)))
    assert not errors, errors
    browser.close()
