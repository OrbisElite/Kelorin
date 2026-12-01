"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { FormEvent, useState } from "react";

export default function RegisterPage() {
  const router = useRouter();
  const [accountType, setAccountType] = useState<"personal" | "corporate">("personal");
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setLoading(true);
    setError("");
    const form = new FormData(event.currentTarget);
    const payload = {
      email: String(form.get("email") || ""),
      password: String(form.get("password") || ""),
      displayName: String(form.get("displayName") || ""),
      accountType,
      organization: String(form.get("organization") || ""),
    };
    const response = await fetch("/api/auth/register", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    const data = await response.json();
    setLoading(false);
    if (!response.ok) {
      setError(data.error || "Registration failed.");
      return;
    }
    router.push("/dashboard");
  }

  return (
    <main className="mx-auto flex min-h-screen w-full max-w-lg flex-col justify-center px-6 py-16">
      <Link href="/" className="mb-8 text-xs tracking-[0.35em] text-[var(--accent)]">
        KELORIN LABS
      </Link>
      <h1 className="text-4xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
        Register
      </h1>
      <p className="mt-3 text-[var(--muted)]">
        Your permanent 8-digit Developer ID is generated automatically and cannot be changed.
      </p>
      <form onSubmit={onSubmit} className="mt-8 space-y-4">
        <label className="block text-sm">
          Display name
          <input name="displayName" required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
        </label>
        <label className="block text-sm">
          Email
          <input name="email" type="email" required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
        </label>
        <label className="block text-sm">
          Password
          <input name="password" type="password" minLength={8} required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
        </label>
        <div className="flex gap-3">
          <button type="button" onClick={() => setAccountType("personal")} className={`flex-1 rounded-xl border px-4 py-3 ${accountType === "personal" ? "border-[var(--accent)] text-[var(--accent)]" : "border-[var(--line)]"}`}>
            Personal
          </button>
          <button type="button" onClick={() => setAccountType("corporate")} className={`flex-1 rounded-xl border px-4 py-3 ${accountType === "corporate" ? "border-[var(--accent)] text-[var(--accent)]" : "border-[var(--line)]"}`}>
            Corporate
          </button>
        </div>
        {accountType === "corporate" ? (
          <label className="block text-sm">
            Organization
            <input name="organization" required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
          </label>
        ) : null}
        {error ? <p className="text-sm text-[var(--danger)]">{error}</p> : null}
        <button disabled={loading} className="w-full rounded-full bg-[var(--accent)] px-6 py-3 font-medium text-[#04110e] disabled:opacity-60">
          {loading ? "Creating…" : "Create account"}
        </button>
      </form>
      <p className="mt-6 text-sm text-[var(--muted)]">
        Already registered? <Link href="/login" className="text-[var(--accent)]">Sign in</Link>
      </p>
    </main>
  );
}
