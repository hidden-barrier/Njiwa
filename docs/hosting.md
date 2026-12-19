# Hosting Luxeora

The included Docker Compose setup runs PostgreSQL, applies migrations, starts the Rust API, and serves the compiled web client. It is provider-neutral and intended for a Linux host with Docker Engine and the Compose plugin. It does not configure DNS, TLS certificates, backups, or a cloud provider account.

## Requirements

- A Linux VM or container host that supports Docker Compose
- Two DNS names, for example `shop.example.com` and `api.example.com`
- A TLS-terminating reverse proxy in front of the web and API containers
- A Brevo account with a verified sender and working SMTP credentials

The web image compiles `NJIWA_API_URL` into the WebAssembly client. Set it to the public HTTPS API origin before building; changing it requires rebuilding the web image.

## Configure secrets and origins

From the repository root, copy the example and create unique secrets:

```sh
cp docs/hosting.env.example .env
openssl rand -hex 32
openssl rand -hex 32
chmod 600 .env
```

Put each generated value into a different secret field in `.env`. Replace both example domains with the actual public origins. `SITE_ORIGIN` must be the exact browser origin, without a path or trailing slash, and must match the web host's HTTPS origin. `NJIWA_API_URL` is the public HTTPS origin of the API.

Set `SMTP_USERNAME` to the Brevo SMTP login and `SMTP_PASSWORD` to the Brevo SMTP key (not the API key). Use a sender address verified by Brevo. Never commit `.env` or paste its secrets into logs.

The default published ports bind to loopback (`127.0.0.1:8080` and `127.0.0.1:2000`) so a host reverse proxy can terminate TLS. Configure the proxy:

| Public host | Upstream |
| --- | --- |
| `shop.example.com` | `http://127.0.0.1:8080` |
| `api.example.com` | `http://127.0.0.1:2000` |

Forward the original `Host` and `X-Forwarded-Proto` headers. Terminate HTTPS at the proxy, enable HSTS there after HTTPS is confirmed, and restrict direct access to the upstream ports. Apply signup and API rate limits at the proxy using the actual client connection address: the API sees the reverse proxy as its peer and does not trust forwarded client-IP headers. If the hosting platform provides its own ingress instead of a host reverse proxy, set `WEB_BIND` and `API_BIND` to the binding format required by that platform and enable TLS in its ingress.

## Start the services

From the repository root:

```sh
docker compose up --build -d
docker compose ps
docker compose logs --tail=100 api migrate web
```

Compose waits for PostgreSQL, applies pending migrations, then starts the API and web service. Confirm the API responds locally:

```sh
curl -i http://127.0.0.1:2000/healthz
```

`/healthz` returns `204 No Content` when the API process is serving requests. Check application and database readiness through the Compose health status and logs as well. Signup verification and password-reset links use `SITE_ORIGIN`.

To deploy a later source revision:

```sh
git pull
docker compose up --build -d
docker compose ps
```

The migration service runs before the API when Compose creates or updates the services. For manual checks, run `docker compose run --rm migrate`; do not run destructive migration commands such as `fresh` or `reset` against production.

## Persistent data and backups

Compose stores PostgreSQL data in `postgres-data` and uploaded product images in `uploads-data`. These are named volumes; they survive container replacement but are not backups. Back up both regularly and store copies outside the host. For example, create a logical database dump with:

```sh
docker compose exec -T db pg_dump -U luxeora luxeora > luxeora.sql
```

Back up the `uploads-data` volume using your host's volume backup procedure. Test database and upload restoration before relying on backups. Do not remove the volumes when updating or restarting the application.

## Operational notes

- Keep PostgreSQL private; Compose does not publish its port.
- The API and web upstream ports bind to loopback by default. Keep them behind HTTPS ingress.
- Apply firewall rules so only SSH and the public HTTPS proxy ports are reachable.
- Rotate the JWT secret only with a planned deployment; doing so invalidates existing login tokens.
- Use a managed PostgreSQL service if the hosting provider offers it; configure its TLS and backup settings and update the database service configuration accordingly.
- The API's rate limits are process-local. Multiple API replicas do not share counters; apply rate limits at the reverse proxy or use a shared limiter before scaling out.
- Container tags are major/minor pinned rather than digest pinned. Review and update base images and dependencies regularly.
