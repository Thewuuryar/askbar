---
id: settings/providers
title: Providers & models
summary: Where answers come from (providers and their accounts) and which models people can pick.
keywords: [providers, models, accounts, Claude, ChatGPT, catalog, CLIProxyAPI]
settings: [providers]
---

# Providers & models

Where answers come from, and which models people can pick. A provider is an upstream source of model output; this page holds the providers you have set up and the list of models that people can use, which you choose from the models your providers offer. The accounts section covers the Claude and ChatGPT accounts that CLIProxyAPI signs in to. How CLIProxyAPI runs is in the [guide](../../guide.md#cliproxyapi-and-other-subscription-proxies); the meaning of *provider* is in the [glossary](../../architecture.md#glossary).

## Providers

The services Tetera gets answers from. Add a provider, check that it works, and set what it costs per million tokens. Leave the cost empty if you do not know it: cost then shows as unknown, not as zero.

## Claude and ChatGPT accounts

Use a Claude or ChatGPT subscription as a provider. The CPA provider answers once an account is connected.

## Models people can use

The list of models people can pick. It applies to every user and client, and a message that names no model uses the default.

## Model for each job

There are six roles: chat, writer, worker, planner, judge and decider. Each uses the one approved model pinned to it. Web search writes its queries as the worker and its answer as the writer; research uses the worker for the researchers, the writer for the report and the judge for the review. Pick a model from the approved list, set its weight (a whole number of one or more) and press Save, or press Clear to remove the pin. A role with no model shows "Needs a model", a request for it is refused, and its tokens count against the same budget as every other reply. The weight is stored for choosing among several models later; for now the gateway uses a role's single model whatever the weight. If a pinned model stops being approved, the page marks it Not approved and the gateway is not given the pin. The same pins are set through the admin API route `/api/admin/v1/roles/{role}`, which takes a role word and still accepts the old job names (`chat.manual`, `search.query`, `search.writer`, `research.researcher`, `research.writer`, `judge.review`) as aliases. Older installs had one pin per job, and the jobs are now six roles: when two old jobs became the same role and pointed at different models, both pins were dropped and that role needs a model chosen again (a pin that was never set looks the same). Two old jobs that pointed at the same model keep it. A web search needs the worker and the writer pinned; what people see is in the [guide](../../guide.md#searching-the-web). Put the judge on a provider other than the worker's if you can; this is a hint and nothing is enforced, and there is no backup pin in this version.
