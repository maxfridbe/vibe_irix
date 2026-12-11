#!/usr/bin/env python3
"""Export sanitized branches/tags to a NEW local repository, leaving the source intact.

Normalizes project commit identities and removes specified personal identifiers
from UTF-8 text, commit messages, ref names and paths. Third-party license credits
remain intact. Binary content requires separate visual/manual review. The new
repository has no remote, old reflogs, backup refs, or original Git objects.
"""
import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile

from audit_publication import PUBLIC_IDENTITY, audit


def git(root, *args, **kwargs):
    return subprocess.check_output(['git', '-C', str(root), *args], **kwargs)


def identity_terms(source):
    """Collect repository author/committer names and emails without printing them."""
    data = git(source, 'log', '--all', '--format=%an%n%ae%n%cn%n%ce').decode()
    public = {'Vibe IRIX contributors', 'contributors@example.invalid'}
    return sorted({line for line in data.splitlines() if line and line not in public})


def redact(data, terms):
    # Never byte-replace images, fonts, archives or executables.
    if b'\0' in data:
        return data
    try:
        data.decode('utf-8')
    except UnicodeDecodeError:
        return data
    for term in sorted(terms, key=len, reverse=True):
        data = re.sub(rb'(?<![A-Za-z0-9_])'+re.escape(term.encode())+rb'(?![A-Za-z0-9_])',
                      b'contributor', data, flags=re.I)
    return data


def sanitize_stream(source, destination, terms):
    """Respect fast-export's length-delimited binary records."""
    while line := source.readline():
        if line.startswith(b'data '):
            size = int(line[5:])
            data = source.read(size)
            if len(data) != size:
                raise ValueError('Truncated Git export')
            data = redact(data, terms)
            destination.write(f'data {len(data)}\n'.encode())
            destination.write(data)
        elif re.match(rb'^(author|committer|tagger) ', line):
            match = re.fullmatch(rb'(author|committer|tagger) .* <[^>]*> (.+)\n', line)
            if not match:
                raise ValueError('Unrecognized Git identity record')
            destination.write(match[1]+b' '+PUBLIC_IDENTITY+b' '+match[2]+b'\n')
        else:
            destination.write(redact(line, terms))


def prepare(source, destination, terms=()):
    source, destination = Path(source).resolve(), Path(destination).resolve()
    if destination.exists():
        raise ValueError('Publication destination must not exist')
    if git(source, 'status', '--porcelain').strip():
        raise ValueError('Source repository has uncommitted changes; preserve them before export')
    refs = git(source, 'for-each-ref', '--format=%(refname)', 'refs/heads', 'refs/tags').decode().splitlines()
    if not refs:
        raise ValueError('No branches or tags to export')
    # Export only public branch/tag history, never stash, remote or backup refs.
    terms = sorted(set(identity_terms(source)) | set(terms))
    with tempfile.TemporaryFile() as sanitized:
        exporter = subprocess.Popen(['git', '-C', str(source), 'fast-export',
                                     '--signed-tags=strip', '--tag-of-filtered-object=rewrite', *refs],
                                    stdout=subprocess.PIPE)
        try:
            sanitize_stream(exporter.stdout, sanitized, terms)
        finally:
            exporter.stdout.close()
            if exporter.wait() != 0:
                raise ValueError('Git export failed')
        sanitized.seek(0)
        subprocess.run(['git', 'init', '-q', str(destination)], check=True)
        subprocess.run(['git', '-C', str(destination), 'fast-import', '--quiet'], stdin=sanitized, check=True)
    head = git(source, 'symbolic-ref', 'HEAD').strip()
    git(destination, 'symbolic-ref', 'HEAD', redact(head, terms).decode())
    git(destination, 'reset', '--hard', 'HEAD')
    git(destination, 'config', 'user.name', 'Vibe IRIX contributors')
    git(destination, 'config', 'user.email', 'contributors@example.invalid')
    git(destination, 'fsck', '--full', stderr=subprocess.DEVNULL)
    report = audit(destination, terms)
    if report['findings'] or report['private_files'] or not report['history']['available']:
        raise ValueError('Sanitized copy still has audit findings; do not publish it')
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path)
    parser.add_argument('destination', type=Path)
    parser.add_argument('--identity-file', type=Path, help='Private JSON array of additional identifiers')
    args = parser.parse_args()
    terms = json.loads(args.identity_file.read_text()) if args.identity_file else ()
    report = prepare(args.source, args.destination, terms)
    print(f"Prepared {report['history']['commits']} commits; {report['history']['blobs_scanned']} blobs audited.")
    print('Source unchanged. New copy has no remote. Binary media still requires review.')


if __name__ == '__main__':
    main()
