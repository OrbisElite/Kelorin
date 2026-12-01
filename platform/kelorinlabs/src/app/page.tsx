import Link from "next/link";
import { ensureSeed } from "@/lib/seed";
import { getDb, type ContentRow } from "@/lib/db";

export const dynamic = "force-dynamic";

export default async function HomePage() {
  await ensureSeed();
  const published = getDb()
    .prepare("SELECT title, body FROM contents WHERE status = 'published' ORDER BY updated_at DESC LIMIT 1")
    .get() as Pick<ContentRow, "title" | "body"> | undefined;

  return (
    <main className="min-h-screen overflow-hidden">
      <div className="pointer-events-none absolute inset-0">
        <div className="drift absolute -right-24 top-24 h-80 w-80 rounded-full bg-[radial-gradient(circle,rgba(61,231,199,0.22),transparent_70%)]" />
        <div className="drift absolute -left-16 bottom-24 h-72 w-72 rounded-full bg-[radial-gradient(circle,rgba(240,180,41,0.16),transparent_70%)]" style={{ animationDelay: "1.2s" }} />
      </div>

      <header className="relative z-10 mx-auto flex w-full max-w-6xl items-center justify-between px-6 py-8">
        <div className="text-sm tracking-[0.35em] text-[var(--accent)]">KELORIN LABS</div>
        <nav className="flex items-center gap-4 text-sm text-[var(--muted)]">
          <Link href="/login" className="hover:text-[var(--text)]">
            Sign in
          </Link>
          <Link
            href="/register"
            className="rounded-full border border-[var(--line)] bg-[var(--panel)] px-4 py-2 text-[var(--text)] transition hover:border-[var(--accent)]"
          >
            Register
          </Link>
        </nav>
      </header>

      <section className="relative z-10 mx-auto flex min-h-[78vh] w-full max-w-6xl flex-col justify-center px-6 pb-24 pt-10">
        <p className="rise mb-6 text-xs tracking-[0.4em] text-[var(--accent-2)]">ORBIS ELITE</p>
        <h1
          className="rise max-w-4xl text-6xl leading-[0.95] text-[var(--text)] md:text-8xl"
          style={{ fontFamily: "var(--font-display), sans-serif", animationDelay: "80ms" }}
        >
          Kelorin
        </h1>
        <p className="rise mt-6 max-w-xl text-lg text-[var(--muted)]" style={{ animationDelay: "160ms" }}>
          From logic to execution — an independent language for builders who want clarity, bounded systems, and ownership.
        </p>
        <div className="rise mt-10 flex flex-wrap gap-4" style={{ animationDelay: "240ms" }}>
          <Link
            href="/register"
            className="rounded-full bg-[var(--accent)] px-6 py-3 font-medium text-[#04110e] transition hover:brightness-110"
          >
            Create developer account
          </Link>
          <a
            href="https://github.com/OrbisElite/Kelorin"
            className="rounded-full border border-[var(--line)] px-6 py-3 text-[var(--text)] transition hover:border-[var(--accent)]"
          >
            Use Kelorin offline
          </a>
        </div>
        <p className="rise mt-8 max-w-lg text-sm text-[var(--muted)]" style={{ animationDelay: "320ms" }}>
          Local CLI, `.kn` editing, and builds never require a Labs login. Accounts unlock your Developer ID, dashboard, and Orbis Control Panel services on this domain.
        </p>
      </section>

      {published ? (
        <section className="relative z-10 mx-auto w-full max-w-6xl px-6 pb-24">
          <div className="rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.72)] p-8 backdrop-blur">
            <p className="text-xs tracking-[0.3em] text-[var(--accent)]">PUBLISHED</p>
            <h2 className="mt-3 text-2xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
              {published.title}
            </h2>
            <p className="mt-3 max-w-3xl text-[var(--muted)]">{published.body}</p>
          </div>
        </section>
      ) : null}
    </main>
  );
}
