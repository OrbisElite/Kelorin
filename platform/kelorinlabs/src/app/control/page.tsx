import Link from "next/link";
import { redirect } from "next/navigation";
import { currentUser } from "@/lib/auth";
import { ensureSeed } from "@/lib/seed";
import { getDb, type ContentRow } from "@/lib/db";
import { LogoutButton } from "@/components/LogoutButton";
import { ControlWorkspace } from "@/components/ControlWorkspace";

export const dynamic = "force-dynamic";

export default async function ControlPage() {
  await ensureSeed();
  const user = await currentUser();
  if (!user) {
    redirect("/login");
  }
  if (user.role !== "control") {
    redirect("/dashboard");
  }
  const contents = getDb()
    .prepare("SELECT * FROM contents ORDER BY updated_at DESC")
    .all() as ContentRow[];

  return (
    <main className="mx-auto min-h-screen w-full max-w-6xl px-6 py-12">
      <header className="flex items-center justify-between gap-4">
        <div>
          <p className="text-xs tracking-[0.35em] text-[var(--accent-2)]">ORBIS ELITE</p>
          <h1 className="mt-2 text-4xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
            Control Panel
          </h1>
          <p className="mt-2 max-w-2xl text-[var(--muted)]">
            Full authority over kelorinlabs.com content: draft, publish, archive, edit, and delete.
          </p>
        </div>
        <div className="flex items-center gap-3">
          <Link href="/dashboard" className="rounded-full border border-[var(--line)] px-4 py-2 text-sm">
            Developer dashboard
          </Link>
          <LogoutButton />
        </div>
      </header>
      <ControlWorkspace initial={contents} />
    </main>
  );
}
