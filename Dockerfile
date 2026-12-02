# syntax=docker/dockerfile:1@sha256:4edf897a3ffa55b89f906fc8cc78afdb3f1834cc9c7083565e611a8a7d5fe99e
# check=skip=SecretsUsedInArgOrEnv
#
# One target per service:
#   docker build --target server     -t tetera-server .
#   docker build --target bootstrap  -t tetera-bootstrap .
#   docker build --target auditor    -t tetera-auditor .
#   docker build --target model-gateway -t tetera-model-gateway .
#   docker build --target alerter    -t tetera-alerter .
#   docker build --target egress-proxy -t tetera-egress-proxy .
#   docker build --target mcp-gateway -t tetera-mcp-gateway .
#   docker build --target admin      -t tetera-admin  .
#   docker build --target caddy      -t tetera-caddy  .
#   docker build --target cpa        -t tetera-cpa    .
#   docker build --target searxng    -t tetera-searxng .
# A plain `docker build .` builds the last stage, the server.
# The build check SecretsUsedInArgOrEnv is skipped: it flags variable names with TOKEN or SECRET in them,
# and here every one holds a path (AGENTS.md: an environment variable holds a path or an address,
# never a secret).
# Every image is pinned by digest, and the Caddy plugin by version (ADR 0017); the tag beside each
# digest says which release it is (Caddy by its exact version, not the floating `2`). To update one, take the tag's current digest and test the stack.

FROM rust:1-bookworm@sha256:e6f2cff35d0f309acf8433b4f05878ed77092602c5065cc81801177da0bb3a9c AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock ./
# Dependencies first, in a layer of their own: it is rebuilt only when a manifest or Cargo.lock changes,
# not on every source change. Each member gets stub sources; a new workspace member needs its line here.
COPY crates/tetera-proto/Cargo.toml crates/tetera-proto/
COPY crates/tetera-service/Cargo.toml crates/tetera-service/
COPY crates/tetera-audit/Cargo.toml crates/tetera-audit/
COPY services/server/Cargo.toml services/server/
COPY services/admin/Cargo.toml services/admin/
COPY services/cpa-supervisor/Cargo.toml services/cpa-supervisor/
COPY services/bootstrap/Cargo.toml services/bootstrap/
COPY services/auditor/Cargo.toml services/auditor/
COPY services/model-gateway/Cargo.toml services/model-gateway/
COPY services/alerter/Cargo.toml services/alerter/
COPY services/mcp-gateway/Cargo.toml services/mcp-gateway/
COPY services/egress-proxy/Cargo.toml services/egress-proxy/
RUN for d in crates/* services/*; do mkdir -p "$d/src" && touch "$d/src/lib.rs" && echo 'fn main() {}' > "$d/src/main.rs"; done \
 && mkdir crates/tetera-service/examples && echo 'fn main() {}' > crates/tetera-service/examples/sign_approval.rs \
 && cargo build --release --locked -p tetera-server -p tetera-admin -p tetera-cpa-supervisor -p tetera-bootstrap -p tetera-auditor -p tetera-model-gateway -p tetera-alerter -p tetera-egress-proxy -p tetera-mcp-gateway \
 && rm -rf crates/*/src crates/tetera-service/examples services/*/src target/release/.fingerprint/tetera-*
# The real sources. Removing the members' fingerprints above makes cargo rebuild them, whatever the
# copied files' timestamps.
COPY crates crates
COPY services services
COPY docs/reference docs/reference
# The desktop client is its own workspace (clients/desktop) and is not part of any image.
RUN cargo build --release --locked -p tetera-server -p tetera-admin -p tetera-cpa-supervisor -p tetera-bootstrap -p tetera-auditor -p tetera-model-gateway -p tetera-alerter -p tetera-egress-proxy -p tetera-mcp-gateway

# --------------------------------------------------------------- bootstrap
# Creates the per-link tokens and exits (ADR 0049). Runs as root with CHOWN as its only capability, no
# network, and mounts the credential volumes only. No user is made: it must own a directory it writes
# to, then give it to the service that reads it.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS bootstrap
RUN mkdir /server-token /admin-token /auditor-token /model-gateway-token /alerter-token /egress-proxy-token /mcp-gateway-token
COPY --from=build /src/target/release/tetera-bootstrap /usr/local/bin/tetera-bootstrap
ENTRYPOINT ["tetera-bootstrap"]

# ------------------------------------------------------------------ admin
# The admin service: the admin site and its own database. No TCP port: it listens on a unix
# socket that only Caddy is given. Runs as uid 10001.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS admin
RUN groupadd --system --gid 10001 tetera-admin && useradd --system --uid 10001 --gid 10001 --home-dir /admin-data --shell /usr/sbin/nologin tetera-admin \
 && mkdir /admin-data /admin-secrets /admin-token /cpa-config /caddy-secrets /run/admin /caddy-run /backup \
 && chown tetera-admin:tetera-admin /admin-data /admin-secrets /admin-token /cpa-config /caddy-secrets /run/admin /caddy-run /backup \
 && chmod 700 /admin-secrets \
 && chmod 770 /caddy-run
COPY --from=build /src/target/release/tetera-admin /usr/local/bin/tetera-admin
USER tetera-admin
ENV TETERA_ADMIN_DATA_DIR=/admin-data \
    TETERA_ADMIN_SECRETS_DIR=/admin-secrets \
    TETERA_ADMIN_SOCKET=/run/admin/admin.sock \
    TETERA_ADMIN_TOKEN_DIR=/admin-token \
    TETERA_CPA_CONFIG_DIR=/cpa-config \
    TETERA_CADDY_SOCKET=/caddy-run/admin.sock \
    TETERA_CADDY_SECRETS_DIR=/caddy-secrets \
    TETERA_BACKUP_DIR=/backup
VOLUME /admin-data /admin-secrets /backup
# Healthy when the admin socket answers; there is no port to probe.
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-admin", "healthcheck"]
ENTRYPOINT ["tetera-admin"]

# ------------------------------------------------------------------ caddy
# Caddy with the Cloudflare DNS plugin, used to get certificates without opening port 80/443.
# The builder and the runtime image are the same Caddy version, v2.11.9, each pinned by tag and digest; the plugin is pinned to a release.
# golang.org/x/net is raised to 0.62.0, which fixes CVE-2026-78661 (a denial of service in its HTML parser) that Trivy found in the
# 0.60.0 this Caddy release builds with (its go.mod, checked for v2.11.9, the latest release). Drop the --replace once a Caddy release has x/net 0.62.0 or later.
FROM caddy:2.11.9-builder@sha256:f9beaa5ddbe7df6f26ebbcf9cbf44e05a1917b9bba464f0c3229038d7e2e6e13 AS caddy-build
RUN xcaddy build --with github.com/caddy-dns/cloudflare@v0.2.4 --replace golang.org/x/net=golang.org/x/net@v0.62.0

FROM caddy:2.11.9@sha256:4851e54a46b206517c574821bb5cc67f170d2156041e9fbc4c9193b45e84a75b AS caddy
# The image's Alpine 3.24.4 ships OpenSSL 3.5.9-r0 with CVE-2026-124709 (Trivy, HIGH); Alpine has 3.5.9-r2. It also ships BusyBox
# 1.37.0-r31 with CVE-2026-140044 (Trivy, HIGH, three findings); Alpine has 1.37.0-r32. Drop each once a Caddy image has it.
RUN apk upgrade --no-cache libcrypto3 libssl3 busybox busybox-binsh ssl_client
COPY --from=caddy-build /usr/bin/caddy /usr/bin/caddy
COPY deploy/caddy/bootstrap.Caddyfile /etc/caddy/bootstrap.Caddyfile
# The admin service pushes the real configuration through the admin socket; `--resume` brings back
# the last one after a restart. The bootstrap file only moves Caddy's admin API onto a unix socket.
CMD ["caddy", "run", "--config", "/etc/caddy/bootstrap.Caddyfile", "--adapter", "caddyfile", "--resume"]

# -------------------------------------------------------------------- cpa
# CLIProxyAPI, pinned by digest, with our supervisor as the entry point (ADR 0037). The supervisor runs it as a
# child and restarts it when /cpa-config/config.yaml changes, when the admin writes a new value to
# /cpa-config/restart-request, or after a crash; it opens no port. CLIProxyAPI itself is unchanged.
FROM eceasy/cli-proxy-api:v8.0.77@sha256:2acf44fbadf9933a04e971048b4c2ddd184ce6e3ea08fc2dc25354f3a365f5ab AS cpa
COPY --from=build /src/target/release/tetera-cpa-supervisor /usr/local/bin/tetera-cpa-supervisor
WORKDIR /CLIProxyAPI
ENV TETERA_CPA_CONFIG_DIR=/cpa-config
ENTRYPOINT ["tetera-cpa-supervisor"]
CMD ["./CLIProxyAPI", "-config", "/cpa-config/config.yaml"]

# ----------------------------------------------------------------- auditor
# The audit store as its own container (ADR 0051): /api/audit/v1 on 8083, on `audit-*` networks only, with no route
# out. Runs as uid 10003 from its first instruction, with no capabilities. /audit belongs to that uid in the image,
# so Docker gives a new `auditor-data` volume the same owner. `df` (coreutils) tells it how much room is left.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS auditor
RUN groupadd --system --gid 10003 tetera-auditor && useradd --system --uid 10003 --gid 10003 --home-dir /audit --shell /usr/sbin/nologin tetera-auditor \
 && mkdir /audit /auditor-token && chown tetera-auditor:tetera-auditor /audit /auditor-token
COPY --from=build /src/target/release/tetera-auditor /usr/local/bin/tetera-auditor
USER tetera-auditor
ENV TETERA_AUDIT_DIR=/audit \
    TETERA_AUDITOR_TOKEN_DIR=/auditor-token \
    TETERA_AUDIT_API_ADDR=0.0.0.0:8083
VOLUME /audit
EXPOSE 8083
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-auditor", "healthcheck"]
ENTRYPOINT ["tetera-auditor"]

# ------------------------------------------------------------- model-gateway
# Provider calls and provider keys (ADR 0054): /api/model-gateway/v1 on two listeners, one for the server and one for
# the admin, each on the address its network alias gives (compose sets them). Runs as uid 10004 from its first
# instruction, with no capabilities, and has no data volume: the keys are in memory only. Its one volume is the
# credential volume `model-gateway-token`, mounted read-only.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS model-gateway
RUN groupadd --system --gid 10004 tetera-gateway && useradd --system --uid 10004 --gid 10004 --home-dir /nonexistent --shell /usr/sbin/nologin tetera-gateway \
 && mkdir /model-gateway-token && chown tetera-gateway:tetera-gateway /model-gateway-token
COPY --from=build /src/target/release/tetera-model-gateway /usr/local/bin/tetera-model-gateway
USER tetera-gateway
ENV TETERA_GATEWAY_TOKEN_DIR=/model-gateway-token
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-model-gateway", "healthcheck"]
ENTRYPOINT ["tetera-model-gateway"]

# ----------------------------------------------------------------- alerter
# Alert delivery (ADR 0055): /api/alerter/v1 on two listeners, one for the auditor and one for the admin, each on the address its
# network alias gives (compose sets them). Runs as uid 10005 from its first instruction, with no capabilities. Two volumes: its
# data volume `alerter-data` (the repeat ledger: keys, times and counts, no secret and no content), and the credential volume
# `alerter-token`, mounted read-only. The delivery settings are the admin's and held in memory only. Docker makes a new
# `alerter-data` volume owned by uid 10005, as /alerter-data is here.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS alerter
RUN groupadd --system --gid 10005 tetera-alerter && useradd --system --uid 10005 --gid 10005 --home-dir /alerter-data --shell /usr/sbin/nologin tetera-alerter \
 && mkdir /alerter-data /alerter-token && chown tetera-alerter:tetera-alerter /alerter-data /alerter-token
COPY --from=build /src/target/release/tetera-alerter /usr/local/bin/tetera-alerter
USER tetera-alerter
ENV TETERA_ALERTER_TOKEN_DIR=/alerter-token TETERA_ALERTER_DATA_DIR=/alerter-data
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-alerter", "healthcheck"]
ENTRYPOINT ["tetera-alerter"]

# ----------------------------------------------------------------- egress-proxy
# The egress proxy (ADR 0056): the one way out of the stack. Runs as uid 10006 with no capabilities and no data volume; its
# only volume is the credential volume `egress-proxy-token`, mounted read-only (the hash of the admin's token).
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS egress-proxy
RUN groupadd --system --gid 10006 tetera-egress-proxy && useradd --system --uid 10006 --gid 10006 --home-dir /nonexistent --shell /usr/sbin/nologin tetera-egress-proxy \
 && mkdir /egress-proxy-token && chown tetera-egress-proxy:tetera-egress-proxy /egress-proxy-token
COPY --from=build /src/target/release/tetera-egress-proxy /usr/local/bin/tetera-egress-proxy
USER tetera-egress-proxy
ENV TETERA_EGRESS_PROXY_TOKEN_DIR=/egress-proxy-token
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-egress-proxy", "healthcheck"]
ENTRYPOINT ["tetera-egress-proxy"]

# ----------------------------------------------------------------- mcp-gateway
# The MCP gateway's front (ADR 0057). Runs as uid 10007 with no capabilities and no data volume; its only volume is the credential
# volume `mcp-gateway-token`, mounted read-only (the hashes of the server's and the admin's tokens).
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS mcp-gateway
RUN groupadd --system --gid 10007 tetera-mcp-gateway && useradd --system --uid 10007 --gid 10007 --home-dir /nonexistent --shell /usr/sbin/nologin tetera-mcp-gateway \
 && mkdir /mcp-gateway-token && chown tetera-mcp-gateway:tetera-mcp-gateway /mcp-gateway-token
COPY --from=build /src/target/release/tetera-mcp-gateway /usr/local/bin/tetera-mcp-gateway
USER tetera-mcp-gateway
ENV TETERA_MCP_GATEWAY_TOKEN_DIR=/mcp-gateway-token
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-mcp-gateway", "healthcheck"]
ENTRYPOINT ["tetera-mcp-gateway"]

# ----------------------------------------------------------------- server
# The server: the client API on 8080 and the server API on its own address. Runs as uid 10002,
# so it shares no file ownership with the admin.
FROM debian:bookworm-slim@sha256:734a72b3d6142a71993b4bc580ca01d8ca687f77a2c422d96a961d3376b179bc AS server
RUN groupadd --system --gid 10002 tetera && useradd --system --uid 10002 --gid 10002 --home-dir /data --shell /usr/sbin/nologin tetera \
 && mkdir /data && chown tetera:tetera /data
COPY --from=build /src/target/release/tetera-server /usr/local/bin/tetera-server
USER tetera
ENV TETERA_DATA_DIR=/data \
    TETERA_CLIENT_API_ADDR=0.0.0.0:8080 \
    TETERA_SERVER_TOKEN_DIR=/server-token \
    TETERA_SERVER_TOKEN_HASH_FILE=/server-token/accept/admin-server.sha256
# TETERA_SERVER_API_ADDR has no default: it must be one specific address (the compose file sets it).
VOLUME /data
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD ["tetera-server", "healthcheck"]
ENTRYPOINT ["tetera-server"]

# --------------------------------------------------------------- searxng
# The upstream SearXNG image (AGPL-3.0, unmodified), pinned by digest, with only our settings file and a start script
# (docker/searxng, ADR 0057). Upstream's image has no USER and starts as root; its `searxng` user is uid 977, which we run as.
# The start script binds the web server (GRANIAN_HOST) to the container's address on mcp-searxng only, makes the random
# secret_key in tmpfs, then runs upstream's own entrypoint. To update: take the tag's current index digest, run
# scripts/check-searxng-image.sh and update scripts/third-party-notices.images.md.
FROM docker.io/searxng/searxng:2026.11.21-c6ee3e9fd@sha256:fc1d81d7e9d04d3c8b3e23c7162feddf5c3d6aecd32e67a56eaabcb8d8747f79 AS searxng
COPY docker/searxng/settings.yml /usr/local/searxng/tetera-settings.yml
COPY --chmod=0755 docker/searxng/start.sh /usr/local/searxng/tetera-start.sh
USER 977:977
ENTRYPOINT ["/usr/local/searxng/tetera-start.sh"]
