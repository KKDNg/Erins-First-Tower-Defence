---
name: ship
description: Commit, push and check the online builds for EFTD after any change to the game. Use after every prompt that changes the game, and for syncing the owner's PC.
---

# Ship a change

1. Commit (never commit secrets):
   ```
   git add -A <paths>
   git -c user.name="EFTD dev" -c user.email="dev@localhost" commit -q -m "<what changed>

   Co-Authored-By: Claude <noreply@anthropic.com>"
   ```
   Add the session's attribution lines if the system gives them.
2. Push: `git fetch -q && git rebase -q origin/main && timeout 60 git -c push.negotiate=true push -q origin main`
   The "repository moved" notice is harmless.
3. Wait about 50 s, then `gh run list -R KKDNg/erins-first-tower-defence -L 3`.
   - Rust or data changes trigger "Build web game", which commits new .wasm files: `git pull -q --rebase origin main` afterwards.
   - "Publish to GitHub Pages" failing with "No artifacts named github-pages" is GitHub's side: `gh run rerun <id> -R KKDNg/erins-first-tower-defence`.
   - For any other failure, read only the end of the log: `gh run view <id> -R KKDNg/erins-first-tower-defence --log-failed | tail -20`.
4. Tell the owner it's pushed (or "nothing to push").

## Addresses
- Redesign: https://kkdng.github.io/Erins-First-Tower-Defence/v2/
- Old live game: https://kkdng.github.io/Erins-First-Tower-Defence/

## Sync the owner's PC (only when asked)
1. `H=$(git rev-parse --short HEAD); git bundle create /mnt/user-data/outputs/btd1-$H.bundle main`
2. Send it with SendUserFile (attach) to get a file id, then `device_commit_files` to `D:\Software\Repos\btd1-$H.bundle`.
3. On the PC (device_bash): `cd "$HOME/mnt/Repos/BTD1--Cats" && rm -f .git/index.lock; git fetch -q ../btd1-$H.bundle main:refs/remotes/bundle/main && git merge --ff-only -q bundle/main`
4. Note the synced commit in the roadmap.
