## Container images

Written by hand; the base images are the ones pinned by digest in the `Dockerfile` and `compose.yaml`.

| Image | Contains | License |
| --- | --- | --- |
| `tetera-bootstrap`, `-server`, `-admin`, `-auditor`, `-model-gateway`, `-alerter`, `-mcp-gateway`, `-egress-proxy` | Debian 12 (`debian:bookworm-slim`) and one Tetera binary. | Debian's packages are each under their own license; the license text of every installed package is under `/usr/share/doc/<package>/copyright` in the image. The Tetera binary is AGPL-3.0-or-later, with the Rust crates above. |
| `tetera-caddy` | [Caddy](https://caddyserver.com) 2 (the official image, with the Caddy binary rebuilt to add the Cloudflare DNS plugin) and [`caddy-dns/cloudflare`](https://github.com/caddy-dns/cloudflare). | Caddy: Apache-2.0. The plugin: MIT. The Go modules in the binary have their own licenses (`caddy build-info` lists them). |
| `python:3.12-slim` (the `dev` profile only) | Python, to run the mock model in `tests/e2e/mock_llm.py`. It is not part of a release or a normal start. | Python Software Foundation License. |
