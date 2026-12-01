"use client";

import Link from "next/link";
import { useRouter } from "next/navigation";
import { FormEvent, useState } from "react";

export default function LoginPage() {
  const router = useRouter();
  const [error, setError] = useState("");
  const [loading, setLoading] = useState(false);

  async function onSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setLoading(true);
    setError("");
    const form = new FormData(event.currentTarget);
    const response = await fetch("/api/auth/login", {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        email: String(form.get("email") || ""),
        password: String(form.get("password") || ""),
      }),
    });
    const data = await response.json();
    setLoading(false);
    if (!response.ok) {
      setError(data.error || "Sign in failed.");
      return;
    }
    router.push(data.user?.role === "control" ? "/control" : "/dashboard");
  }

  return (
    <main className="mx-auto flex min-h-screen w-full max-w-lg flex-col justify-center px-6 py-16">
      <Link href="/" className="mb-8 text-xs tracking-[0.35em] text-[var(--accent)]">
        KELORIN LABS
      </Link>
      <h1 className="text-4xl" style={{ fontFamily: "var(--font-display), sans-serif" }}>
        Sign in
      </h1>
      <form onSubmit={onSubmit} className="mt-8 space-y-4">
        <label className="block text-sm">
          Email
          <input name="email" type="email" required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
        </label>
        <label className="block text-sm">
          Password
          <input name="password" type="password" required className="mt-2 w-full rounded-xl border border-[var(--line)] bg-[var(--panel)] px-4 py-3" />
        </label>
        {error ? <p className="text-sm text-[var(--danger)]">{error}</p> : null}
        <button disabled={loading} className="w-full rounded-full bg-[var(--accent)] px-6 py-3 font-medium text-[#04110e] disabled:opacity-60">
          {loading ? "Signing in…" : "Sign in"}
        </button>
      </form>
      <p className="mt-6 text-sm text-[var(--muted)]">
        Need an account? <Link href="/register" className="text-[var(--accent)]">Register</Link>
      </p>
    </main>
  );
}
