# Copies on GitLab and Bitbucket

Changes are made on GitHub: <https://github.com/NetworksManager/ord-globalboost>. Two copies follow it:

| Copy | Address |
|---|---|
| GitLab | <https://gitlab.com/globalboost-group/ord-globalboost> |
| Bitbucket | <https://bitbucket.org/globalboost/ord-globalboost> |

After every push to `main` and every new tag, the workflow **Mirror to GitLab and Bitbucket** copies `main` and the tags to both. Push to GitHub only. The files attached to a GitHub release are not copied.

## Set up once

1. **GitLab token.** Avatar > Edit profile > Access tokens. Add a personal access token with the scope `write_repository`.
2. **Bitbucket token.** In the Bitbucket repository: Repository settings > Access tokens. Create one with Repositories: Write.
3. **GitHub secrets.** In the GitHub repository: Settings > Secrets and variables > Actions > New repository secret. Add `GITLAB_MIRROR_TOKEN` and `BITBUCKET_MIRROR_TOKEN`. Paste the tokens only there.
4. **First run.** Actions > Mirror to GitLab and Bitbucket > Run workflow.

If a copy was created with a starter README or `.gitignore`, the run says that it holds other commits and changes nothing. Run it once more with **replace main** ticked. The old `main` is kept there as a branch named `before-github-<date>`.

A copy without a token is skipped, and the run still succeeds. Tokens expire: when a run says it could not read the mirror, make a new token and replace the secret.

## What it never does

It never deletes a branch or tag on a copy, never changes a tag that is already there, and never rewrites `main` except in the run you start with **replace main**. `bash tools/mirror/test/push.sh` tests this against throwaway repositories.
