# Preparing public source

`Tooling/prepare_publication.py SOURCE NEW_DESTINATION` creates an independent
repository with sanitized branch and tag history. It leaves the source intact.
The destination must not exist. Source working changes must be committed first.

Project author, committer and tagger identities become `Vibe IRIX contributors
<contributors@example.invalid>`. Author names and email addresses found in the
source history are removed from UTF-8 file contents and commit messages as well.
An optional `--identity-file /private/path/identifiers.json` accepts a JSON array
of additional identifiers, such as a workstation login. Keep this file outside
tracked source. Required third-party license credits must be retained.

This export preserves branches, tags, commit ancestry and dates, but changes
commit hashes and removes tag signatures invalidated by the rewrite. It does
not copy old objects, reflogs, remotes, stashes or backup refs. Only publish from
the new copy. The old source and any existing clones still contain old history.

Run the audit again after integrating source changes:

```sh
python3 Tooling/audit_publication.py --identity-file /private/path/identifiers.json
./full_build.sh --check
./full_build.sh
```

The audit scans reachable/reflog history, the working tree and local Git config
for credential patterns, non-neutral Git identities and supplied identifiers.
It reports locations without printing matched values. It does not prove the
absence of arbitrary personal information. Review screenshots and other binary
media separately; the sanitizer deliberately leaves binary payloads untouched.

Source publication and installable release signing are separate. APK builds
currently use a local Android development key. Configure private release signing
before distributing production Android releases; never commit signing keys.
