"""python tools/licenses.py OUT: the licence texts of every library that is compiled in, each text once, with the libraries it is for."""
import json, os, re, subprocess, sys
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
texts = {}
def add(who, path): texts.setdefault(open(path, encoding='utf-8', errors='replace').read().replace('\r\n', '\n').strip(), set()).add(who)
seen = set()
for d in (root, os.path.join(root, 'launcher')):
    meta = json.loads(subprocess.run(['cargo', 'metadata', '--format-version', '1', '--locked', '--filter-platform', 'x86_64-pc-windows-msvc'], cwd=d, capture_output=True, check=True).stdout)
    for p in meta['packages']:
        if not p['source'] or (p['name'], p['version']) in seen: continue
        seen.add((p['name'], p['version'])); who = f"{p['name']} {p['version']} ({p['license']})"; at = os.path.dirname(p['manifest_path'])
        files = [f for f in sorted(os.listdir(at)) if re.match(r'(?i)(license|licence|copying|unlicense|notice)', f) and os.path.isfile(os.path.join(at, f))]
        for f in files: add(who, os.path.join(at, f))
        if not files: texts.setdefault('(Its package has no licence file. By: ' + (', '.join(re.sub(r'\s*<[^>]*>', '', a) for a in p['authors']) or 'see its page') + '. ' + (p['repository'] or '') + ')', set()).add(who)
for who, f in (('Opus 1.5.2', 'third-party/opus-1.5.2/COPYING'), ('libdeflate 1.27', 'third-party/libdeflate-1.27/COPYING'), ("Plus Jakarta Sans, the launcher's face", 'launcher/assets/fonts/OFL.txt')): add(who, os.path.join(root, f))
line = '=' * 100
with open(sys.argv[1], 'w', encoding='utf-8', newline='\n') as o:
    o.write('The libraries compiled into RUM, and their licences. RUM itself: LICENSE (GPL-3.0). Whose work it stands on: CREDITS.md.\n')
    for t, who in sorted(texts.items(), key=lambda x: min(x[1]).lower()): o.write(f"\n{line}\n{', '.join(sorted(who, key=str.lower))}\n{line}\n\n{t}\n")
print(len(seen) + 3, 'libraries,', len(texts), 'texts')
