"""Run locally with Python cryptography. Keep the signing key outside both repositories."""
from pathlib import Path
import json,sys,os
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat, PrivateFormat, NoEncryption

keyfile=Path.home()/'.chekakcraft-catalog.ed25519'
pub=Path('src/catalog.pub')
if not keyfile.exists():
    if pub.exists() or '--init' not in sys.argv: raise SystemExit('Missing catalog signing key')
    key=Ed25519PrivateKey.generate()
    with os.fdopen(os.open(keyfile,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600),'wb') as f:
        f.write(key.private_bytes(Encoding.Raw,PrivateFormat.Raw,NoEncryption()))
    pub.write_bytes(key.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw))
key=Ed25519PrivateKey.from_private_bytes(keyfile.read_bytes())
if pub.read_bytes()!=key.public_key().public_bytes(Encoding.Raw,PublicFormat.Raw): raise SystemExit('Wrong signing key')
catalog=Path('ui/catalog.json').read_bytes().replace(b'\r\n',b'\n')
repo=Path('../CheKakCraftCatalog')
json.loads(catalog)
(repo/'catalog.json').write_bytes(catalog)
(repo/'catalog.sig').write_bytes(key.sign(catalog))
(repo/'.gitattributes').write_text('catalog.json text eol=lf\ncatalog.sig binary\n',encoding='ascii')
