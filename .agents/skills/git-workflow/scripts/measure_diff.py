#!/usr/bin/env python3
"""Read-only staged/PR diff sizing. Requires Python 3 and Git; emits JSON."""

import argparse
import json
import subprocess
import sys


def git(repo, *args):
    result = subprocess.run(['git', '-C', repo, *args], capture_output=True)
    if result.returncode:
        raise ValueError(result.stderr.decode('utf-8', 'replace').strip() or 'Git command failed')
    return result.stdout


def resolve(repo, ref):
    return git(repo, 'rev-parse', '--verify', '--end-of-options', ref + '^{commit}').decode().strip()


def summarize(files):
    additions = sum(f['additions'] or 0 for f in files)
    deletions = sum(f['deletions'] or 0 for f in files)
    return {'files': len(files), 'additions': additions, 'deletions': deletions,
            'changed_lines': additions + deletions,
            'binary_files': sum(f['binary'] for f in files)}


def positive(value):
    number = int(value)
    if number < 1:
        raise argparse.ArgumentTypeError('must be a positive integer')
    return number


def measure(args):
    common = ['diff', '--no-ext-diff', '--no-textconv', '--no-renames', '--no-relative', '--numstat', '-z']
    if args.staged:
        if git(args.repo, 'ls-files', '--unmerged', '-z', '--', ':/'):
            raise ValueError('Unresolved index conflicts; resolve them before sizing a commit')
        comparison = {'mode': 'staged'}
        data = git(args.repo, *common, '--cached', '--')
        target_lines, target_files, max_lines, max_files = 200, 10, 400, 15
    else:
        base = resolve(args.repo, args.base)
        head = resolve(args.repo, args.head or 'HEAD')
        bases = git(args.repo, 'merge-base', '--all', base, head).decode().splitlines()
        if len(bases) != 1:
            raise ValueError('Expected one merge base; inspect shallow or unrelated/ambiguous history')
        comparison = {'mode': 'pr', 'base': base, 'head': head, 'merge_base': bases[0]}
        data = git(args.repo, *common, bases[0], head, '--')
        target_lines, target_files, max_lines, max_files = 400, 20, 800, 30

    mechanical = set(args.mechanical)
    files = []
    for record in data.split(b'\0'):
        if not record:
            continue
        added, deleted, raw_path = record.split(b'\t', 2)
        binary = added == b'-' or deleted == b'-'
        path = raw_path.decode('utf-8', 'surrogateescape')
        files.append({'path': path, 'additions': None if binary else int(added),
                      'deletions': None if binary else int(deleted), 'binary': binary,
                      'mechanical': path in mechanical})
    unknown = mechanical - {f['path'] for f in files}
    if unknown:
        raise ValueError('Mechanical paths absent from diff: ' + ', '.join(sorted(unknown)))

    raw = summarize(files)
    review = summarize([f for f in files if not f['mechanical']])
    limits = {'target_lines': target_lines, 'target_files': target_files,
              'max_lines': args.max_lines or max_lines, 'max_files': args.max_files or max_files}
    exceeded = review['changed_lines'] > limits['max_lines'] or review['files'] > limits['max_files']
    if exceeded:
        status, code = 'split-required', 2
    elif raw['binary_files']:
        status, code = 'manual-review', 3
    elif review['changed_lines'] > target_lines or review['files'] > target_files:
        status, code = 'above-target', 0
    else:
        status, code = 'within-target', 0
    return {'comparison': comparison, 'raw': raw, 'review': review, 'limits': limits,
            'mechanical_paths': sorted(mechanical), 'files': files, 'status': status,
            'notes': ['Additions plus deletions; renames counted as deletion/addition.',
                      'Binary line counts are unknown; manual size/content review is required.',
                      'No content or secret scan; staged mode excludes unstaged/untracked files.',
                      'PR mode measures committed changes only; fetch the intended base first.']}, code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', default='.', help='Repository working directory')
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--staged', action='store_true', help='Measure the index for a commit')
    mode.add_argument('--base', help='Fetched PR base ref; compare from its merge base')
    parser.add_argument('--head', help='PR head ref (default HEAD), only with --base')
    parser.add_argument('--mechanical', action='append', default=[], metavar='EXACT_PATH',
                        help='Explicitly justified generated/mechanical path, relative to repo root; repeatable')
    parser.add_argument('--max-lines', type=positive, help='Repository-policy ceiling override')
    parser.add_argument('--max-files', type=positive, help='Repository-policy ceiling override')
    args = parser.parse_args()
    if args.staged and args.head:
        parser.error('--head requires --base')
    try:
        result, code = measure(args)
    except (ValueError, OSError) as error:
        result, code = {'error': str(error)}, 1
    print(json.dumps(result, indent=2, ensure_ascii=True))
    return code


if __name__ == '__main__':
    sys.exit(main())
