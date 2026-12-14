"""Run after cargo build --target x86_64-pc-windows-msvc."""
import json
import subprocess
from pathlib import Path

binary = Path("target/x86_64-pc-windows-msvc/debug/chekakcraft-mcp.exe")
calls = [
    ("initialize", {"protocolVersion": "2025-11-25","capabilities":{}, "clientInfo":{"name":"check","version":"1"}}),
    ("notifications/initialized", {}),
    ("tools/list", {}),
    ("tools/call", {"name":"search_apps","arguments":{"query":"Excel"}}),
    ("tools/call", {"name":"plan_profession","arguments":{"profession":"видеомонтажер"}}),
    ("tools/call", {"name":"install_app","arguments":{"id":"unknown-id"}}),
    ("tools/call", {"name":"get_app","arguments":{"id":"screentogif"}}),
    ("tools/call", {"name":"install_app","arguments":{"id":"soundcraft","enabled":True}}),
    ("tools/call", {"name":"list_installed","arguments":{}}),
    ("tools/call", {"name":"get_app","arguments":{"id":"gridcraft","language":"en"}}),
]
languages = json.loads(Path("ui/locales/languages.json").read_text(encoding="utf-8"))
offset = len(calls)
for code in languages:
    for name,args in [("get_app",{}),("get_app",{"id":"files"}),("list_professions",{}),("get_app",{"id":"unknown-id"})]:
        calls.append(("tools/call", {"name":name,"arguments":{"language":code,**args}}))
messages=[]
for i,(method,params) in enumerate(calls):
    req={"jsonrpc":"2.0","method":method,"params":params}
    if not method.startswith("notifications/"):
        req["id"]=i
    messages.append(json.dumps(req))
result=subprocess.run([binary],input="\n".join(messages)+"\n",text=True,encoding="utf-8",capture_output=True,check=True,timeout=25)
rows = [json.loads(s) for s in result.stdout.splitlines()]
assert len(rows)==len(calls)-1
answers={r["id"]:r["result"] for r in rows}
def payload(i):
    return json.loads(answers[i]["content"][0]["text"])
assert answers[0]["protocolVersion"]=="2025-11-25"
assert len(answers[2]["tools"])>=7
assert payload(3)[0]["id"]=="gridcraft"
assert payload(4)["level"]=="Senior" and len(payload(4)["apps"])==3
assert answers[5]["isError"] and answers[7]["isError"]
assert payload(9)["description"]=="Spreadsheets"
assert payload(6)["license"]=="MS-PL"
assert "managed" in payload(8)
for index,code in enumerate(languages):
    directory = Path("ui/locales") / code
    labels = json.loads((directory / "messages.json").read_text(encoding="utf-8"))
    catalog = json.loads((directory / "catalog.json").read_text(encoding="utf-8"))
    start = offset + 4*index
    assert answers[start]["content"][0]["text"] == labels["requiredValue"]+" · id",code
    assert payload(start+1)["description"] == catalog["app_files"],code
    assert payload(start+2)[0]["name"] == catalog["profession_editor"],code
    assert answers[start+3]["content"][0]["text"] == labels["unknown_application"],code
print("MCP stdio checks passed",len(languages),"languages")
