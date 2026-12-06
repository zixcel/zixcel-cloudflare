# Cloudflare site deployment token rotation

This document records a proposed migration, not a completed or authorized live operation. It covers the public site deployments only; it does not authorize clearing unrelated Cloudflare tokens or GitHub secrets.

## Bootstrap credential

Create a short-lived account-owned API token with **Account → Account API Tokens → Edit** (API: `Account API Tokens Write`) scoped to account `0655772369a7b3425e3398313a36521b`. Select an expiry and, where the execution host has a stable public address, a client IP restriction. This is a high-impact credential: token-management permissions can affect account API tokens. Disable it as soon as provisioning is finished. Do not add account-wide Workers write, DNS write, or user-token administration merely to provision credentials. Creation must be done by an account member with the appropriate provisioning authority; selectable child permissions depend on Cloudflare's effective authorization and must be verified.

Do not paste any token into chat, a workflow, source control, terminal history, process arguments, logs, or a persistent file. A reviewed local secret-input and provisioning implementation remains to be completed; until then, do not transfer the bootstrap credential into this workspace.

## Deployment token targets

| Repository | Worker | Zone | GitHub Environment |
| --- | --- | --- | --- |
| incusjp/incus-japan-site | incus-japan-site | incus.jp | site-production-incus-japan |
| vpremises/vpremises-site | vpremises-site | vpremises.com | site-production-vpremises |
| crowsi-net/crowsi-site | crowsi-site | crowsi.org | site-production-crowsi |
| zixcel/zixcel-site | zixcel-site | zixcel.com | site-production-zixcel |
| constillo/constillo-site | constillo-site | constillo.com | site-production-constillo |
| neo-erp/nerp-site | nerp-site | nerp.jp | site-production-nerp |
| nuxtjp/website | nuxtjp-website | nuxt.jp | site-production-nuxtjp |
| semantic-language/semantic-language-site | semantic-language-site | taiper.org | site-production-semantic-language |
| tparty/taiper-site | taiper-site | taiper.org | site-production-taiper |
| coela-oss/portfolio | coela-site | coela.org | site-production-coela |
| hathq/ihat-docs-site | ihat-docs-site | ihat.online | site-production-ihat-docs |
| hathq/ihat-docs-site | hatter-site | ihat.online | site-production-hatter |

Each Environment currently contains `CLOUDFLARE_DEPLOY_TOKEN`. GitHub cannot disclose its value, so an overwrite cannot be undone by reading the old secret back. Do not assume tokens that share a value or revoke a token without checking every dependent integration. Do not delete all account tokens or all repository secrets.

Target one account-owned deployment token per Worker, with the individual Worker `Editor` role and its own zone's `Zone Read` and `DNS Read` permissions. The existing deployment also reads Worker deployment metadata, exposure state, custom domain bindings, and zone DNS; test each endpoint with a pilot token. Cloudflare documents that custom domains do not yet support per-Worker roles, so the smallest required metadata permission and the API representation of an individual Worker policy need live confirmation. Stop on denial; do not automatically grant product-wide edit or zone write. The site release should not modify custom-domain routes or DNS.

## Migration and acceptance

1. Inventory token names, IDs, scopes, and dependencies without revealing credentials; the bootstrap authorization might not cover unrelated token types or integrations, so treat inventory as incomplete until verified.
2. Implement and test a maintainable, credential-safe provisioning path. Validate its policy encoding against Cloudflare permission groups and resource scopes, starting with a single pilot. A one-time secret returned by the API must be passed directly to the intended GitHub Environment; never print or persist it. GitHub API errors must not expose it. Plan recovery for a token created but not registered, and verify policy and token state without outputting its secret.
3. Validate the pilot's effective read access and actual deployment capability. An active token, successful provisioning call, or successful secret upload is not proof of deploy access. Avoid changing production until the main-release migration is ready.
4. Repeat for the remaining targets, then switch the Environment's `CLOUDFLARE_DEPLOY_TOKEN` to the validated new token. Preserve the prior token until the replacement has completed an observed main deployment and readback.
5. Only retire identified old tokens and obsolete secrets after all their consumers are migrated. Separately reconcile Environment branch restrictions, required reviewers, deployment flags and the legacy tag path. Rollback proceeds by a new main commit and verified redeployment.

References: [Create tokens via API](https://developers.cloudflare.com/fundamentals/api/how-to/create-via-api/), [account-owned tokens](https://developers.cloudflare.com/fundamentals/api/get-started/account-owned-tokens/), [Workers permissions](https://developers.cloudflare.com/workers/authorization/workers/).
