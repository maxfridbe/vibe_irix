#!/usr/bin/env python3
"""Redacted credential scan of publishable files and every reachable Git blob.

This is a focused pattern scanner, not a guarantee that a repository is safe.
No matched value or Git remote URL is written to output.
"""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
RULES = {
    'telegram-token': rb'(?<![0-9])[0-9]{8,12}:[A-Za-z0-9_-]{30,}',
    'github-token': rb'(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{30,})',
    'aws-access-key': rb'(?:AKIA|ASIA)[0-9A-Z]{16}',
    'private-key': rb'-----BEGIN (?:RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----',
    'credential-in-url': rb'https?://[^\s/:@]+:[^\s/@]{4,}@',
    'assigned-secret': rb'(?i)(?:api[_-]?key|access[_-]?token|auth[_-]?token|client[_-]?secret|password)\s*[=:]\s*[\x22\x27]([A-Za-z0-9_+/.=-]{16,})[\x22\x27]',
}
SKIP = {'Artifacts','.git','.agents','.codex','__pycache__'}
PRIVATE_SUFFIXES = {'.keystore','.jks','.p12','.pfx'}
PUBLIC_IDENTITY = b'Vibe IRIX contributors <contributors@example.invalid>'

def inspect(data, where, private_terms=()):
    hits=[]
    for name, pattern in RULES.items():
        for match in re.finditer(pattern,data):
            hits.append({'location':where,'rule':name,'line':data[:match.start()].count(b'\n')+1})
    for term in private_terms:
        term = term.encode() if isinstance(term, str) else term
        for match in re.finditer(rb'(?<![A-Za-z0-9_])'+re.escape(term)+rb'(?![A-Za-z0-9_])', data, re.I):
            hits.append({'location':where,'rule':'personal-identifier','line':data[:match.start()].count(b'\n')+1})
    return hits

def audit(root=ROOT, private_terms=()):
    hits=[]; count=0; private=[]
    paths=[]
    for directory, dirs, files in os.walk(root):
        dirs[:] = [name for name in dirs if name not in SKIP]
        paths.extend(Path(directory)/name for name in files)
    for path in paths:
        if not path.is_file() or path.is_symlink():continue
        relative=str(path.relative_to(root))
        if path.suffix.lower() in PRIVATE_SUFFIXES or path.name in ('.env','id_rsa','id_ed25519','local.properties'):
            private.append(relative)
        count+=1
        hits.extend(inspect(path.read_bytes(),relative,private_terms))
        hits.extend(inspect(relative.encode(),relative,private_terms))
    history={'available':False,'blobs_scanned':0,'commits':0,'reason':'No readable Git metadata in this workspace'}
    probe=subprocess.run(['git','-C',str(root),'rev-parse','--show-toplevel'],capture_output=True,text=True)
    # Git walks up from an unversioned export to the enclosing checkout.
    if probe.returncode==0 and Path(probe.stdout.rstrip('\n')).resolve()==root.resolve():
        commits=subprocess.run(['git','-C',str(root),'rev-list','--all','--count'],capture_output=True,text=True)
        history.update(available=True,commits=int(commits.stdout or 0),reason='')
        objects=subprocess.check_output(['git','-C',str(root),'rev-list','--objects','--all','--reflog'])
        for line in objects.splitlines():
            parts=line.split(b' ',1)
            if len(parts)==2:
                name=parts[1].decode('utf-8','replace')
                path=Path(name)
                if path.suffix.lower() in PRIVATE_SUFFIXES or path.name in ('.env','id_rsa','id_ed25519','local.properties'):
                    private.append('git-history:'+name)
        ids=sorted({line.split(b' ',1)[0] for line in objects.splitlines()})
        # Batch object reads keep history scanning practical and do not print secret contents.
        process=subprocess.Popen(['git','-C',str(root),'cat-file','--batch'],stdin=subprocess.PIPE,stdout=subprocess.PIPE)
        for oid in ids:
            process.stdin.write(oid+b'\n');process.stdin.flush()
            header=process.stdout.readline().split()
            if len(header)!=3: continue
            size=int(header[2]);data=process.stdout.read(size);process.stdout.read(1)
            if header[1] in (b'blob',b'commit',b'tag'):
                hits.extend(inspect(data,'git:'+oid.decode(),private_terms))
            if header[1] in (b'commit', b'tag'):
                metadata = data.split(b'\n\n', 1)[0]
                for match in re.finditer(rb'^(?:author|committer|tagger) (.+ <[^>]*>) ', metadata, re.M):
                    if match[1] != PUBLIC_IDENTITY:
                        hits.append({'location':'git:'+oid.decode(),'rule':'git-personal-identity','line':metadata[:match.start()].count(b'\n')+1})
            if header[1]==b'blob':history['blobs_scanned']+=1
        process.stdin.close();process.stdout.close();process.wait()
        config=subprocess.check_output(['git','-C',str(root),'config','--local','--list'])
        hits.extend(inspect(config,'git-local-config',private_terms))
    return {'working_files_scanned':count,'findings':hits,'private_files':private,'history':history,
            'limitations':['Pattern scan only; custom credentials may not match.','Generated Artifacts are excluded from publication and source scanning.','Ignoring a file does not remove it from existing commits.']}

if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output',default='Artifacts/logs/publication-audit.json')
    parser.add_argument('--identity-file',type=Path,help='Private JSON array of identifiers to reject; keep outside tracked source')
    args=parser.parse_args()
    terms=json.loads(args.identity_file.read_text()) if args.identity_file else ()
    report=audit(private_terms=terms)
    path=ROOT/args.output;path.parent.mkdir(parents=True,exist_ok=True)
    path.write_text(json.dumps(report,indent=2)+'\n')
    print(f"Scanned {report['working_files_scanned']} working files; {len(report['findings'])} pattern findings; {len(report['private_files'])} private-file candidates.")
    print('Git history: '+('scanned' if report['history']['available'] else 'UNAVAILABLE; history is not cleared for publication.'))
    print(f'Redacted report: {args.output}')
    sys.exit(1 if report['findings'] or report['private_files'] else 0 if report['history']['available'] else 2)
