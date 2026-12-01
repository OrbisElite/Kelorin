# Kelorin Labs (`kelorinlabs.com`)

© Orbis Elite, Inc.

Futuristic public site, developer accounts, and the Orbis Elite **Control Panel**.
Local Kelorin CLI use does **not** require Labs login.

## Stack

- Next.js 15 (App Router) + TypeScript + Tailwind
- SQLite via `better-sqlite3` (production can move to PostgreSQL with the same schema)
- Session cookies (JWT via `jose`) + `bcryptjs` passwords

## Run locally

```sh
cd platform/kelorinlabs
npm install
npm run dev
```

Open [http://localhost:3000](http://localhost:3000).

Seeded Control Panel account (change immediately in real deployments):

- Email: `control@orbiselite.com`
- Password: `orbis-control-change-me`

## Domains

Point `kelorinlabs.com` at the deployed Next.js service when the language release
gate is accepted. Until then this tree is the platform source of truth.

## Account model

| Concept | Rule |
| --- | --- |
| Developer ID | 8-digit permanent numeric, auto-generated, immutable |
| Account types | `personal` or `corporate` |
| Control Panel | Orbis role `control` only — draft/publish/archive/edit/delete site content |

## Environment

```sh
KELORIN_SESSION_SECRET=replace-with-long-random-secret
```
