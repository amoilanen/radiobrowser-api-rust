#!/usr/bin/env bash
set -euo pipefail

UPSTREAM="https://gitlab.com/radiobrowser/radiobrowser-api-rust.git"
DEFAULT_BRANCH="master"

# Add upstream remote if not already present
if ! git remote get-url upstream &>/dev/null; then
  git remote add upstream "$UPSTREAM"
fi

git fetch upstream

# Update the default branch
git checkout "$DEFAULT_BRANCH"
git merge upstream/"$DEFAULT_BRANCH" --ff-only
git push origin "$DEFAULT_BRANCH"

# Sync all tags
git fetch upstream --tags
git push origin --tags

echo "Mirror synced successfully from $UPSTREAM"
