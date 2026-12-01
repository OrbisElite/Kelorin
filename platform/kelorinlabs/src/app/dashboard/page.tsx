import Link from "next/link";
import { redirect } from "next/navigation";
import { currentUser, publicUser } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { LogoutButton } from "@/components/LogoutButton";

export const dynamic = "force-dynamic";

export default async function DashboardPage() {
  await ensureSeed();
  const user = await currentUser();
  if (!user) {
    redirect("/login");
  }
  const profile = publicUser(user);

  return (
    <main className="mx-auto min-h-screen w-full max-w-5xl px-6 py-12">
      <header className="flex items-center justify-between">
        <div>
          <p className="text-xs tracking-[0.35em] text-[var(--accent)]">DEVELOPER DASHBOARD</p>
          <h1 className="mt-2 text-4xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
            {profile.displayName}
          </h1>
        </div>
        <div className="flex items-center gap-3">
          {profile.role === "control" ? (
            <Link href="/control" className="rounded-full border border-[var(--line)] px-4 py-2 text-sm">
              Control Panel
            </Link>
          ) : null}
          <LogoutButton />
        </div>
      </header>

      <section className="mt-10 grid gap-4 md:grid-cols-2">
        <article className="rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.8)] p-6">
          <p className="text-xs tracking-[0.3em] text-[var(--muted)]">DEVELOPER ID</p>
          <p className="mt-3 font-mono text-4xl tracking-[0.2em] text-[var(--accent)]">{profile.developerId}</p>
          <p className="mt-3 text-sm text-[var(--muted)]">Permanent. Generated once. Never editable.</p>
        </article>
        <article className="rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.8)] p-6">
          <p className="text-xs tracking-[0.3em] text-[var(--muted)]">ACCOUNT</p>
          <p className="mt-3 text-2xl capitalize">{profile.accountType}</p>
          <p className="mt-2 text-[var(--muted)]">{profile.email}</p>
          {profile.organization ? <p className="mt-2 text-[var(--accent-2)]">{profile.organization}</p> : null}
        </article>
      </section>

      <section className="mt-8 rounded-3xl border border-[var(--line)] bg-[rgba(16,24,38,0.8)] p-6">
        <h2 className="text-xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
          Local language use
        </h2>
        <p className="mt-3 max-w-3xl text-[var(--muted)]">
          Install the Kelorin CLI and VSIX from the language repository. Building and running `.kn` programs
          stays offline and does not require this dashboard.
        </p>
        <Link href="https://github.com/OrbisElite/Kelorin" className="mt-5 inline-flex text-[var(--accent)]">
          Open OrbisElite/Kelorin →
        </Link>
      </section>
    </main>
  );
}
