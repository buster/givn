#!/bin/sh
# Print the newest release tag. A stable tag ranks above a prerelease of the
# same core version, so v1.0.0 is newer than v1.0.0-rc.1 even though Git's
# version sort orders the prerelease first.
#
# Run from the repository root.

set -eu

git tag --list 'v[0-9]*.[0-9]*.[0-9]*' --sort=-version:refname |
    awk '
        {
            core = $0
            sub(/-.*/, "", core)
            if ($0 !~ /-/) stable[core] = 1
            tags[++count] = $0
        }
        END {
            for (i = 1; i <= count; i++) {
                tag = tags[i]
                core = tag
                sub(/-.*/, "", core)
                if (tag ~ /-/ && stable[core]) continue
                print tag
                exit
            }
        }'
